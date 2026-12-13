//! Reads InstallShield 5 cabinets (`data1.cab`), as Drakan's discs and its
//! patch 445 have them. The layout is the one unshield documents
//! (https://github.com/twogood/unshield); the code is the port's own.
//!
//! A cabinet is untrusted: every place and size is checked against it, sizes
//! are limited, and a name that could lead out of a folder refuses the whole
//! cabinet. Nothing is written here.

use crate::host::unzip;
use std::io::{Read, Seek, SeekFrom};

const SIGNATURE: u32 = 0x2863_5349; // "ISc("
/// The only version seen, on both discs and both patches.
const VERSION: u32 = 0x0100_0004;
/// The tables are at the front (32 KiB on Drakan's discs), and this much is read for them.
const FRONT: u64 = 1 << 20;
/// How much of the front tells one cabinet from another: all the tables, with every file's place and size.
const IDENTIFYING: usize = 0x1_0000;
const MOST_ENTRIES: usize = 0x1_0000;
/// Drakan's biggest file has 58 MB.
const BIGGEST_FILE: u64 = 256 << 20;
const LONGEST_NAME: usize = 260;

const SPLIT: u16 = 1;
const OBFUSCATED: u16 = 2;
const COMPRESSED: u16 = 4;
const INVALID: u16 = 8;

#[derive(Clone, Debug)]
pub(crate) struct Member {
    /// Its place, with `/` between the parts, checked by `safe_path`.
    pub path: String,
    pub size: u64,
    /// Where its data starts in the cabinet.
    pub at: u64,
    packed: u64,
    flags: u16,
}

pub(crate) struct Cabinet<R> {
    source: R,
    length: u64,
    front: Vec<u8>,
    pub members: Vec<Member>,
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, String> {
    let field = at.checked_add(4).and_then(|end| bytes.get(at..end)).ok_or("the cabinet's tables are cut short")?;
    Ok(u32::from_le_bytes(field.try_into().unwrap()))
}

fn name_at(bytes: &[u8], at: usize) -> Result<String, String> {
    let rest = bytes.get(at..).ok_or("a cabinet name is outside its tables")?;
    let length = rest.iter().take(LONGEST_NAME).position(|&byte| byte == 0).ok_or("a cabinet name has no end")?;
    Ok(rest[..length].iter().map(|&byte| byte as char).collect())
}

/// A cabinet's folder and name as a relative path with `/`, if it stays inside
/// the folder it's put in on Windows and on Linux: no root, drive, stream,
/// device name or `..`, and no ending that Windows drops.
pub(crate) fn safe_path(folder: &str, name: &str) -> Option<String> {
    let joined = if folder.is_empty() { name.to_string() } else { format!("{folder}\\{name}") };
    let parts: Vec<&str> = joined.split(['/', '\\']).collect();
    parts.iter().all(|part| safe_part(part)).then(|| parts.join("/"))
}

fn safe_part(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    let numbered_device = stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit());
    !part.is_empty()
        && !part.ends_with(['.', ' '])
        && !part.chars().any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        && !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        && !numbered_device
}

impl<R: Read + Seek> Cabinet<R> {
    /// Reads the cabinet's tables.
    pub fn open(mut source: R) -> Result<Cabinet<R>, String> {
        let failed = |error: std::io::Error| format!("the cabinet can't be read: {error}");
        let length = source.seek(SeekFrom::End(0)).map_err(failed)?;
        source.seek(SeekFrom::Start(0)).map_err(failed)?;
        let mut front = vec![0u8; length.min(FRONT) as usize];
        source.read_exact(&mut front).map_err(failed)?;
        let members = read_tables(&front, length)?;
        Ok(Cabinet { source, length, front, members })
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    /// The part that tells one cabinet from another, for a hash that doesn't
    /// need all 280 MB read from a CD.
    pub fn identifying(&self) -> &[u8] {
        &self.front[..self.front.len().min(IDENTIFYING)]
    }

    pub fn find(&self, path: &str) -> Option<&Member> {
        self.members.iter().find(|member| member.path.eq_ignore_ascii_case(path))
    }

    /// One file, unpacked. `step` gets the bytes unpacked so far, and returns
    /// false to stop.
    pub fn read(&mut self, member: &Member, step: &mut dyn FnMut(u64) -> bool) -> Result<Vec<u8>, String> {
        let broken = |what: &str| format!("{} in the cabinet {what}", member.path);
        if member.flags & (SPLIT | OBFUSCATED) != 0 {
            return Err(broken("is split or obfuscated"));
        }
        if member.size > BIGGEST_FILE {
            return Err(broken("is too big"));
        }
        let compressed = member.flags & COMPRESSED != 0;
        let end = member.at + if compressed { member.packed } else { member.size };
        if member.at > self.length || end > self.length {
            return Err(broken("is outside it: it's cut short or damaged"));
        }
        let failed = |error: std::io::Error| broken(&format!("can't be read: {error}"));
        self.source.seek(SeekFrom::Start(member.at)).map_err(failed)?;
        let mut out = Vec::with_capacity(member.size as usize);
        if compressed {
            // Chunks: a 16-bit length, then a deflate stream of its own.
            let mut left = member.packed;
            let mut chunk = Vec::new();
            while left > 0 {
                if left < 2 {
                    return Err(broken("has half a chunk"));
                }
                let mut length = [0u8; 2];
                self.source.read_exact(&mut length).map_err(failed)?;
                let length = u16::from_le_bytes(length) as u64;
                left -= 2;
                if length > left {
                    return Err(broken("has a chunk past its end"));
                }
                left -= length;
                chunk.resize(length as usize, 0);
                self.source.read_exact(&mut chunk).map_err(failed)?;
                let room = member.size as usize - out.len();
                unzip::inflate_into(&chunk, room, &mut out).map_err(|problem| broken(&format!("is damaged: {problem}")))?;
                if !step(out.len() as u64) {
                    return Err(broken("wasn't read to the end"));
                }
            }
        } else {
            out.resize(member.size as usize, 0);
            let mut done = 0;
            for part in out.chunks_mut(1 << 20) {
                self.source.read_exact(part).map_err(failed)?;
                done += part.len() as u64;
                if !step(done) {
                    return Err(broken("wasn't read to the end"));
                }
            }
        }
        if out.len() as u64 != member.size {
            return Err(broken("has the wrong size"));
        }
        Ok(out)
    }
}

fn read_tables(front: &[u8], length: u64) -> Result<Vec<Member>, String> {
    if u32_at(front, 0)? != SIGNATURE {
        return Err("not an InstallShield cabinet".into());
    }
    let version = u32_at(front, 4)?;
    if version != VERSION {
        return Err(format!("InstallShield cabinet version {version:#x} isn't known"));
    }
    let start = u32_at(front, 12)? as usize;
    let table = start + u32_at(front, start + 0x0c)? as usize;
    let folders = u32_at(front, start + 0x1c)? as usize;
    let files = u32_at(front, start + 0x28)? as usize;
    if folders > MOST_ENTRIES || files > MOST_ENTRIES {
        return Err("the cabinet's tables are too big".into());
    }
    let mut members = Vec::new();
    for number in 0..files {
        let entry = table + u32_at(front, table + (folders + number) * 4)? as usize;
        let bytes = front.get(entry..entry + 58).ok_or("a cabinet entry is outside its tables")?;
        let flags = u16::from_le_bytes([bytes[8], bytes[9]]);
        let (name, folder, at) = (u32_at(bytes, 0)? as usize, u32_at(bytes, 4)? as usize, u32_at(bytes, 38)? as u64);
        // Deleted entries keep their places, with garbage for names.
        if flags & INVALID != 0 || name == 0 || at == 0 {
            continue;
        }
        if folder >= folders {
            return Err("a cabinet entry's folder isn't there".into());
        }
        if at > length {
            return Err("a cabinet entry's data is outside it".into());
        }
        let name = name_at(front, table + name)?;
        let folder = name_at(front, table + u32_at(front, table + folder * 4)? as usize)?;
        let path = safe_path(&folder, &name).ok_or_else(|| format!("the cabinet has a name that isn't safe: {folder:?} {name:?}"))?;
        members.push(Member { path, size: u32_at(bytes, 10)? as u64, at, packed: u32_at(bytes, 14)? as u64, flags });
    }
    Ok(members)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Cursor;

    /// A made-up file: its folder, name, contents and whether it's compressed.
    pub(crate) type Made<'a> = (&'a str, &'a str, &'a [u8], bool);

    const DESCRIPTOR: usize = 0x200;
    const TABLE: usize = 0x240;

    /// A cabinet made here: deflated files are in chunks of stored deflate blocks.
    pub(crate) fn cabinet_of(files: &[Made]) -> Vec<u8> {
        let places = files.len() * 2; // A folder and an entry for each file.
        let mut table = vec![0u8; places * 4];
        for (index, (folder, ..)) in files.iter().enumerate() {
            let here = table.len() as u32;
            table[index * 4..index * 4 + 4].copy_from_slice(&here.to_le_bytes());
            table.extend(folder.as_bytes());
            table.push(0);
        }
        let mut names = Vec::new();
        for (_, name, ..) in files {
            names.push(table.len() as u32);
            table.extend(name.as_bytes());
            table.push(0);
        }
        let mut data = Vec::new();
        let data_start = TABLE + table.len() + files.len() * 58;
        for (index, (_, _, contents, compressed)) in files.iter().enumerate() {
            let at = (data_start + data.len()) as u32;
            let before = data.len();
            if *compressed {
                for part in contents.chunks(4) {
                    let length = part.len() as u16;
                    data.extend((length + 5).to_le_bytes());
                    data.push(1);
                    data.extend(length.to_le_bytes());
                    data.extend((!length).to_le_bytes());
                    data.extend(part);
                }
            } else {
                data.extend(*contents);
            }
            let entry = table.len() as u32;
            let slot = (files.len() + index) * 4;
            table[slot..slot + 4].copy_from_slice(&entry.to_le_bytes());
            table.extend(names[index].to_le_bytes());
            table.extend((index as u32).to_le_bytes());
            table.extend((if *compressed { COMPRESSED } else { 0 }).to_le_bytes());
            table.extend((contents.len() as u32).to_le_bytes());
            table.extend(((data.len() - before) as u32).to_le_bytes());
            table.extend([0u8; 20]);
            table.extend(at.to_le_bytes());
            table.extend([0u8; 16]);
        }
        let mut cabinet = vec![0u8; TABLE];
        let mut put = |at: usize, value: u32| cabinet[at..at + 4].copy_from_slice(&value.to_le_bytes());
        put(0, SIGNATURE);
        put(4, VERSION);
        put(12, DESCRIPTOR as u32);
        put(DESCRIPTOR + 0x0c, (TABLE - DESCRIPTOR) as u32);
        put(DESCRIPTOR + 0x1c, files.len() as u32);
        put(DESCRIPTOR + 0x28, files.len() as u32);
        cabinet.extend(table);
        cabinet.extend(data);
        cabinet
    }

    fn open(bytes: Vec<u8>) -> Result<Cabinet<Cursor<Vec<u8>>>, String> {
        Cabinet::open(Cursor::new(bytes))
    }

    /// Where the only file's entry is in a cabinet from `cabinet_of`.
    fn entry_at(bytes: &[u8]) -> usize {
        TABLE + u32_at(bytes, TABLE + 4).unwrap() as usize
    }

    fn set(bytes: &mut [u8], at: usize, value: u32) {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn read_only_file(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
        let mut cabinet = open(bytes)?;
        let member = cabinet.members.first().cloned().ok_or("no member")?;
        cabinet.read(&member, &mut |_| true)
    }

    #[test]
    fn reads_stored_and_deflated_files() {
        let mut cabinet = open(cabinet_of(&[("", "Stored.bin", b"as it is", false), ("Some World\\Part", "Packed.bin", b"in several chunks", true)])).unwrap();
        let paths: Vec<&str> = cabinet.members.iter().map(|member| member.path.as_str()).collect();
        assert_eq!(paths, ["Stored.bin", "Some World/Part/Packed.bin"]);
        let packed = cabinet.find("some world/part/PACKED.BIN").unwrap().clone();
        let stored = cabinet.find("stored.bin").unwrap().clone();
        assert_eq!(cabinet.read(&packed, &mut |_| true).unwrap(), b"in several chunks");
        assert_eq!(cabinet.read(&stored, &mut |_| true).unwrap(), b"as it is");
        assert!(cabinet.read(&packed, &mut |_| false).is_err(), "stopped");
    }

    #[test]
    fn a_cut_cabinet_is_an_error() {
        for compressed in [false, true] {
            let bytes = cabinet_of(&[("Folder", "File.bin", b"some contents", compressed)]);
            assert!(read_only_file(bytes.clone()).is_ok());
            for end in 0..bytes.len() {
                assert!(read_only_file(bytes[..end].to_vec()).is_err(), "cut at {end}");
            }
        }
    }

    #[test]
    fn a_damaged_cabinet_never_panics() {
        let bytes = cabinet_of(&[("Folder", "File.bin", b"some contents", true)]);
        for at in 0..bytes.len() {
            for value in [0, 0x7f, 0xff] {
                let mut changed = bytes.clone();
                changed[at] = value;
                let _ = read_only_file(changed);
            }
        }
        // A chunk's stream whose block check is wrong.
        let mut changed = bytes.clone();
        let data = open(bytes).unwrap().members[0].at as usize;
        changed[data + 5] ^= 0xff;
        assert!(read_only_file(changed).is_err());
    }

    #[test]
    fn places_out_of_range_are_errors() {
        let bytes = cabinet_of(&[("Folder", "File.bin", b"some contents", true)]);
        let entry = entry_at(&bytes);
        // Where, and what it is: a name, the folder, the sizes, the data, the tables.
        for at in [entry, entry + 4, entry + 10, entry + 14, entry + 38, TABLE, TABLE + 4, 12, DESCRIPTOR + 0x0c, DESCRIPTOR + 0x1c, DESCRIPTOR + 0x28] {
            let mut changed = bytes.clone();
            set(&mut changed, at, 0xffff_fff0);
            assert!(read_only_file(changed).is_err(), "field at {at:#x}");
        }
    }

    #[test]
    fn other_formats_and_kinds_are_refused() {
        let bytes = cabinet_of(&[("", "File.bin", b"data", false)]);
        for at in [0, 4] {
            let mut changed = bytes.clone();
            set(&mut changed, at, 0x0600_0000);
            assert!(open(changed).is_err());
        }
        for flag in [SPLIT, OBFUSCATED] {
            let mut changed = bytes.clone();
            let entry = entry_at(&bytes);
            changed[entry + 8] = flag as u8;
            assert!(read_only_file(changed).is_err(), "flag {flag}");
        }
        // A deleted entry is left out, whatever its name says.
        let mut changed = cabinet_of(&[("..", "gone", b"data", false)]);
        let entry = entry_at(&changed);
        changed[entry + 8] = INVALID as u8;
        assert!(open(changed).unwrap().members.is_empty());
    }

    #[test]
    fn no_name_leads_out_of_the_folder() {
        let bad = [
            ("..", "x"), ("", ".."), ("a\\..\\..", "x"), ("", "../x"), ("", "..\\x"), ("", "/etc/passwd"), ("\\Windows", "x"),
            ("\\\\server\\share", "x"), ("C:", "x"), ("", "C:x"), ("C:\\Windows", "x"), ("", "file:stream"), ("a\\.", "x"),
            ("a\\\\b", "x"), ("a ", "x"), ("", "x."), ("", ".. "), ("...", "x"), ("", "NUL"), ("", "con.txt"), ("com1", "x"),
            ("", "Lpt9.dat"), ("", ""), ("", "a\nb"), ("", "what?"),
        ];
        for (folder, name) in bad {
            assert_eq!(safe_path(folder, name), None, "{folder:?} {name:?}");
            assert!(open(cabinet_of(&[(folder, name, b"data", false)])).is_err(), "{folder:?} {name:?}");
        }
        assert_eq!(safe_path("Mountain World\\Part", "a..b.odb").as_deref(), Some("Mountain World/Part/a..b.odb"));
        assert_eq!(safe_path("", "console.txt").as_deref(), Some("console.txt"));
    }
}
