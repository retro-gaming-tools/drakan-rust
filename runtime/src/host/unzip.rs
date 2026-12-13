//! Deflate (RFC 1951) and as much of the zip format as a patch's zip needs.
//! The inflate is Extreme Assault's own (`host/rtpatch.rs`), with bounds for
//! untrusted data: an output limit, and checked code tables and stored blocks.

fn le16(bytes: &[u8], at: usize) -> Option<usize> {
    let field = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes(field.try_into().ok()?) as usize)
}

fn le32(bytes: &[u8], at: usize) -> Option<usize> {
    let field = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?) as usize)
}

struct Bits<'a> {
    input: &'a [u8],
    at: usize,
    buffer: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, n: u32) -> Result<u32, String> {
        while self.count < n {
            let byte = *self.input.get(self.at).ok_or("deflate data ends early")?;
            self.at += 1;
            self.buffer |= (byte as u32) << self.count;
            self.count += 8;
        }
        let value = self.buffer & ((1u32 << n) - 1);
        self.buffer >>= n;
        self.count -= n;
        Ok(value)
    }
}

/// Code counts per length and the symbols in code order.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Huffman, String> {
        let mut counts = [0u16; 16];
        for &length in lengths {
            counts[length as usize] += 1;
        }
        counts[0] = 0;
        // More codes of a length than its bits allow would decode past the symbols.
        let mut room = 1i32;
        for &count in &counts[1..] {
            room = room * 2 - count as i32;
            if room < 0 {
                return Err("bad deflate code table".into());
            }
        }
        let mut offsets = [0u16; 16];
        for length in 1..15 {
            offsets[length + 1] = offsets[length] + counts[length];
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length != 0 {
                symbols[offsets[length as usize] as usize] = symbol as u16;
                offsets[length as usize] += 1;
            }
        }
        Ok(Huffman { counts, symbols })
    }

    fn decode(&self, bits: &mut Bits) -> Result<u16, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for &count in &self.counts[1..] {
            code |= bits.take(1)? as i32;
            let count = count as i32;
            if code - count < first {
                return self.symbols.get((index + code - first) as usize).copied().ok_or_else(|| "bad deflate code".into());
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("bad deflate code".into())
    }
}

const LENGTH_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DISTANCE_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DISTANCE_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// Inflates a raw deflate stream that gives at most `limit` bytes, adding them
/// to `out`. A stream can't reach back before its own start.
pub(crate) fn inflate_into(input: &[u8], limit: usize, out: &mut Vec<u8>) -> Result<(), String> {
    let start = out.len();
    let too_long = || "deflate data is longer than it says".to_string();
    let mut bits = Bits { input, at: 0, buffer: 0, count: 0 };
    loop {
        let last = bits.take(1)?;
        match bits.take(2)? {
            0 => {
                bits.buffer = 0;
                bits.count = 0;
                let (Some(length), Some(check)) = (le16(input, bits.at), le16(input, bits.at + 2)) else {
                    return Err("stored block ends early".into());
                };
                if length ^ check != 0xffff {
                    return Err("bad stored block".into());
                }
                let from = bits.at + 4;
                let block = input.get(from..from + length).ok_or("stored block ends early")?;
                if out.len() - start + length > limit {
                    return Err(too_long());
                }
                out.extend_from_slice(block);
                bits.at = from + length;
            }
            kind @ (1 | 2) => {
                let (literals, distances) = if kind == 1 {
                    let mut lengths = [0u8; 288];
                    lengths[..144].fill(8);
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    lengths[280..].fill(8);
                    (Huffman::new(&lengths)?, Huffman::new(&[5u8; 30])?)
                } else {
                    let literal_count = bits.take(5)? as usize + 257;
                    let distance_count = bits.take(5)? as usize + 1;
                    let code_count = bits.take(4)? as usize + 4;
                    let mut code_lengths = [0u8; 19];
                    for &place in &ORDER[..code_count] {
                        code_lengths[place] = bits.take(3)? as u8;
                    }
                    let codes = Huffman::new(&code_lengths)?;
                    let wanted = literal_count + distance_count;
                    let mut lengths = Vec::with_capacity(wanted);
                    while lengths.len() < wanted {
                        let symbol = codes.decode(&mut bits)?;
                        let (value, repeat) = match symbol {
                            0..=15 => (symbol as u8, 1),
                            16 => (*lengths.last().ok_or("repeat with nothing before")?, 3 + bits.take(2)? as usize),
                            17 => (0, 3 + bits.take(3)? as usize),
                            _ => (0, 11 + bits.take(7)? as usize),
                        };
                        if lengths.len() + repeat > wanted {
                            return Err("too many code lengths".into());
                        }
                        lengths.extend(std::iter::repeat(value).take(repeat));
                    }
                    (Huffman::new(&lengths[..literal_count])?, Huffman::new(&lengths[literal_count..])?)
                };
                loop {
                    let symbol = literals.decode(&mut bits)? as usize;
                    if symbol == 256 {
                        break;
                    }
                    if symbol < 256 {
                        if out.len() - start >= limit {
                            return Err(too_long());
                        }
                        out.push(symbol as u8);
                        continue;
                    }
                    let index = symbol - 257;
                    let length = *LENGTH_BASE.get(index).ok_or("bad length")? as usize + bits.take(LENGTH_EXTRA[index] as u32)? as usize;
                    let index = distances.decode(&mut bits)? as usize;
                    let distance = *DISTANCE_BASE.get(index).ok_or("bad distance")? as usize + bits.take(DISTANCE_EXTRA[index] as u32)? as usize;
                    if distance > out.len() - start {
                        return Err("deflate distance too far".into());
                    }
                    if out.len() - start + length > limit {
                        return Err(too_long());
                    }
                    let from = out.len() - distance;
                    for at in from..from + length {
                        out.push(out[at]);
                    }
                }
            }
            _ => return Err("bad deflate block".into()),
        }
        if last == 1 {
            return Ok(());
        }
    }
}

const LOCAL: [u8; 4] = *b"PK\x03\x04";
const CENTRAL: [u8; 4] = *b"PK\x01\x02";
const END: [u8; 4] = *b"PK\x05\x06";

pub(crate) fn is_zip(bytes: &[u8]) -> bool {
    bytes.starts_with(&LOCAL)
}

/// The zip's file named `wanted`, in whatever folder of the zip and in whatever
/// case. `Ok(None)` is a whole zip without one. Names are only compared, never
/// used as paths.
pub(crate) fn member(zip: &[u8], wanted: &str, limit: usize) -> Result<Option<Vec<u8>>, String> {
    let broken = || "the zip is cut short or damaged".to_string();
    // The end record is last, before a comment of at most 65535 bytes.
    let last = zip.len().checked_sub(22).ok_or_else(broken)?;
    let end = (last.saturating_sub(0xffff)..=last).rev().find(|&at| zip[at..at + 4] == END).ok_or_else(broken)?;
    let count = le16(zip, end + 10).ok_or_else(broken)?;
    let mut at = le32(zip, end + 16).ok_or_else(broken)?;
    for _ in 0..count {
        if zip.get(at..at + 4) != Some(&CENTRAL[..]) {
            return Err(broken());
        }
        let short = |field: usize| le16(zip, at + field).ok_or_else(broken);
        let long = |field: usize| le32(zip, at + field).ok_or_else(broken);
        let (flags, method, packed, size) = (short(8)?, short(10)?, long(20)?, long(24)?);
        let (name_length, extra, comment, local) = (short(28)?, short(30)?, short(32)?, long(42)?);
        let name = zip.get(at + 46..at + 46 + name_length).ok_or_else(broken)?;
        at += 46 + name_length + extra + comment;
        let base = name.rsplit(|&byte| byte == b'/' || byte == b'\\').next().unwrap_or(name);
        if !base.eq_ignore_ascii_case(wanted.as_bytes()) {
            continue;
        }
        if flags & 1 != 0 {
            return Err(format!("{wanted} in the zip is encrypted"));
        }
        if size > limit {
            return Err(format!("{wanted} in the zip is too big"));
        }
        if zip.get(local..local + 4) != Some(&LOCAL[..]) {
            return Err(broken());
        }
        let from = local + 30 + le16(zip, local + 26).ok_or_else(broken)? + le16(zip, local + 28).ok_or_else(broken)?;
        let stored = zip.get(from..from + packed).ok_or_else(broken)?;
        let mut out = Vec::new();
        match method {
            0 if packed == size => out.extend_from_slice(stored),
            8 => inflate_into(stored, size, &mut out)?,
            _ => return Err(format!("{wanted} in the zip is packed in a way this can't read")),
        }
        if out.len() != size {
            return Err(broken());
        }
        return Ok(Some(out));
    }
    Ok(None)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A zip of stored files, made here.
    pub(crate) fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut zip, mut central) = (Vec::new(), Vec::new());
        for (name, data) in files {
            let local = zip.len() as u32;
            let sizes = [(data.len() as u32).to_le_bytes(), (data.len() as u32).to_le_bytes()].concat();
            let name_length = (name.len() as u16).to_le_bytes();
            zip.extend(LOCAL);
            zip.extend([0u8; 14]); // Version, flags, stored, time, date, sum.
            zip.extend(&sizes);
            zip.extend(name_length);
            zip.extend([0u8; 2]);
            zip.extend(name.as_bytes());
            zip.extend(*data);
            central.extend(CENTRAL);
            central.extend([0u8; 16]);
            central.extend(&sizes);
            central.extend(name_length);
            central.extend([0u8; 12]);
            central.extend(local.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let count = (files.len() as u16).to_le_bytes();
        let (size, at) = (central.len() as u32, zip.len() as u32);
        zip.extend(central);
        zip.extend(END);
        zip.extend([0u8; 4]);
        zip.extend(count);
        zip.extend(count);
        zip.extend(size.to_le_bytes());
        zip.extend(at.to_le_bytes());
        zip.extend([0u8; 2]);
        zip
    }

    fn inflated(input: &[u8], limit: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        inflate_into(input, limit, &mut out).map(|()| out)
    }

    // "hello hello hello" with fixed codes (Python's zlib, raw deflate).
    const FIXED: [u8; 10] = [0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x90, 0x00];

    #[test]
    fn inflates_stored_and_fixed_blocks() {
        assert_eq!(inflated(&[1, 5, 0, 0xfa, 0xff, b'h', b'e', b'l', b'l', b'o'], 5).unwrap(), b"hello");
        assert_eq!(inflated(&FIXED, 17).unwrap(), b"hello hello hello");
    }

    #[test]
    fn inflate_refuses_bad_data() {
        assert!(inflated(&FIXED, 16).is_err(), "longer than its limit");
        for end in 0..FIXED.len() - 1 {
            assert!(inflated(&FIXED[..end], 17).is_err(), "cut at {end}");
        }
        assert!(inflated(&[7], 10).is_err(), "block kind 3");
        assert!(inflated(&[1, 5, 0, 0, 0, 1, 2, 3, 4, 5], 5).is_err(), "stored length and its check differ");
        assert!(inflated(&[1, 5, 0, 0xfa, 0xff, 1, 2], 5).is_err(), "stored block cut short");
        // A copy from before the stream's start, even with bytes already in the buffer.
        let mut out = b"earlier".to_vec();
        assert!(inflate_into(&[0x03, 0x02, 0x00], 100, &mut out).is_err());
        // Whatever the bytes, an error and never a panic or more than the limit.
        let mut seed = 1u32;
        for _ in 0..200_000 {
            let bytes: Vec<u8> = (0..24)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (seed >> 16) as u8
                })
                .collect();
            if let Ok(out) = inflated(&bytes, 4096) {
                assert!(out.len() <= 4096);
            }
        }
    }

    #[test]
    fn finds_a_member_by_its_name() {
        let zip = zip_of(&[("readme.txt", b"read"), ("Folder/DATA1.CAB", b"cabinet")]);
        assert_eq!(member(&zip, "data1.cab", 100).unwrap(), Some(b"cabinet".to_vec()));
        assert_eq!(member(&zip, "setup.exe", 100).unwrap(), None);
        assert!(member(&zip, "data1.cab", 6).is_err(), "over the limit");
    }

    #[test]
    fn a_damaged_zip_is_an_error() {
        let zip = zip_of(&[("data1.cab", b"cabinet")]);
        for end in 0..zip.len() {
            assert!(member(&zip[..end], "data1.cab", 100).is_err(), "cut at {end}");
        }
        for at in 0..zip.len() {
            let mut changed = zip.clone();
            changed[at] = 0xff;
            let _ = member(&changed, "data1.cab", 100); // No panic.
        }
    }
}
