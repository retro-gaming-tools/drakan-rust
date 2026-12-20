//! The community's patched programs, which the port takes as they are: UCyborg's AiO patch and
//! the Community Patch built on it. Both change the official 445 programs' code, which the port
//! doesn't run: it runs its translation of 445's and takes only the data from the player's file.
//! What little of that data the patches changed for their own code is put back in memory. The
//! player's file is never written to.
//!
//! Compared word by word with English 445 (2026-12-17, `docs/original-engine.md`): everything
//! else the patches changed outside the code is texts, or lies in places 445 leaves empty.

use crate::pe::Image;

/// A patched program, known by its hash.
pub(crate) struct Patched {
    pub file: &'static str,
    pub sha256: &'static str,
    /// What the launcher calls the version.
    pub name: &'static str,
    /// Words of the data that 445's code needs as they were: address and value.
    words: &'static [(u32, u32)],
    /// Imports renamed for the patch's own code: the DLL, the name in the file, and 445's.
    imports: &'static [(&'static str, &'static str, &'static str)],
}

/// `Drakan.exe` 0x47a3bc: the handlers in its entry point's exception table, which the patches
/// point at code of their own.
const PROGRAM_WORDS: &[(u32, u32)] = &[(0x47_a3bc, 0x46_47fd), (0x47_a3c0, 0x46_4803)];
/// The patches' message loop calls `GetMessageA` through the import that was `UpdateWindow`.
const PROGRAM_IMPORTS: &[(&str, &str, &str)] = &[("user32.dll", "GetMessageA", "UpdateWindow")];

const AIO: &str = "AiO patch 2.174";
const COMMUNITY: &str = "Community Patch";

static PATCHED: [Patched; 4] = [
    Patched { file: "Drakan.exe", sha256: "0d0cbabc9a2603a9e467c8ee595806edd09c476ba37d9272f9badf0558bb598b", name: AIO, words: PROGRAM_WORDS, imports: PROGRAM_IMPORTS },
    Patched { file: "Dragon.rfl", sha256: "cb5afb2177634f916f24198e278569de15d1d43dd3e6593f65ad0a9be0ed7089", name: AIO, words: &[], imports: &[] },
    // Builds 153.01 and 155.07 hold the same programs.
    Patched { file: "Drakan.exe", sha256: "4bbb5d103b6346839e108bb6b5a3e1644cce1d3773fe744a0da63b5af2af0316", name: COMMUNITY, words: PROGRAM_WORDS, imports: PROGRAM_IMPORTS },
    Patched { file: "Dragon.rfl", sha256: "48735723747c67e256315b349b05f51f64c59bbd8092627a3856f8d028671acf", name: COMMUNITY, words: &[], imports: &[] },
];

/// The patched program that `file` with this SHA-256 is, if it's one.
pub(crate) fn find(file: &str, sha256: &str) -> Option<&'static Patched> {
    PATCHED.iter().find(|patched| patched.file == file && patched.sha256 == sha256)
}

impl Patched {
    /// Puts back what 445's code needs in the loaded image, already at its base.
    pub fn restore(&self, image: &mut Image) {
        for &(address, value) in self.words {
            let at = (address - image.base) as usize;
            image.memory[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        for &(dll, changed, original) in self.imports {
            for import in image.imports.iter_mut().filter(|import| import.dll == dll && import.name.as_deref() == Some(changed)) {
                import.name = Some(original.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pe::Import;

    fn image() -> Image {
        let import = |dll: &str, name: &str| Import { slot: 0, dll: dll.to_string(), name: Some(name.to_string()), ordinal: 0 };
        Image {
            base: 0x40_0000,
            entry: 0,
            is_dll: false,
            memory: vec![0xee; 0x8_0000],
            sections: Vec::new(),
            exports: Vec::new(),
            imports: vec![import("user32.dll", "GetMessageA"), import("user32.dll", "PeekMessageA"), import("other.dll", "GetMessageA")],
            relocated: Vec::new(),
            resources: (0, 0),
        }
    }

    #[test]
    fn a_patched_program_gets_back_what_445s_code_needs_and_nothing_else_changes() {
        for patched in PATCHED.iter().filter(|patched| patched.file == "Drakan.exe") {
            let mut image = image();
            patched.restore(&mut image);
            assert_eq!(image.u32_at(0x47_a3bc), Some(0x46_47fd));
            assert_eq!(image.u32_at(0x47_a3c0), Some(0x46_4803));
            assert_eq!(image.memory.iter().filter(|&&byte| byte != 0xee).count(), 8);
            let names: Vec<_> = image.imports.iter().map(|import| import.name.as_deref().unwrap()).collect();
            assert_eq!(names, ["UpdateWindow", "PeekMessageA", "GetMessageA"]);
        }
    }

    #[test]
    fn a_patched_program_is_known_by_its_file_and_hash() {
        for patched in &PATCHED {
            assert_eq!(patched.sha256.len(), 64);
            assert_eq!(find(patched.file, patched.sha256).map(|found| found.name), Some(patched.name));
            assert!(find("RERES.dll", patched.sha256).is_none());
        }
        assert!(find("Drakan.exe", "aaaa").is_none());
    }

    #[test]
    fn the_names_fit_the_launchers_line() {
        // `Found: NAME, disc image` in 36 characters.
        assert!(PATCHED.iter().all(|patched| patched.name.len() <= 17));
    }
}
