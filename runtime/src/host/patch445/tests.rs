//! The installer on made-up discs, folders and patches, with no game data.

use super::*;
use crate::host::installshield::tests::cabinet_of;
use crate::host::unzip::tests::zip_of;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};

type Files = &'static [(&'static str, &'static str, &'static str)];

const ENGLISH_DISC: Files = &[
    ("", "Drakan.exe", "english retail program"),
    ("", "Dragon.rfl", "english retail library"),
    ("Some World", "Level.lvl", "english level"),
    ("data", "installer.only", "not installed"),
];
const GERMAN_DISC: Files = &[
    ("", "Drakan.exe", "german retail program"),
    ("", "Dragon.rfl", "german retail library"),
    ("Some World", "Level.lvl", "german level"),
    ("data", "installer.only", "not installed"),
];
const ENGLISH_PATCH: Files = &[
    ("", "Drakan.exe", "program 445"),
    ("", "Dragon.rfl", "library 445"),
    ("", "RERES.dll", "english resources"),
    ("some world", "Classes.odb", "english classes"),
];
const GERMAN_PATCH: Files = &[
    ("", "Drakan.exe", "program 445"),
    ("", "Dragon.rfl", "library 445"),
    ("", "RERES.dll", "german resources"),
    ("some world", "Classes.odb", "german classes"),
];

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The name of an install folder beside the program: `<program>-game`, with `ending`.
fn own(ending: &str) -> String {
    format!("{}{ending}", crate::loader::own_folder_name())
}

fn cabinet(files: Files) -> Vec<u8> {
    let files: Vec<(&str, &str, &[u8], bool)> =
        files.iter().enumerate().map(|(index, (folder, name, contents))| (*folder, *name, contents.as_bytes(), index % 2 == 0)).collect();
    cabinet_of(&files)
}

/// An ISO 9660 image with one folder and one file in it.
fn iso(folder: &str, file: &str, contents: &[u8]) -> Vec<u8> {
    const SECTOR: usize = 2048;
    fn record(name: &[u8], sector: usize, size: usize, flags: u8) -> Vec<u8> {
        let mut record = vec![0u8; (33 + name.len() + 1) & !1];
        record[0] = record.len() as u8;
        record[2..6].copy_from_slice(&(sector as u32).to_le_bytes());
        record[10..14].copy_from_slice(&(size as u32).to_le_bytes());
        record[25] = flags;
        record[32] = name.len() as u8;
        record[33..33 + name.len()].copy_from_slice(name);
        record
    }
    let mut image = vec![0u8; (20 + contents.len().div_ceil(SECTOR)) * SECTOR];
    image[16 * SECTOR + 1..16 * SECTOR + 6].copy_from_slice(b"CD001");
    let mut put = |at: usize, bytes: &[u8]| image[at..at + bytes.len()].copy_from_slice(bytes);
    put(16 * SECTOR + 156, &record(&[0], 18, SECTOR, 2));
    put(18 * SECTOR, &record(folder.as_bytes(), 19, SECTOR, 2));
    put(19 * SECTOR, &record(format!("{file};1").as_bytes(), 20, contents.len(), 0));
    put(20 * SECTOR, contents);
    image
}

/// A player's computer: the discs, folders and patches, and the port's folder.
pub(crate) struct World {
    pub root: PathBuf,
    pub beside: PathBuf,
    pub installer: Installer,
}

impl World {
    pub fn new() -> World {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        // A space and an umlaut, as players' paths have.
        let root = std::env::temp_dir().join(format!("patch445 tëst {} {}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&root);
        let beside = root.join("Spiele für Drakan").join("port");
        std::fs::create_dir_all(&beside).unwrap();
        let mut editions = Vec::new();
        for (language, key, zip, disc_files, patch_files) in [
            ("English", "english", "drak445english.zip", ENGLISH_DISC, ENGLISH_PATCH),
            ("German", "german", "drak445german.zip", GERMAN_DISC, GERMAN_PATCH),
        ] {
            let (disc, patch) = (cabinet(disc_files), cabinet(patch_files));
            let mut manifest = String::from("# made up\n");
            let mut add = |source: &str, path: &str, contents: &str| manifest.push_str(&format!("{source} {} {} {path}\n", contents.len(), sha256(contents.as_bytes())));
            add("disc", "Some World/Level.lvl", disc_files[2].2);
            for index in 0..3 {
                add("patch", patch_files[index].1, patch_files[index].2);
            }
            add("patch", "Some World/Classes.odb", patch_files[3].2);
            editions.push(Edition {
                language,
                key,
                zip,
                disc: leak(sha256(&disc)),
                disc_size: disc.len() as u64,
                disc_front: leak(sha256(&disc[..disc.len().min(0x1_0000)])),
                patch: leak(sha256(&patch)),
                patch_front: leak(sha256(&patch[..patch.len().min(0x1_0000)])),
                retail_program: leak(sha256(disc_files[0].2.as_bytes())),
                manifest: leak(manifest),
            });
        }
        let settings = root.join("settings");
        let only = beside.clone();
        let installer = Installer {
            editions: Box::leak(editions.into_boxed_slice()),
            log_folder: beside.clone(),
            places: Box::new(move || vec![only.clone()]),
            heading: "test".to_string(),
            settings: Box::new(move || Some(settings.clone())),
        };
        std::fs::create_dir_all(root.join("settings")).unwrap();
        World { root, beside, installer }
    }

    /// Changes where installs go and are looked for, as *Files kept* does.
    fn keep(&mut self, places: &[&PathBuf]) {
        let places: Vec<PathBuf> = places.iter().map(|place| (*place).clone()).collect();
        self.installer.places = Box::new(move || places.clone());
    }

    pub fn edition(&self, german: bool) -> &'static Edition {
        &self.installer.editions[usize::from(german)]
    }

    fn name(german: bool) -> &'static str {
        if german { "german" } else { "english" }
    }

    pub fn put(&self, path: &str, bytes: &[u8]) -> PathBuf {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// The CD, or a copy of it.
    pub fn disc(&self, german: bool) -> PathBuf {
        let folder = format!("{} CD", World::name(german));
        self.put(&format!("{folder}/Setup/data1.cab"), &cabinet(if german { GERMAN_DISC } else { ENGLISH_DISC }));
        self.put(&format!("{folder}/Setup/SETUP.EXE"), b"never run");
        // Lies there on the real discs, and has an image's extension.
        self.put(&format!("{folder}/Setup/layout.bin"), b"layout");
        self.root.join(folder)
    }

    /// A folder with a `.cue` and its image; returns the `.cue`.
    pub fn image(&self, german: bool) -> PathBuf {
        let name = World::name(german);
        self.put(&format!("{name} image/{name}.bin"), &iso("SETUP", "DATA1.CAB", &cabinet(if german { GERMAN_DISC } else { ENGLISH_DISC })));
        let sheet = format!("FILE \"{name}.bin\" BINARY\r\n  TRACK 01 MODE1/2048\r\n    INDEX 01 00:00:00\r\n  TRACK 02 AUDIO\r\n    INDEX 01 00:00:20\r\n");
        self.put(&format!("{name} image/{name}.cue"), sheet.as_bytes())
    }

    /// An installed, unpatched game, with the player's options and a save.
    pub fn retail(&self, german: bool) -> PathBuf {
        let folder = format!("{} installed", World::name(german));
        for (place, name, contents) in &(if german { GERMAN_DISC } else { ENGLISH_DISC })[..3] {
            // Installed copies don't all spell names alike.
            let path = if place.is_empty() { format!("{folder}/{name}") } else { format!("{folder}/{}/{}", place.to_uppercase(), name.to_lowercase()) };
            self.put(&path, contents.as_bytes());
        }
        self.put(&format!("{folder}/drakan.cfg"), b"the player's keys");
        self.put(&format!("{folder}/Saves/old.rsg"), b"a save from before 445");
        self.root.join(folder)
    }

    pub fn patch_zip(&self, german: bool) -> PathBuf {
        let name = format!("drak445{}.zip", World::name(german));
        self.put(&format!("downloads/{name}"), &zip_of(&[("SETUP.EXE", b"never run"), ("data1.cab", &cabinet(if german { GERMAN_PATCH } else { ENGLISH_PATCH }))]))
    }

    pub fn base(&self, place: &Path) -> Base {
        match self.installer.examine(&place.display().to_string()) {
            Chosen::Unpatched(base) => base,
            Chosen::Refused(refused) => panic!("{}: {refused}", place.display()),
            Chosen::Other => panic!("{} wasn't recognised", place.display()),
        }
    }

    fn refusal(&self, place: &Path) -> Problem {
        match self.installer.examine(&place.display().to_string()) {
            Chosen::Refused(refused) => refused,
            _ => panic!("{} wasn't refused", place.display()),
        }
    }

    pub fn install(&self, place: &Path, german: bool) -> Result<PathBuf, Problem> {
        let base = self.base(place);
        let patch = self.installer.read_patch(&self.patch_zip(german), base.edition)?;
        self.installer.install(&base, &patch, &mut |_, _| true)
    }

    /// What lies beside the program, without the log.
    fn beside_program(&self) -> Vec<String> {
        let mut names: Vec<String> =
            std::fs::read_dir(&self.beside).unwrap().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| *name != log_name()).collect();
        names.sort();
        names
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.beside.join(log_name())).unwrap()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Every file under a folder, and when it was written.
fn snapshot(folder: &Path) -> BTreeMap<PathBuf, (Vec<u8>, std::time::SystemTime)> {
    let (mut found, mut left) = (BTreeMap::new(), vec![folder.to_path_buf()]);
    while let Some(path) = left.pop() {
        for entry in std::fs::read_dir(&path).unwrap().flatten() {
            let path = entry.path();
            let written = entry.metadata().unwrap().modified().unwrap();
            if path.is_dir() {
                found.insert(path.clone(), (Vec::new(), written));
                left.push(path);
            } else {
                found.insert(path.clone(), (std::fs::read(&path).unwrap(), written));
            }
        }
    }
    found
}

fn expect_install(world: &World, folder: &Path, german: bool) {
    let files = world.edition(german).files();
    assert_eq!(files.len(), 5);
    for file in files {
        assert_eq!(sha256(&std::fs::read(folder.join(file.path)).unwrap()), file.sha256, "{}", file.path);
    }
    assert!(!folder.join("data").exists(), "the installer's own files are left out");
    assert!(!folder.join("some world").exists(), "a folder has the manifest's spelling");
    assert!(!folder.join(UNFINISHED).exists());
    assert!(holds(folder, world.edition(german)));
}

#[test]
fn installs_from_an_image_a_disc_and_a_folder() {
    for german in [false, true] {
        for source in 0..3 {
            let world = World::new();
            let place = [world.image(german), world.disc(german), world.retail(german)][source].clone();
            world.patch_zip(german);
            let players = |world: &World| {
                let mut all = snapshot(&world.root);
                all.retain(|path, _| !path.starts_with(world.root.join("Spiele für Drakan")) && !path.starts_with(world.root.join("settings")));
                // The test writes the zip again before installing.
                all.retain(|path, _| !path.starts_with(world.root.join("downloads")));
                all
            };
            let before = players(&world);
            let installed = world.install(&place, german).unwrap();
            assert_eq!(installed, world.beside.join(own("")));
            expect_install(&world, &installed, german);
            assert!(before == players(&world), "the player's files changed");
            // The player's options come along from a folder. Saves from before 445 don't.
            assert_eq!(installed.join(PLAYERS_OPTIONS).exists(), source == 2);
            assert!(!installed.join("Saves").exists());
            assert_eq!(installed.join(KEPT_SHEET).exists(), source == 0);
            assert_eq!(world.beside_program(), [own("")]);
        }
    }
}

#[test]
fn the_patch_file_is_only_read() {
    let world = World::new();
    let zip = world.patch_zip(true);
    let before = snapshot(zip.parent().unwrap());
    let base = world.base(&world.disc(true));
    let patch = world.installer.read_patch(&zip, base.edition).unwrap();
    world.installer.install(&base, &patch, &mut |_, _| true).unwrap();
    assert!(before == snapshot(zip.parent().unwrap()));
}

#[test]
fn the_cabinet_of_the_zip_is_taken_too() {
    let world = World::new();
    let file = world.put("unzipped/data1.cab", &cabinet(GERMAN_PATCH));
    assert!(world.installer.looks_like_patch(&file, false));
    assert_eq!(world.installer.read_patch(&file, world.edition(true)).unwrap().edition.language, "German");
}

#[test]
fn the_other_languages_patch_is_refused() {
    let world = World::new();
    assert_eq!(world.install(&world.disc(false), true).unwrap_err().short, "Needs the English patch, not German");
    assert_eq!(world.install(&world.disc(true), false).unwrap_err().short, "Needs the German patch, not English");
    // Also when a checked patch meets another game.
    let patch = world.installer.read_patch(&world.patch_zip(false), world.edition(false)).unwrap();
    assert!(world.installer.install(&world.base(&world.disc(true)), &patch, &mut |_, _| true).is_err());
    assert!(world.beside_program().is_empty());
}

#[test]
fn wrong_and_damaged_patch_files_are_refused() {
    let world = World::new();
    let good = cabinet(GERMAN_PATCH);
    let zip = zip_of(&[("data1.cab", &good)]);
    let mut changed = good.clone();
    *changed.last_mut().unwrap() ^= 1;
    let cases = [
        (world.put("bad/holiday.zip", &zip_of(&[("photo.jpg", b"photo")])), NOT_THE_PATCH),
        (world.put("bad/notes.zip", b"not a zip at all"), NOT_THE_PATCH),
        (world.root.join("bad/not-there.zip"), NOT_THE_PATCH),
        (world.put("bad/cut.zip", &zip[..zip.len() - 30]), PATCH_DAMAGED),
        (world.put("bad/cut.cab", &good[..0x250]), PATCH_DAMAGED),
        (world.put("bad/changed.cab", &changed), PATCH_UNKNOWN),
        (world.put("bad/disc.cab", &cabinet(GERMAN_DISC)), DISC_AS_PATCH),
    ];
    for (file, expected) in cases {
        assert_eq!(world.installer.read_patch(&file, world.edition(true)).err().unwrap().short, expected, "{}", file.display());
    }
}

/// A cabinet with the patch's tables and damage behind them, as with the
/// real ones, whose tables fit in the first 64 KiB.
#[test]
fn damage_behind_the_tables_is_told_apart() {
    let mut world = World::new();
    let padding = vec![7u8; 0x1_1000];
    let good = cabinet_of(&[("", "Drakan.exe", b"program", false), ("", "Dragon.rfl", b"library", false), ("", "padding", &padding, false)]);
    let mut changed = good.clone();
    *changed.last_mut().unwrap() ^= 1;
    let front = leak(sha256(&good[..0x1_0000]));
    let editions = |disc_front, patch_front| -> &'static [Edition] {
        Box::leak(Box::new([Edition {
            language: "English",
            key: "english",
            zip: "drak445english.zip",
            disc: "",
            disc_size: good.len() as u64,
            disc_front,
            patch: "",
            patch_front,
            retail_program: "",
            manifest: "",
        }]))
    };
    world.installer.editions = editions("", front);
    let file = world.put("bad/changed.cab", &changed);
    assert_eq!(world.installer.read_patch(&file, &world.installer.editions[0]).err().unwrap().short, PATCH_DAMAGED);
    world.installer.editions = editions(front, "");
    let cut = world.put("cut CD/Setup/data1.cab", &good[..good.len() - 9]);
    assert_eq!(world.refusal(cut.parent().unwrap().parent().unwrap()).short, DISC_DAMAGED);
}

#[test]
fn a_damaged_disc_leaves_no_install() {
    let mut world = World::new();
    let mut bytes = cabinet(GERMAN_DISC);
    let member = Cabinet::open(Cursor::new(bytes.clone())).unwrap().find("Some World/Level.lvl").unwrap().clone();
    // Same size and tables, other contents: only the install can tell.
    bytes[member.at as usize + 7] ^= 1;
    world.put("damaged CD/Setup/data1.cab", &bytes);
    let editions: Vec<Edition> = world
        .installer
        .editions
        .iter()
        .map(|edition| Edition { disc_front: if edition.key == "german" { leak(sha256(&bytes)) } else { edition.disc_front }, ..*edition })
        .collect();
    world.installer.editions = Box::leak(editions.into_boxed_slice());
    assert_eq!(world.install(&world.root.join("damaged CD"), true).unwrap_err().short, DISC_DAMAGED);
    assert!(world.beside_program().is_empty());
}

#[test]
fn unknown_discs_and_folders_are_refused_and_their_hash_logged() {
    let world = World::new();
    let unknown = cabinet(&[("", "Drakan.exe", "budget program"), ("", "Dragon.rfl", "budget library")]);
    world.put("budget CD/SETUP/DATA1.CAB", &unknown);
    assert_eq!(world.refusal(&world.root.join("budget CD")).short, DISC_UNKNOWN);
    assert!(world.log().contains(&sha256(&unknown)));

    world.put("odd CD/Setup/data1.cab", b"MSCF, another kind of cabinet");
    assert_eq!(world.refusal(&world.root.join("odd CD")).short, DISC_UNREADABLE);
    assert!(world.log().contains(&sha256(b"MSCF, another kind of cabinet")));

    world.put("other installed/Drakan.exe", b"another pressing");
    world.put("other installed/Dragon.rfl", b"its library");
    assert_eq!(world.refusal(&world.root.join("other installed")).short, FOLDER_UNKNOWN);
    assert!(world.log().contains(&sha256(b"another pressing")));

    world.put("patch folder/data1.cab", &cabinet(ENGLISH_PATCH));
    assert_eq!(world.refusal(&world.root.join("patch folder")).short, PATCH_AS_DISC);

    // Other programs' installers and other folders are none of this installer's business.
    world.put("other CD/Setup/data1.cab", &cabinet(&[("", "Other.exe", "another game")]));
    for place in [world.root.join("other CD"), world.root.join("settings"), PathBuf::new()] {
        assert!(matches!(world.installer.examine(&place.display().to_string()), Chosen::Other), "{}", place.display());
    }
}

#[test]
fn a_changed_folder_leaves_no_install() {
    for contents in [Some(&b"GERMAN LEVEL"[..]), Some(&b"short"[..]), None] {
        let world = World::new();
        let folder = world.retail(true);
        let level = folder.join("SOME WORLD/level.lvl");
        match contents {
            Some(contents) => std::fs::write(level, contents).unwrap(),
            None => std::fs::remove_file(level).unwrap(),
        }
        assert_eq!(world.install(&folder, true).unwrap_err().short, FOLDER_DIFFERS);
        assert!(world.beside_program().is_empty());
    }
}

#[test]
fn the_players_folder_is_never_the_target() {
    let mut world = World::new();
    for place in [world.retail(true), world.disc(true)] {
        for inside in [place.clone(), place.join("port"), place.join("not made").join("yet")] {
            if inside.file_name().is_some_and(|name| name == "port") {
                std::fs::create_dir_all(&inside).unwrap();
            }
            world.installer.log_folder = inside.clone();
            world.keep(&[&inside]);
            let before = snapshot(&place);
            assert_eq!(world.install(&place, true).unwrap_err().short, INSIDE_THE_GAME);
            assert!(before == snapshot(&place), "not even a log goes into it");
        }
    }
    // The disc, when its Setup folder was chosen.
    let disc = world.disc(true);
    world.installer.log_folder = disc.clone();
    world.keep(&[&disc]);
    assert_eq!(world.install(&disc.join("Setup"), true).unwrap_err().short, INSIDE_THE_GAME);
}

#[test]
fn installs_go_where_files_are_kept() {
    let mut world = World::new();
    let (beside, data) = (world.beside.clone(), world.root.join("data").join("drakan-rust"));
    let place = world.disc(false);
    // *Home (XDG)*: the data folder, which needn't be there yet.
    world.keep(&[&data, &beside]);
    let installed = world.install(&place, false).unwrap();
    assert_eq!(installed, data.join(own("")));
    expect_install(&world, &installed, false);
    assert!(world.beside_program().is_empty());
    // Back to *Beside program*: the install made before stays in use.
    world.keep(&[&beside, &data]);
    assert_eq!(world.install(&place, false).unwrap(), installed);
    assert!(world.beside_program().is_empty());
}

#[test]
fn an_install_beside_the_program_stays_in_use_with_files_kept_at_home() {
    let mut world = World::new();
    let (beside, data) = (world.beside.clone(), world.root.join("data"));
    let place = world.disc(false);
    // Earlier builds put every install here, whatever the choice.
    let installed = world.install(&place, false).unwrap();
    world.keep(&[&data, &beside]);
    assert_eq!(world.installer.installed(world.edition(false)), Some(installed.clone()));
    assert_eq!(world.install(&place, false).unwrap(), installed);
    assert!(!data.exists());
    // The other language's goes where files are kept now.
    assert_eq!(world.install(&world.disc(true), true).unwrap(), data.join(own("")));
}

#[test]
fn a_port_in_the_players_folder_can_install_at_home() {
    let mut world = World::new();
    let place = world.retail(false);
    let (inside, data) = (place.join("port"), world.root.join("data"));
    std::fs::create_dir_all(&inside).unwrap();
    world.installer.log_folder = data.clone();
    world.keep(&[&data, &inside]);
    let before = snapshot(&place);
    assert_eq!(world.install(&place, false).unwrap(), data.join(own("")));
    assert!(before == snapshot(&place), "the player's folder is untouched");
}

#[test]
fn the_places_are_files_kept_then_the_others_once_each() {
    let (program, data) = (std::env::temp_dir().join("program"), std::env::temp_dir().join("data"));
    // *Beside program*.
    assert_eq!(install_places(Some(program.clone()), Some(program.clone()), Some(data.clone())), [program.clone(), data.clone()]);
    // *Home (XDG)*.
    assert_eq!(install_places(Some(data.clone()), Some(program.clone()), Some(data.clone())), [data.clone(), program.clone()]);
    // Windows has no XDG folders.
    assert_eq!(install_places(Some(program.clone()), Some(program.clone()), None), [program]);
}

#[test]
fn no_space_writes_nothing() {
    let world = World::new();
    let base = world.base(&world.disc(false));
    let patch = world.installer.read_patch(&world.patch_zip(false), base.edition).unwrap();
    let target = world.beside.join(own(""));
    let found = make_install(&base, &patch, &target, &|_| Some(1000), &mut |_, _| true).unwrap_err();
    assert!(found.short.starts_with("Not enough space"), "{found}");
    assert!(world.beside_program().is_empty());
    // A file system that doesn't say doesn't stop it.
    make_install(&base, &patch, &target, &|_| None, &mut |_, _| true).unwrap();
}

#[test]
fn the_free_space_is_known_here() {
    assert!(crate::sys::free_space(&std::env::temp_dir()).is_some_and(|free| free > 0));
}

#[test]
fn stopping_at_any_point_leaves_no_install() {
    let world = World::new();
    for place in [world.image(true), world.retail(true)] {
        let base = world.base(&place);
        let patch = world.installer.read_patch(&world.patch_zip(true), base.edition).unwrap();
        for stop in 0.. {
            let mut steps = 0;
            let result = world.installer.install(&base, &patch, &mut |_, _| {
                steps += 1;
                steps <= stop
            });
            match result {
                Err(found) => {
                    assert_eq!(found.short, STOPPED);
                    assert!(world.beside_program().is_empty(), "left after stopping at {stop}");
                }
                Ok(folder) => {
                    assert!(stop > 4);
                    std::fs::remove_dir_all(folder).unwrap();
                    break;
                }
            }
        }
    }
}

#[test]
fn the_programs_are_written_last() {
    let world = World::new();
    let base = world.base(&world.retail(true));
    let patch = world.installer.read_patch(&world.patch_zip(true), base.edition).unwrap();
    let staging = world.beside.join(own(".installing"));
    world
        .installer
        .install(&base, &patch, &mut |_, _| {
            if PROGRAMS.iter().any(|name| staging.join(name).exists()) {
                for other in ["Some World/Level.lvl", "Some World/Classes.odb"] {
                    assert!(staging.join(other).exists(), "a program before {other}");
                }
            }
            true
        })
        .unwrap();
}

#[test]
fn an_interrupted_install_is_not_used_and_is_made_again() {
    let world = World::new();
    let edition = world.edition(true);
    // The power went: all but the rename.
    let left = world.beside.join(own(".installing"));
    std::fs::create_dir_all(&left).unwrap();
    std::fs::write(left.join(UNFINISHED), "unfinished").unwrap();
    std::fs::write(left.join("Drakan.exe"), "half").unwrap();
    assert!(world.installer.installed(edition).is_none());
    let installed = world.install(&world.disc(true), true).unwrap();
    expect_install(&world, &installed, true);
    assert_eq!(world.beside_program(), [own("")]);
}

#[test]
fn someone_elses_folder_of_the_temporary_name_is_left_alone() {
    let world = World::new();
    let theirs = world.beside.join(own(".installing"));
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::write(theirs.join("diary.txt"), "theirs").unwrap();
    assert_eq!(world.install(&world.disc(true), true).unwrap_err().short, STAGING_IN_THE_WAY);
    assert_eq!(std::fs::read_to_string(theirs.join("diary.txt")).unwrap(), "theirs");
}

/// Extreme Assault's bug: another version's install was taken for the chosen image.
#[test]
fn another_languages_install_is_never_reused() {
    for first in [false, true] {
        let world = World::new();
        let one = world.install(&world.image(first), first).unwrap();
        assert!(world.installer.installed(world.edition(!first)).is_none());
        let other = world.install(&world.image(!first), !first).unwrap();
        assert_eq!(other, world.beside.join(own(&format!("-{}", World::name(!first)))));
        expect_install(&world, &one, first);
        expect_install(&world, &other, !first);
        assert_eq!(world.installer.installed(world.edition(first)), Some(one.clone()));
        assert_eq!(world.installer.installed(world.edition(!first)), Some(other.clone()));
        // It stays in use when the first folder has gone since.
        std::fs::remove_dir_all(one).unwrap();
        assert_eq!(world.installer.installed(world.edition(!first)), Some(other));
    }
}

#[test]
fn only_a_whole_install_of_this_disc_is_reused() {
    let world = World::new();
    let place = world.disc(false);
    let edition = world.edition(false);
    let installed = world.install(&place, false).unwrap();
    let marker = installed.join(FINISHED);
    let text = std::fs::read_to_string(&marker).unwrap();
    // Reused as it is, with the player's saves.
    std::fs::create_dir_all(installed.join("Saves")).unwrap();
    std::fs::write(installed.join("Saves/new.rsg"), "progress").unwrap();
    assert_eq!(world.install(&place, false).unwrap(), installed);
    assert!(installed.join("Saves/new.rsg").exists());

    std::fs::write(&marker, text.replace(edition.disc, "0000")).unwrap();
    assert!(!holds(&installed, edition), "another disc");
    std::fs::write(&marker, &text[..text.len() - 3]).unwrap();
    assert!(!holds(&installed, edition), "a cut marker");
    std::fs::remove_file(&marker).unwrap();
    assert!(!holds(&installed, edition), "no marker");
    std::fs::write(&marker, &text).unwrap();
    std::fs::remove_file(installed.join("Some World/Classes.odb")).unwrap();
    assert!(!holds(&installed, edition), "a file missing");
    // It isn't written over: the new one goes beside it.
    assert_eq!(world.install(&place, false).unwrap(), world.beside.join(own("-english")));
    std::fs::write(installed.join("Some World/Classes.odb"), "a mod").unwrap();
    assert!(holds(&installed, edition), "the player's mods stay");
    std::fs::write(installed.join("RERES.dll"), "other resources").unwrap();
    assert!(!holds(&installed, edition), "another program file");
}

#[test]
fn taken_names_are_refused() {
    let world = World::new();
    std::fs::create_dir_all(world.beside.join(own(""))).unwrap();
    std::fs::write(world.beside.join(own("-english")), "a file").unwrap();
    assert_eq!(world.install(&world.disc(false), false).unwrap_err().short, TARGETS_TAKEN);
}

#[test]
fn another_ports_game_folder_is_left_alone() {
    let world = World::new();
    let theirs = world.beside.join("game");
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::write(theirs.join("OTHER.EXE"), "theirs").unwrap();
    assert_eq!(world.install(&world.disc(false), false).unwrap(), world.beside.join(own("")));
    assert_eq!(std::fs::read_to_string(theirs.join("OTHER.EXE")).unwrap(), "theirs");
}

#[test]
fn an_earlier_builds_install_stays_in_use() {
    for earlier in ["game", "game-english"] {
        let world = World::new();
        let place = world.disc(false);
        let installed = world.install(&place, false).unwrap();
        let earlier = world.beside.join(earlier);
        std::fs::rename(&installed, &earlier).unwrap();
        assert_eq!(world.installer.installed(world.edition(false)), Some(earlier.clone()));
        assert_eq!(world.install(&place, false).unwrap(), earlier);
        assert_eq!(world.installer.installed(world.edition(true)), None);
    }
}

#[test]
fn the_link_to_the_images_music_has_its_full_path() {
    let world = World::new();
    let cue = world.image(true);
    let install = world.install(&cue, true).unwrap();
    let kept = std::fs::read_to_string(install.join(KEPT_SHEET)).unwrap();
    let bin = plain(&std::fs::canonicalize(cue.with_extension("bin")).unwrap());
    assert!(kept.starts_with(&format!("FILE \"{bin}\" BINARY\n")), "{kept}");
    assert!(kept.contains("TRACK 02 AUDIO"));
    // The image moved: the link follows at the next start.
    let moved = world.root.join("moved");
    std::fs::rename(cue.parent().unwrap(), &moved).unwrap();
    let cue = moved.join("german.cue");
    world.installer.link_music(&world.base(&cue), &install);
    assert!(std::fs::read_to_string(install.join(KEPT_SHEET)).unwrap().contains("moved"));
}

#[test]
fn a_setup_file_stands_for_its_disc() {
    let world = World::new();
    let disc = world.disc(true);
    assert_eq!(disc_of_setup_file(&disc.join("Setup/SETUP.EXE")), Some(disc.clone()));
    assert_eq!(disc_of_setup_file(&world.retail(true).join("Drakan.exe")), None);
    assert!(world.installer.is_base_folder(&disc.join("Setup")), "layout.bin isn't the game");
}

#[test]
fn the_real_manifests_are_whole_and_safe() {
    let hex = |text: &str| text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    for (edition, patched) in EDITIONS.iter().zip([42, 44, 44, 44]) {
        let files = edition.files();
        assert_eq!(files.len(), edition.manifest.lines().filter(|line| !line.starts_with('#')).count(), "every line reads");
        assert_eq!(files.iter().filter(|file| file.from_patch).count(), patched);
        assert_eq!(files.iter().filter(|file| !file.from_patch).count(), 187);
        let mut paths: Vec<String> = Vec::new();
        for file in &files {
            assert_eq!(safe_path("", file.path).as_deref(), Some(file.path));
            assert!(hex(file.sha256), "{}", file.path);
            paths.push(file.path.to_lowercase());
        }
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), files.len(), "{}: a path twice", edition.language);
        assert_eq!(files.iter().filter(|file| file.is_program() && file.from_patch).count(), 3);
        for name in [edition.disc, edition.disc_front, edition.patch, edition.patch_front, edition.retail_program] {
            assert!(hex(name));
        }
    }
}

/// A language is found by its disc, its patch and its retail program: two editions sharing one would
/// take each other's files.
#[test]
fn no_two_editions_share_a_disc_a_patch_or_a_program() {
    for (index, edition) in EDITIONS.iter().enumerate() {
        for other in &EDITIONS[index + 1..] {
            assert_ne!(edition.disc, other.disc, "{} and {}", edition.language, other.language);
            assert_ne!(edition.disc_front, other.disc_front, "{} and {}", edition.language, other.language);
            assert_ne!(edition.patch, other.patch, "{} and {}", edition.language, other.language);
            assert_ne!(edition.patch_front, other.patch_front, "{} and {}", edition.language, other.language);
            assert_ne!(edition.retail_program, other.retail_program, "{} and {}", edition.language, other.language);
            assert_ne!(edition.key, other.key);
            assert_ne!(edition.zip, other.zip);
        }
    }
}

#[test]
fn every_text_fits_the_launcher() {
    const ROOM: usize = 36;
    for text in [
        NOT_THE_PATCH, PATCH_DAMAGED, PATCH_UNKNOWN, DISC_AS_PATCH, PATCH_AS_DISC, DISC_UNKNOWN, DISC_UNREADABLE, DISC_DAMAGED, FOLDER_UNKNOWN,
        FOLDER_DIFFERS, INSIDE_THE_GAME, CANT_WRITE, NO_BASE, STOPPED, TARGETS_TAKEN, STAGING_IN_THE_WAY,
        "Not enough space: 9999 MB needed", "Needs the English patch, not German", "Needs the German patch, not English",
    ] {
        assert!(text.len() <= ROOM, "{text}");
    }
}
