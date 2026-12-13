//! RIFF chunks, as DirectMusic segments and DLS collections are made of.
//! Everything is bounds-checked: the bytes come from the player's files.

pub struct Chunk<'a> {
    pub id: [u8; 4],
    /// The type of a RIFF or LIST chunk, zeros for any other.
    pub kind: [u8; 4],
    pub body: &'a [u8],
}

impl Chunk<'_> {
    /// Whether this is the list (or RIFF form) of that type.
    pub fn is_list(&self, kind: &[u8; 4]) -> bool {
        (&self.id == b"LIST" || &self.id == b"RIFF") && &self.kind == kind
    }
}

/// The chunks that follow one another in `bytes`.
pub fn chunks(bytes: &[u8]) -> Result<Vec<Chunk<'_>>, String> {
    let mut found = Vec::new();
    let mut at = 0usize;
    while bytes.len().saturating_sub(at) >= 8 {
        let id: [u8; 4] = bytes[at..at + 4].try_into().unwrap();
        let size = u32_at(bytes, at + 4)? as usize;
        let body = at + 8;
        if size > bytes.len() - body {
            return Err(format!("the {} chunk is cut short", name(&id)));
        }
        let mut chunk = Chunk { id, kind: [0; 4], body: &bytes[body..body + size] };
        if &id == b"RIFF" || &id == b"LIST" {
            if size < 4 {
                return Err(format!("a {} chunk without a type", name(&id)));
            }
            chunk.kind = chunk.body[..4].try_into().unwrap();
            chunk.body = &chunk.body[4..];
        }
        found.push(chunk);
        // The pad byte after an odd size may be missing at the very end.
        at = (body + size + (size & 1)).min(bytes.len());
    }
    if at != bytes.len() {
        return Err("stray bytes after the last chunk".to_string());
    }
    Ok(found)
}

/// The inside of a file that is one RIFF form of that type.
pub fn form<'a>(bytes: &'a [u8], kind: &[u8; 4]) -> Result<Vec<Chunk<'a>>, String> {
    match chunks(bytes)?.into_iter().next() {
        Some(outer) if &outer.id == b"RIFF" && &outer.kind == kind => chunks(outer.body),
        _ => Err(format!("not a RIFF {} file", name(kind))),
    }
}

/// The items of an array chunk that starts with the size of one item.
pub fn items(body: &[u8], smallest: usize) -> Result<std::slice::ChunksExact<'_, u8>, String> {
    let size = u32_at(body, 0)? as usize;
    if size < smallest {
        return Err(format!("items of {size} bytes where at least {smallest} are needed"));
    }
    let items = &body[4..];
    if items.len() % size != 0 {
        return Err("an array's last item is cut short".to_string());
    }
    Ok(items.chunks_exact(size))
}

pub fn name(id: &[u8; 4]) -> String {
    id.iter().map(|&byte| if byte.is_ascii_graphic() || byte == b' ' { byte as char } else { '?' }).collect()
}

fn array<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], String> {
    match at.checked_add(N).and_then(|end| bytes.get(at..end)) {
        Some(found) => Ok(found.try_into().unwrap()),
        None => Err("a chunk is too short".to_string()),
    }
}

pub fn u8_at(bytes: &[u8], at: usize) -> Result<u8, String> {
    array::<1>(bytes, at).map(|value| value[0])
}

pub fn u16_at(bytes: &[u8], at: usize) -> Result<u16, String> {
    array(bytes, at).map(u16::from_le_bytes)
}

pub fn i16_at(bytes: &[u8], at: usize) -> Result<i16, String> {
    array(bytes, at).map(i16::from_le_bytes)
}

pub fn u32_at(bytes: &[u8], at: usize) -> Result<u32, String> {
    array(bytes, at).map(u32::from_le_bytes)
}

pub fn i32_at(bytes: &[u8], at: usize) -> Result<i32, String> {
    array(bytes, at).map(i32::from_le_bytes)
}

pub fn f64_at(bytes: &[u8], at: usize) -> Result<f64, String> {
    array(bytes, at).map(f64::from_le_bytes)
}

pub fn guid_at(bytes: &[u8], at: usize) -> Result<[u8; 16], String> {
    array(bytes, at)
}

/// Builders of synthetic files for the tests.
#[cfg(test)]
pub mod build {
    pub fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut bytes = id.to_vec();
        bytes.extend((body.len() as u32).to_le_bytes());
        bytes.extend(body);
        if body.len() % 2 == 1 {
            bytes.push(0);
        }
        bytes
    }

    pub fn list(id: &[u8; 4], kind: &[u8; 4], parts: &[Vec<u8>]) -> Vec<u8> {
        let mut body = kind.to_vec();
        body.extend(parts.concat());
        chunk(id, &body)
    }

    pub fn words(values: &[i32]) -> Vec<u8> {
        values.iter().flat_map(|value| value.to_le_bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{build, chunks, form, items};

    #[test]
    fn nested_lists_and_odd_sizes() {
        let file = build::list(b"RIFF", b"TEST", &[build::chunk(b"odd ", &[1, 2, 3]), build::list(b"LIST", b"kids", &[])]);
        let inside = form(&file, b"TEST").unwrap();
        assert_eq!(inside[0].body, &[1, 2, 3]);
        assert!(inside[1].is_list(b"kids") && inside[1].body.is_empty());
    }

    #[test]
    fn truncated_and_corrupt_chunks_are_refused() {
        let file = build::list(b"RIFF", b"TEST", &[build::chunk(b"data", &[0; 16])]);
        for length in 0..file.len() {
            assert!(form(&file[..length], b"TEST").is_err(), "cut to {length} bytes");
        }
        assert!(form(&file, b"ELSE").is_err());
        assert!(chunks(b"LIST\x02\x00\x00\x00ab").is_err());
        assert!(chunks(b"abcd\xff\xff\xff\xff").is_err());
        assert!(items(&build::words(&[0, 1]), 4).is_err());
        assert!(items(&build::words(&[8, 1, 2, 3]), 8).is_err());
        assert_eq!(items(&build::words(&[8, 1, 2]), 8).unwrap().count(), 1);
    }
}
