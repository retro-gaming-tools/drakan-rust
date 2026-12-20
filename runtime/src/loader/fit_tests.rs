//! Which other releases of a program the translated code fits (a made-up
//! program, no game data).

use super::{fit, Fit, Module};
use crate::pe::Image;
use sha2::{Digest, Sha256};

const BASE: u32 = 0x40_0000;
/// Where the file holds its code, data and resources; in memory they're at
/// 0x401000, 0x402000 and 0x403000.
const CODE: usize = 0x400;
const DATA: usize = 0x600;
const RESOURCES: usize = 0x800;
const FUNCTION: u32 = BASE + 0x1000;

fn put(file: &mut [u8], at: usize, value: u32) {
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// A Windows program without relocations, with a pointer to its code and a
/// text in its data.
fn program() -> Vec<u8> {
    let mut file = vec![0u8; 0xa00];
    file[..2].copy_from_slice(b"MZ");
    put(&mut file, 0x3c, 0x40);
    file[0x40..0x44].copy_from_slice(b"PE\0\0");
    put(&mut file, 0x44, 0x14c | 3 << 16);
    put(&mut file, 0x54, 224 | 0x102 << 16);
    let optional = 0x58;
    put(&mut file, optional + 16, 0x1000);
    put(&mut file, optional + 28, BASE);
    put(&mut file, optional + 56, 0x4000);
    put(&mut file, optional + 60, 0x400);
    put(&mut file, optional + 96 + 2 * 8, 0x3000);
    put(&mut file, optional + 100 + 2 * 8, 0x200);
    for (index, (rva, at, flags)) in [(0x1000, CODE, 0x6000_0020), (0x2000, DATA, 0xc000_0040), (0x3000, RESOURCES, 0x4000_0040)].into_iter().enumerate() {
        let section = optional + 224 + index * 40;
        put(&mut file, section + 8, 0x200);
        put(&mut file, section + 12, rva);
        put(&mut file, section + 16, 0x200);
        put(&mut file, section + 20, at as u32);
        put(&mut file, section + 36, flags);
    }
    file[CODE] = 0xc3;
    put(&mut file, DATA + 8, FUNCTION);
    file[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Welcome");
    file
}

fn hash(file: &[u8]) -> String {
    Sha256::digest(file).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn leaked(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The module the recompiler would write for this file.
fn translated(file: &[u8]) -> Module {
    let (code, pointers) = Image::parse(file).unwrap().fingerprint();
    Module { file: "GAME.EXE", base: BASE, sha256: leaked(hash(file)), code: leaked(code), pointers: leaked(pointers), name: "" }
}

/// The verdict on the program after a change.
fn changed(change: impl FnOnce(&mut Vec<u8>)) -> Fit {
    let module = translated(&program());
    let mut other = program();
    change(&mut other);
    fit(&module, &other, &hash(&other))
}

#[test]
fn the_translated_release_is_supported_and_a_translation_untested() {
    assert_eq!(changed(|_| {}), Fit::Supported);
    // Another text, another build time in the header.
    assert_eq!(changed(|file| file[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Bonjour")), Fit::Untested);
    assert_eq!(changed(|file| put(file, 0x48, 12345)), Fit::Untested);
    // Resources hold texts whose bytes can look like anything.
    assert_eq!(changed(|file| put(file, RESOURCES + 0x40, FUNCTION + 0x10)), Fit::Untested);
}

#[test]
fn other_code_doesnt_fit() {
    assert_eq!(changed(|file| file[CODE + 1] = 0x90), Fit::Different("its code differs"));
}

#[test]
fn data_naming_other_places_in_the_code_doesnt_fit() {
    let different = Fit::Different("its data names other places in the code");
    assert_eq!(changed(|file| put(file, DATA + 8, FUNCTION + 4)), different);
    assert_eq!(changed(|file| put(file, DATA + 8, 0)), different);
    // At any byte, as the recompiler looks for them.
    assert_eq!(changed(|file| put(file, DATA + 0x41, FUNCTION)), different);
}

#[test]
fn a_program_that_names_its_pointers_is_judged_by_them() {
    let judged = |file: &[u8]| {
        let mut image = Image::parse(file).unwrap();
        image.relocated = vec![BASE + 0x2008];
        image.fingerprint()
    };
    let mut other = program();
    put(&mut other, DATA + 0x40, FUNCTION);
    assert_eq!(judged(&other), judged(&program()));
    put(&mut other, DATA + 8, FUNCTION + 4);
    assert_ne!(judged(&other), judged(&program()));
}

#[test]
fn a_broken_file_doesnt_fit() {
    let unread = Fit::Different("not a program this can read");
    assert_eq!(changed(|file| file.truncate(0x500)), unread);
    assert_eq!(changed(|file| file.truncate(1)), unread);
    assert_eq!(changed(|file| file.fill(0)), unread);
}

#[test]
fn a_community_patchs_program_is_supported_and_named_though_its_code_differs() {
    let aio = "0d0cbabc9a2603a9e467c8ee595806edd09c476ba37d9272f9badf0558bb598b";
    let program = Module { file: "Drakan.exe", base: BASE, sha256: "aaaa", code: "", pointers: "", name: "patch 445" };
    assert_eq!(fit(&program, b"", aio), Fit::Patched("AiO patch 2.174"));
    let library = Module { file: "Dragon.rfl", ..program };
    assert_ne!(fit(&library, b"", aio), Fit::Patched("AiO patch 2.174"));
    // The program names the version, an untested file anywhere still warns.
    let mut found = super::Found::default();
    found.add(1, Fit::Patched("library's"));
    assert_eq!(found, super::Found::default());
    found.add(0, Fit::Patched("program's"));
    found.add(2, Fit::Untested);
    assert_eq!(found, super::Found { untested: true, patch: Some("program's") });
}

#[test]
fn a_release_the_module_lists_is_supported_without_reading_it() {
    // A DLL's translated resources: one hash for each accepted version.
    let module = Module { file: "RERES.dll", base: BASE, sha256: "aaaa bbbb", code: "", pointers: "", name: "" };
    assert_eq!(fit(&module, b"", "bbbb"), Fit::Supported);
    assert_ne!(fit(&module, b"", "cccc"), Fit::Supported);
}
