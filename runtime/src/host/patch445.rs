//! Installs Drakan's official patch 445 for a player who has the base game: a
//! disc image, the CD or a copy of it, or an installed, unpatched folder, and
//! the patch file they downloaded themselves. The port never downloads it.
//!
//! The patch holds whole files, so an install is the base game's files and
//! then the patch's, each checked against the language's manifest
//! (`patch445/*.txt`: names, sizes and hashes, no game data) before it's
//! written. Only the manifest's paths are ever written, never a cabinet's.
//!
//! The player's image, disc, folder and patch file are only read. An install
//! is made in a folder of its own beside the target and takes the target's
//! name only when it's whole, with a marker saying which disc it came from,
//! so that it's never taken for another language's.

use crate::host::installshield::{safe_path, Cabinet};
use crate::host::{disc, launcher, unzip};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Where players get the patch (the user's `Patches/Links.txt`).
pub(crate) const DOWNLOAD: &str = "patches-scrolls.de/patch/1336/7/23502";

const CABINET: &str = "data1.cab";
/// Both patch files have under 7 MB.
const BIGGEST_PATCH: u64 = 64 << 20;
/// For the folders, the settings, and what's left of the disk afterwards.
const SPARE_SPACE: u64 = 16 << 20;
/// The files whose code the port translates. They're written last, so that an
/// unfinished folder never passes the game's file check.
const PROGRAMS: [&str; 3] = ["Drakan.exe", "Dragon.rfl", "RERES.dll"];
/// The player's options and keys, copied from an installed folder.
const PLAYERS_OPTIONS: &str = "Drakan.cfg";
/// In a finished install, with the disc it came from.
const FINISHED: &str = "drakan-445-install.txt";
/// In the folder an install is being made in.
const UNFINISHED: &str = "unfinished-install.txt";
/// The image's sheet, for its CD music, with the image's full path.
const KEPT_SHEET: &str = "disc.cue";
/// The log, `<program>.log` as the launcher's settings are named.
fn log_name() -> String {
    format!("{}.log", launcher::program_name())
}

// What the launcher's status line says: 36 characters at most (a test checks).
const NOT_THE_PATCH: &str = "That isn't patch 445";
const PATCH_DAMAGED: &str = "The patch file is damaged";
const PATCH_UNKNOWN: &str = "Unknown patch: send us the log";
const DISC_AS_PATCH: &str = "That's the disc: pick the patch file";
const PATCH_AS_DISC: &str = "That's the patch: choose the disc";
const DISC_UNKNOWN: &str = "Unknown disc: send us the log";
const DISC_UNREADABLE: &str = "Can't read data1.cab: see the log";
const DISC_DAMAGED: &str = "The disc's data1.cab is damaged";
const FOLDER_UNKNOWN: &str = "Unknown version: send the log";
const FOLDER_DIFFERS: &str = "Game files differ: see the log";
const INSIDE_THE_GAME: &str = "Move the port out of the game folder";
const STAGING_IN_THE_WAY: &str = "The .installing folder is in the way";
const TARGETS_TAKEN: &str = "Both install folders are taken";
const CANT_WRITE:&str = "Can't write the install: see the log";
pub(crate) const NO_BASE: &str = "Choose the game's disc first";
pub(crate) const STOPPED: &str = "Stopped: patch 445 isn't installed";

/// One language's base game and patch.
pub(crate) struct Edition {
    pub language: &'static str,
    /// Names the install's folder when the first name is taken.
    key: &'static str,
    /// The patch file to ask for.
    pub zip: &'static str,
    /// The whole cabinet's SHA-256, which an install's marker names.
    disc: &'static str,
    disc_size: u64,
    /// The SHA-256 of its first 64 KiB, which hold all of its tables.
    disc_front: &'static str,
    patch: &'static str,
    patch_front: &'static str,
    /// The unpatched `Drakan.exe`, which differs by language.
    retail_program: &'static str,
    manifest: &'static str,
}

pub(crate) static EDITIONS: [Edition; 4] = [
    Edition {
        language: "English",
        key: "english",
        zip: "drak445english.zip",
        disc: "d6b78b161eb5ed494ae76dae6c157b29c10822dc50b087708ec0de4bd6e08fc8",
        disc_size: 280_876_551,
        disc_front: "9ca0b6bc04b649678ff37f8daf8e0d856da48d9795e82cc3787fc0e4b331c566",
        patch: "b2c2df26407a918162961ebb44e135d1ff2b61830f02f141409b0b2cb2002e22",
        patch_front: "bc941bc185b85b72c06d3d6adb1da70991b392ace0e5f4ed18830cd5519121e1",
        retail_program: "23630f48e20e8a9f42026501165ae1df407cfcee545a784ec930a4c25ee70648",
        manifest: include_str!("patch445/english.txt"),
    },
    Edition {
        language: "German",
        key: "german",
        zip: "drak445german.zip",
        disc: "6ce3be4b4510663014144fcbc7d09c1298081b8bb2e1c63b7bfeff2c75964272",
        disc_size: 286_219_368,
        disc_front: "05d3c615dad81bffd872a3557bfc598437ff34681aac2a18c597a04c84008fd7",
        patch: "4e88701386279a3d9d2a42db1a8b47c5d3d23690d1f688a767d613767303cdfd",
        patch_front: "9e8b79630273546f9d6eadb66321e885bc842fbd00dd559355f19518008b13b6",
        retail_program: "5077b887f43f565a7311a73c5e3aa1682d25b157c94c67d07d212ff939560b7e",
        manifest: include_str!("patch445/german.txt"),
    },
    Edition {
        language: "French",
        key: "french",
        zip: "drak445french.zip",
        disc: "f4af4250567dcacd6990ff5e910ebf9d37a449f4f94ba7c0070a9b395c3f0fa3",
        disc_size: 273_679_281,
        disc_front: "c96283f7379ad8f085edd40c6fc01861a371b5caeddc2f0fbaca0774c001f5af",
        patch: "05392be90f576da87ac8b181cdb020cc91a457c13acc9f18903bbe54a5d01798",
        patch_front: "68e52cf782ead3a60a6475103c3bff44cb02e744b5c2a1ecabf0a34fd5fc08c5",
        retail_program: "3c81077c6e74e1e5971807fcf44d7f92c13de3b71b309af8b400c8f8c9604d78",
        manifest: include_str!("patch445/french.txt"),
    },
    Edition {
        language: "Italian",
        key: "italian",
        zip: "drak445italian.zip",
        disc: "34b1e0889c15de043619a514a4b6eb84a96f8727905d2b00108ebf761f82ac3c",
        disc_size: 279_618_089,
        disc_front: "60c4bd9bd48610b1a67afd4688ab2e2fbfb8b85906361eb5f82909ac2026ddf1",
        patch: "3acb643947c55fbe7267ac4fcd5cdaf50a981a721b25a60cbd11dfe2f9eccdec",
        patch_front: "99f6fd8c0195f531976b67b502b6819572d7bab32b7f8690d799b8d6f0033577",
        retail_program: "3f51db8b8d2bffd79c78f50484bdf13580daf7577a1e7d7fc7776ff06085f174",
        manifest: include_str!("patch445/italian.txt"),
    },
];

/// A line of a manifest.
struct Wanted {
    from_patch: bool,
    size: u64,
    sha256: &'static str,
    path: &'static str,
}

impl Edition {
    fn files(&self) -> Vec<Wanted> {
        self.manifest
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| {
                let mut parts = line.splitn(4, ' ');
                let from_patch = parts.next()? == "patch";
                let (size, sha256, path) = (parts.next()?.parse().ok()?, parts.next()?, parts.next()?);
                Some(Wanted { from_patch, size, sha256, path })
            })
            .collect()
    }
}

impl Wanted {
    fn is_program(&self) -> bool {
        PROGRAMS.iter().any(|name| name.eq_ignore_ascii_case(self.path))
    }
}

/// What went wrong: a line for the launcher, and the rest for the log.
#[derive(Debug)]
pub(crate) struct Problem {
    pub short: String,
    pub detail: String,
}

fn problem(short: impl Into<String>, detail: impl Into<String>) -> Problem {
    Problem { short: short.into(), detail: detail.into() }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(out, "{}\n{}", self.short, self.detail)
    }
}

#[derive(Clone)]
enum Source {
    /// A `data1.cab` of the CD or a copy of it.
    Cabinet(PathBuf),
    Image(disc::Entry),
    Installed,
}

/// A base game that patch 445 can be installed for.
#[derive(Clone)]
pub(crate) struct Base {
    pub edition: &'static Edition,
    source: Source,
    chosen: PathBuf,
}

impl Base {
    /// "CD" for an image or a disc, "game" for an installed folder.
    pub fn kind(&self) -> &'static str {
        if matches!(self.source, Source::Installed) { "game" } else { "CD" }
    }

    /// The player's folder, which nothing may be written to.
    fn players_folder(&self) -> Option<PathBuf> {
        match &self.source {
            Source::Image(_) => None,
            Source::Installed => Some(self.chosen.clone()),
            Source::Cabinet(cabinet) => {
                // The whole disc when its Setup folder was chosen.
                let folder = cabinet.parent()?;
                Some(if is_setup(folder) { folder.parent()?.to_path_buf() } else { self.chosen.clone() })
            }
        }
    }
}

/// What the player chose.
pub(crate) enum Chosen {
    /// Nothing this installer knows: the usual checks apply.
    Other,
    Unpatched(Base),
    Refused(Problem),
}

/// A patch file that checked out.
pub(crate) struct Patch {
    pub edition: &'static Edition,
    cabinet: Vec<u8>,
}

trait ReadSeek: Read + Seek {}
impl<T: Read + Seek> ReadSeek for T {}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256_of_all(mut source: impl Read) -> String {
    let mut hash = Sha256::new();
    let mut part = vec![0u8; 1 << 20];
    loop {
        match source.read(&mut part) {
            Ok(0) => break,
            Ok(count) => hash.update(&part[..count]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return format!("unreadable ({error})"),
        }
    }
    hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `path` under `root`, each part in whatever case, if it's a file or folder there.
fn find(root: &Path, path: &str) -> Option<PathBuf> {
    let mut at = root.to_path_buf();
    for part in path.split('/') {
        let exact = at.join(part);
        at = if exact.exists() {
            exact
        } else {
            std::fs::read_dir(&at).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part))?.path()
        };
    }
    Some(at)
}

fn is_setup(folder: &Path) -> bool {
    folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("setup"))
}

/// The installer's cabinet in a disc's folder, or in its Setup folder.
fn cabinet_in(folder: &Path) -> Option<PathBuf> {
    find(folder, &format!("setup/{CABINET}")).or_else(|| find(folder, CABINET)).filter(|path| path.is_file())
}

/// For a file the player picked in a disc's Setup folder, such as SETUP.EXE: the disc.
pub(crate) fn disc_of_setup_file(file: &Path) -> Option<PathBuf> {
    let setup = file.parent().filter(|folder| is_setup(folder))?;
    find(setup, CABINET)?;
    setup.parent().map(Path::to_path_buf)
}

/// A path to show and keep: Windows' long-path prefix off, which nobody types.
fn plain(path: &Path) -> String {
    let text = path.display().to_string();
    match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => text.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(text),
    }
}

/// Whether `path`, which needn't exist yet, is `folder` or inside it.
fn is_inside(path: &Path, folder: &Path) -> bool {
    let Ok(folder) = std::fs::canonicalize(folder) else { return false };
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    path.ancestors().find_map(|part| std::fs::canonicalize(part).ok()).is_some_and(|existing| existing.starts_with(&folder))
}

/// Whether the folder is an install this made, of any language.
pub(crate) fn is_install(folder: &Path) -> bool {
    folder.join(FINISHED).is_file()
}

fn holds(folder: &Path, edition: &Edition) -> bool {
    let Ok(marker) = std::fs::read_to_string(folder.join(FINISHED)) else { return false };
    let from = format!("disc={}", edition.disc);
    if !marker.lines().any(|line| line == from) {
        return false;
    }
    edition.files().iter().all(|file| match find(folder, file.path) {
        // The other files may have changed since, by the game or the player's mods.
        Some(path) if file.is_program() => std::fs::read(path).is_ok_and(|bytes| sha256(&bytes) == file.sha256),
        Some(path) => path.is_file(),
        None => false,
    })
}

/// Where installs are looked for, and the first is where a new one goes:
/// where *Files kept* has the port's files, then beside the program (where
/// builds up to 0.1-alpha of 2026-12-04 put every install) and the XDG data
/// folder, so that an install made before the choice changed stays in use,
/// with its saves.
fn install_places(kept: Option<PathBuf>, program: Option<PathBuf>, data: Option<PathBuf>) -> Vec<PathBuf> {
    let mut places: Vec<PathBuf> = Vec::new();
    for place in std::iter::once(kept.unwrap_or_default()).chain(program).chain(data) {
        let place = std::path::absolute(&place).unwrap_or(place);
        if !places.contains(&place) {
            places.push(place);
        }
    }
    places
}

pub(crate) struct Installer {
    editions: &'static [Edition],
    /// Where the log goes: where *Files kept* had the port's files when the
    /// run began, or `--install-dir`'s folder. It stays there for the run.
    log_folder: PathBuf,
    /// `install_places`, asked each time, since the launcher's *Files kept*
    /// row changes it while it runs.
    places: Box<dyn Fn() -> Vec<PathBuf>>,
    /// The first line of the log.
    heading: String,
    /// Where the log goes when it can't be in `log_folder`. It's asked for
    /// only then, since asking makes the folder.
    settings: Box<dyn Fn() -> Option<PathBuf>>,
}

/// The logs begun by this run, which the first line starts anew.
static LOGS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Where `log_line` writes: the log's folder, its first line and the game's
/// title (for the settings folder), from the last `Installer::new`.
static TARGET: Mutex<Option<(PathBuf, String, String)>> = Mutex::new(None);

/// Writes `line` to the first of `folders` that takes it and isn't in the
/// player's folder, starting the log anew on this run's first line there.
fn write_log(folders: impl Iterator<Item = Option<PathBuf>>, heading: &str, players: Option<&Path>, line: &str) {
    for folder in folders.flatten() {
        if players.is_some_and(|players| is_inside(&folder, players)) {
            continue;
        }
        let path = folder.join(log_name());
        let mut begun = LOGS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let first = !begun.contains(&path);
        let mut options = std::fs::OpenOptions::new();
        if first {
            options.write(true).create(true).truncate(true);
        } else {
            options.append(true).create(true);
        }
        let Ok(mut file) = options.open(&path) else { continue };
        if first {
            // A crash report goes to this log too: its handler can't open files.
            if let Ok(crash) = std::fs::OpenOptions::new().append(true).open(&path) {
                crate::sys::crash_log(crash);
            }
            begun.push(path);
            let _ = writeln!(file, "{heading}");
        }
        let _ = writeln!(file, "{line}");
        return;
    }
}

/// Adds a line to the log from outside the installer, such as the
/// loader's file checks. Does nothing before an `Installer::new`.
pub(crate) fn log_line(text: &str) {
    #[cfg(test)]
    LOGGED.with(|logged| logged.borrow_mut().push(text.to_string()));
    let Some((folder, heading, title)) = TARGET.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone() else { return };
    let folders = std::iter::once(Some(folder)).chain(std::iter::once_with(|| launcher::settings_folder(&title)));
    write_log(folders, &heading, None, text);
}

/// Prints a line and adds it to the log too, for what a player's log should tell, such as why
/// the game ended.
pub fn say(text: &str) {
    println!("{text}");
    log_line(text);
}

#[cfg(test)]
thread_local! {
    static LOGGED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// For tests: what this test's thread logged.
#[cfg(test)]
pub fn logged() -> Vec<String> {
    LOGGED.with(|logged| logged.borrow().clone())
}

impl Installer {
    /// The installer for this run, made once `launcher::choose_folders` has
    /// applied *Files kept*. Installs and the log go where that says (see
    /// `install_places`). `--install-dir=DIR` makes DIR the one place for
    /// them instead, as the checks' zones do.
    pub fn new(title: &str, version: &str, arguments: &[String]) -> Installer {
        let only = arguments.iter().find_map(|argument| argument.strip_prefix("--install-dir=")).map(PathBuf::from);
        let log_folder = only.clone().or_else(launcher::files_folder).unwrap_or_default();
        let log_folder = std::path::absolute(&log_folder).unwrap_or(log_folder);
        let name = title.to_string();
        let heading = format!("{title} {version}, on {} {}", std::env::consts::OS, std::env::consts::ARCH);
        *TARGET.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((log_folder.clone(), heading.clone(), name.clone()));
        let places: Box<dyn Fn() -> Vec<PathBuf>> = match only {
            Some(_) => {
                let only = log_folder.clone();
                Box::new(move || vec![only.clone()])
            }
            None => {
                let name = name.clone();
                Box::new(move || install_places(launcher::files_folder(), launcher::program_folder(), launcher::xdg_data_folder(&name)))
            }
        };
        Installer { editions: &EDITIONS, log_folder, places, heading, settings: Box::new(move || launcher::settings_folder(&name)) }
    }

    /// Adds a line to the log, in `log_folder` unless that can't be written or
    /// is in the player's folder.
    fn note(&self, players: Option<&Path>, text: &str) {
        eprintln!("patch 445: {text}");
        let folders = std::iter::once(Some(self.log_folder.clone())).chain(std::iter::once_with(|| (self.settings)()));
        write_log(folders, &self.heading, players, &format!("patch 445: {text}"));
    }

    fn refused(&self, players: Option<&Path>, short: impl Into<String>, detail: impl Into<String>) -> Problem {
        let refused = problem(short, detail);
        self.note(players, &format!("{}: {}", refused.short, refused.detail));
        refused
    }

    /// Whether a folder is a base game by itself, so that an image file lying
    /// in it, such as Setup's `layout.bin`, doesn't stand for it.
    pub fn is_base_folder(&self, folder: &Path) -> bool {
        cabinet_in(folder).is_some() || self.retail_edition(folder).is_some()
    }

    fn retail_edition(&self, folder: &Path) -> Option<&'static Edition> {
        let program = find(folder, PROGRAMS[0]).filter(|path| path.is_file())?;
        let found = sha256_of_all(std::fs::File::open(program).ok()?);
        self.editions.iter().find(|edition| edition.retail_program == found)
    }

    /// What the player chose, for a place that isn't a game with patch 445.
    pub fn examine(&self, place: &str) -> Chosen {
        if place.is_empty() {
            return Chosen::Other;
        }
        let chosen = Path::new(place);
        if disc::is_image(chosen) {
            let Ok(mut image) = disc::Disc::open(chosen) else { return Chosen::Other };
            let files = image.files();
            let at = |path: &str| files.iter().find(|entry| entry.path.eq_ignore_ascii_case(path)).cloned();
            let Some(entry) = at(&format!("setup/{CABINET}")).or_else(|| at(CABINET)) else { return Chosen::Other };
            let open = || -> std::io::Result<Box<dyn ReadSeek>> {
                let image = disc::Disc::open(chosen).map_err(std::io::Error::other)?;
                Ok(Box::new(image.open_entry(&entry)))
            };
            return self.identify(chosen, Source::Image(entry.clone()), &open);
        }
        if !chosen.is_dir() {
            return Chosen::Other;
        }
        if let Some(cabinet) = cabinet_in(chosen) {
            let open = || -> std::io::Result<Box<dyn ReadSeek>> { Ok(Box::new(std::fs::File::open(&cabinet)?)) };
            match self.identify(chosen, Source::Cabinet(cabinet.clone()), &open) {
                Chosen::Other => {}
                found => return found,
            }
        }
        if let Some(edition) = self.retail_edition(chosen) {
            return Chosen::Unpatched(Base { edition, source: Source::Installed, chosen: chosen.to_path_buf() });
        }
        // RERES.dll came with the patch, so a folder without it is a base game.
        let [program, library, resources] = PROGRAMS.map(|name| find(chosen, name));
        if let (Some(program), Some(library), None) = (program, library, resources) {
            let hash = |path: PathBuf| std::fs::File::open(path).map_or("unreadable".to_string(), sha256_of_all);
            let detail = format!(
                "{}: an unpatched version this doesn't know, Drakan.exe SHA-256 {}, Dragon.rfl SHA-256 {}. Please open an issue and attach this log: with the hash the port can learn this one.",
                chosen.display(),
                hash(program),
                hash(library)
            );
            return Chosen::Refused(self.refused(Some(chosen), FOLDER_UNKNOWN, detail));
        }
        Chosen::Other
    }

    fn identify(&self, chosen: &Path, source: Source, open: &dyn Fn() -> std::io::Result<Box<dyn ReadSeek>>) -> Chosen {
        let players = chosen.is_dir().then_some(chosen);
        let place = chosen.display();
        let file = match open() {
            Ok(file) => file,
            Err(error) => return Chosen::Refused(self.refused(players, DISC_UNREADABLE, format!("{place}: {error}"))),
        };
        let whole = || open().map_or("unreadable".to_string(), sha256_of_all);
        let cabinet = match Cabinet::open(file) {
            Ok(cabinet) => cabinet,
            Err(error) => {
                let detail = format!("{place}: {error}. data1.cab SHA-256 {}. Please open an issue and attach this log: with the hash the port can learn this one.", whole());
                return Chosen::Refused(self.refused(players, DISC_UNREADABLE, detail));
            }
        };
        let front = sha256(cabinet.identifying());
        if let Some(edition) = self.editions.iter().find(|edition| edition.disc_front == front) {
            if cabinet.length() != edition.disc_size {
                let detail = format!("{place}: the {} disc's data1.cab has {} bytes, this one {}", edition.language, edition.disc_size, cabinet.length());
                return Chosen::Refused(self.refused(players, DISC_DAMAGED, detail));
            }
            return Chosen::Unpatched(Base { edition, source, chosen: chosen.to_path_buf() });
        }
        if self.editions.iter().any(|edition| edition.patch_front == front) {
            return Chosen::Refused(self.refused(players, PATCH_AS_DISC, format!("{place} holds the patch's data1.cab")));
        }
        if cabinet.find(PROGRAMS[0]).is_none() || cabinet.find(PROGRAMS[1]).is_none() {
            return Chosen::Other; // Another program's installer.
        }
        let detail = format!(
            "{place}: a Drakan disc this doesn't know, or a damaged one. data1.cab has {} bytes, SHA-256 {}. Please open an issue and attach this log: with the hash the port can learn this one.",
            cabinet.length(),
            whole()
        );
        Chosen::Refused(self.refused(players, DISC_UNKNOWN, detail))
    }

    /// Whether a picked or dropped file is meant as the patch. With the patch
    /// asked for, any zip is, so that a wrong one says so.
    pub fn looks_like_patch(&self, file: &Path, asked_for: bool) -> bool {
        let extension = file.extension().map(|extension| extension.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !matches!(extension.as_str(), "zip" | "cab") || !std::fs::metadata(file).is_ok_and(|data| data.is_file() && data.len() <= BIGGEST_PATCH) {
            return false;
        }
        if asked_for && extension == "zip" {
            return true;
        }
        let Ok(bytes) = std::fs::read(file) else { return false };
        if extension == "zip" {
            return names_cabinet(&bytes);
        }
        let front = sha256(&bytes[..bytes.len().min(0x1_0000)]);
        // A disc's own cabinet is a way to choose that disc.
        self.editions.iter().any(|edition| edition.patch_front == front) || (asked_for && disc_of_setup_file(file).is_none())
    }

    /// Checks the player's patch file: the zip or its `data1.cab`.
    pub fn read_patch(&self, file: &Path, wanted: &Edition) -> Result<Patch, Problem> {
        self.check_patch(file, wanted).map_err(|found| {
            self.note(None, &format!("{}: {}", found.short, found.detail));
            found
        })
    }

    fn check_patch(&self, file: &Path, wanted: &Edition) -> Result<Patch, Problem> {
        let place = file.display();
        let data = std::fs::metadata(file).map_err(|error| problem(NOT_THE_PATCH, format!("{place}: {error}")))?;
        if !data.is_file() || data.len() > BIGGEST_PATCH {
            return Err(problem(NOT_THE_PATCH, format!("{place} isn't a file of the patch's size")));
        }
        let bytes = std::fs::read(file).map_err(|error| problem(NOT_THE_PATCH, format!("{place}: {error}")))?;
        let cabinet = if unzip::is_zip(&bytes) {
            match unzip::member(&bytes, CABINET, BIGGEST_PATCH as usize) {
                Ok(Some(cabinet)) => cabinet,
                Ok(None) => return Err(problem(NOT_THE_PATCH, format!("{place} has no data1.cab"))),
                Err(error) => {
                    let short = if names_cabinet(&bytes) { PATCH_DAMAGED } else { NOT_THE_PATCH };
                    return Err(problem(short, format!("{place}: {error}")));
                }
            }
        } else {
            bytes
        };
        let hash = sha256(&cabinet);
        if let Some(edition) = self.editions.iter().find(|edition| edition.patch == hash) {
            if !std::ptr::eq(edition, wanted) {
                let short = format!("Needs the {} patch, not {}", wanted.language, edition.language);
                return Err(problem(short, format!("{place} is the {} patch. This game needs {}.", edition.language, wanted.zip)));
            }
            return Ok(Patch { edition, cabinet });
        }
        let front = sha256(&cabinet[..cabinet.len().min(0x1_0000)]);
        let detail = format!("{place}: data1.cab has {} bytes, SHA-256 {hash}", cabinet.len());
        let short = if self.editions.iter().any(|edition| edition.patch_front == front) {
            PATCH_DAMAGED
        } else if self.editions.iter().any(|edition| edition.disc_front == front) {
            DISC_AS_PATCH
        } else {
            match Cabinet::open(Cursor::new(&cabinet[..])) {
                Ok(other) if other.find(PROGRAMS[0]).is_some() => PATCH_UNKNOWN,
                Err(_) if cabinet.starts_with(b"ISc(") => PATCH_DAMAGED,
                _ => NOT_THE_PATCH,
            }
        };
        let detail = if short == PATCH_UNKNOWN {
            format!("{detail}. Please open an issue and attach this log: with the hash the port can learn this one.")
        } else {
            detail
        };
        Err(problem(short, detail))
    }

    /// `<program>-game` in `place`, or named for the language too when that's
    /// taken.
    fn targets(place: &Path, edition: &Edition) -> [PathBuf; 2] {
        let own = crate::loader::own_folder_name();
        [place.join(&own), place.join(format!("{own}-{}", edition.key))]
    }

    /// The install already made for this disc, if there's a whole one in any
    /// of the `places`, also one an earlier build made in `game` or
    /// `game-<language>`.
    pub fn installed(&self, edition: &Edition) -> Option<PathBuf> {
        (self.places)().iter().find_map(|place| {
            let earlier = [place.join("game"), place.join(format!("game-{}", edition.key))];
            Installer::targets(place, edition).into_iter().chain(earlier).find(|folder| holds(folder, edition))
        })
    }

    /// Keeps the link to the image's CD music in the install that starts for it.
    pub fn link_music(&self, base: &Base, install: &Path) {
        if matches!(base.source, Source::Image(_)) {
            keep_sheet(&base.chosen, install);
        }
    }

    /// Makes the install, or gives the one already made. `progress` gets the
    /// bytes done and the total, and returns false to stop.
    pub fn install(&self, base: &Base, patch: &Patch, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<PathBuf, Problem> {
        let players = base.players_folder();
        let failed = |found: Problem| {
            self.note(players.as_deref(), &format!("{}: {}", found.short, found.detail));
            found
        };
        if !std::ptr::eq(base.edition, patch.edition) {
            let short = format!("Needs the {} patch, not {}", base.edition.language, patch.edition.language);
            return Err(failed(problem(short, "the patch and the game are of different languages")));
        }
        if let Some(done) = self.installed(base.edition) {
            return Ok(done);
        }
        let place = (self.places)().into_iter().next().unwrap_or_default();
        if let Some(players) = &players {
            if is_inside(&place, players) {
                let detail = format!("the install would go into {}, the player's own folder, which is never changed", place.display());
                return Err(failed(problem(INSIDE_THE_GAME, detail)));
            }
        }
        let targets = Installer::targets(&place, base.edition);
        let Some(target) = targets.iter().find(|folder| std::fs::symlink_metadata(folder).is_err()) else {
            let detail = format!("{} and {} hold other files: move or delete one", targets[0].display(), targets[1].display());
            return Err(failed(problem(TARGETS_TAKEN, detail)));
        };
        self.note(players.as_deref(), &format!("installing {} from {} into {}", base.edition.language, base.chosen.display(), target.display()));
        make_install(base, patch, target, &crate::sys::free_space, progress).map_err(failed)?;
        self.note(players.as_deref(), &format!("installed, each file equal to the {} manifest: {}", base.edition.language, target.display()));
        Ok(target.clone())
    }
}

fn names_cabinet(zip: &[u8]) -> bool {
    zip.windows(CABINET.len()).any(|part| part.eq_ignore_ascii_case(CABINET.as_bytes()))
}

fn cant_write(place: &Path, error: std::io::Error) -> Problem {
    let short = if error.kind() == std::io::ErrorKind::StorageFull { "The disk is full" } else { CANT_WRITE };
    problem(short, format!("{}: {error}", place.display()))
}

/// The folder an install is made in. It's removed unless the install finished.
struct Staging {
    folder: PathBuf,
    finished: bool,
}

impl Drop for Staging {
    fn drop(&mut self) {
        if !self.finished {
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }
}

/// Clears what an interrupted install left, and nothing that's the player's.
fn clear_leftover(folder: &Path) -> Result<(), Problem> {
    let Ok(data) = std::fs::symlink_metadata(folder) else { return Ok(()) };
    let ours = data.is_dir()
        && ([UNFINISHED, FINISHED].iter().any(|name| folder.join(name).is_file())
            || std::fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_none()));
    if !ours {
        return Err(problem(STAGING_IN_THE_WAY, format!("{} holds other files: move or delete it", folder.display())));
    }
    std::fs::remove_dir_all(folder).map_err(|error| cant_write(folder, error))
}

/// Writes a file and has it on the disk before the install can take its name.
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn make_install(
    base: &Base,
    patch: &Patch,
    target: &Path,
    free: &dyn Fn(&Path) -> Option<u64>,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), Problem> {
    let damaged = |error: String| problem(DISC_DAMAGED, format!("{}: {error}", base.chosen.display()));
    let patch_damaged = |error: String| problem(PATCH_DAMAGED, error);
    let mut patch_cabinet = Cabinet::open(Cursor::new(&patch.cabinet[..])).map_err(patch_damaged)?;
    let mut disc_cabinet: Option<Cabinet<Box<dyn ReadSeek>>> = match &base.source {
        Source::Installed => None,
        Source::Cabinet(path) => {
            let file = std::fs::File::open(path).map_err(|error| damaged(error.to_string()))?;
            Some(Cabinet::open(Box::new(file) as Box<dyn ReadSeek>).map_err(damaged)?)
        }
        Source::Image(entry) => {
            let image = disc::Disc::open(&base.chosen).map_err(damaged)?;
            Some(Cabinet::open(Box::new(image.open_entry(entry)) as Box<dyn ReadSeek>).map_err(damaged)?)
        }
    };

    // Everything is found before anything is written.
    let mut files = base.edition.files();
    let total: u64 = files.iter().map(|file| file.size).sum();
    for file in &files {
        if safe_path("", file.path).is_none() {
            return Err(problem(CANT_WRITE, format!("the manifest's {} isn't a safe path", file.path)));
        }
        let wrong = |whose: &str| format!("{whose} {} is missing or has another size", file.path);
        if file.from_patch {
            if patch_cabinet.find(file.path).map(|member| member.size) != Some(file.size) {
                return Err(patch_damaged(wrong("the patch's")));
            }
        } else if let Some(cabinet) = &disc_cabinet {
            if cabinet.find(file.path).map(|member| member.size) != Some(file.size) {
                return Err(damaged(wrong("the disc's")));
            }
        } else {
            let size = find(&base.chosen, file.path).and_then(|path| std::fs::metadata(path).ok()).filter(|data| data.is_file()).map(|data| data.len());
            if size != Some(file.size) {
                return Err(problem(FOLDER_DIFFERS, format!("{}: {}", base.chosen.display(), wrong("the game's"))));
            }
        }
    }
    // In the disc's own order, for a CD drive, and the programs last of all.
    files.sort_by_key(|file| {
        let place = match &disc_cabinet {
            Some(cabinet) if !file.from_patch => cabinet.find(file.path).map_or(0, |member| member.at),
            _ => 0,
        };
        (file.is_program(), file.from_patch, place)
    });

    let parent = target.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent).map_err(|error| cant_write(parent, error))?;
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".installing");
    let folder = target.with_file_name(name);
    clear_leftover(&folder)?;
    let needed = total + SPARE_SPACE;
    if let Some(left) = free(parent).filter(|left| *left < needed) {
        let short = format!("Not enough space: {} MB needed", needed.div_ceil(1 << 20));
        return Err(problem(short, format!("{}: {left} bytes free, {needed} needed", parent.display())));
    }
    std::fs::create_dir(&folder).map_err(|error| cant_write(&folder, error))?;
    let mut staging = Staging { folder, finished: false };
    let folder = staging.folder.clone();
    let unfinished = folder.join(UNFINISHED);
    write_new(&unfinished, b"Patch 445 is being installed here. This folder isn't a game yet.\n").map_err(|error| cant_write(&unfinished, error))?;

    let stopped = || problem(STOPPED, "the player stopped it");
    let mut done = 0;
    for file in &files {
        let mut going = true;
        let mut step = |part: u64| {
            going = progress(done + part.min(file.size), total);
            going
        };
        let read: Result<Vec<u8>, Problem> = if file.from_patch {
            match patch_cabinet.find(file.path).cloned() {
                Some(member) => patch_cabinet.read(&member, &mut step).map_err(patch_damaged),
                None => Err(patch_damaged(format!("no {}", file.path))),
            }
        } else if let Some(cabinet) = disc_cabinet.as_mut() {
            match cabinet.find(file.path).cloned() {
                Some(member) => cabinet.read(&member, &mut step).map_err(damaged),
                None => Err(damaged(format!("no {}", file.path))),
            }
        } else {
            read_installed(&base.chosen, file, &mut step)
        };
        if !going {
            return Err(stopped());
        }
        let bytes = read?;
        let found = sha256(&bytes);
        if found != file.sha256 {
            let detail = format!("{} has SHA-256 {found}, not {}", file.path, file.sha256);
            return Err(match &base.source {
                _ if file.from_patch => patch_damaged(detail),
                Source::Installed => problem(FOLDER_DIFFERS, detail),
                _ => damaged(detail),
            });
        }
        // The manifest's path, never one from a cabinet.
        let path = folder.join(file.path);
        if let Some(above) = path.parent() {
            std::fs::create_dir_all(above).map_err(|error| cant_write(above, error))?;
        }
        write_new(&path, &bytes).map_err(|error| cant_write(&path, error))?;
        done += file.size;
        if !progress(done, total) {
            return Err(stopped());
        }
    }

    if let Source::Installed = base.source {
        // Their options and keys. Saves from before 445 don't load in it.
        if let Some(options) = find(&base.chosen, PLAYERS_OPTIONS).filter(|path| std::fs::metadata(path).is_ok_and(|data| data.is_file() && data.len() < 1 << 20)) {
            let copy = folder.join(PLAYERS_OPTIONS);
            std::fs::read(&options).and_then(|bytes| write_new(&copy, &bytes)).map_err(|error| cant_write(&copy, error))?;
        }
    }
    if let Source::Image(_) = base.source {
        keep_sheet(&base.chosen, &folder);
    }
    for file in &files {
        let path = folder.join(file.path);
        if !std::fs::metadata(&path).is_ok_and(|data| data.len() == file.size) {
            return Err(problem(CANT_WRITE, format!("{} went missing while installing", path.display())));
        }
    }
    let marker = folder.join(FINISHED);
    let text = format!("Drakan with patch 445, installed by the port.\nlanguage={}\ndisc={}\n", base.edition.key, base.edition.disc);
    write_new(&marker, text.as_bytes()).map_err(|error| cant_write(&marker, error))?;
    std::fs::remove_file(&unfinished).map_err(|error| cant_write(&unfinished, error))?;
    take_name(&folder, target).map_err(|error| cant_write(target, error))?;
    staging.finished = true;
    #[cfg(unix)]
    if let Ok(parent) = std::fs::File::open(parent) {
        let _ = parent.sync_all();
    }
    Ok(())
}

/// Renames the finished folder. On Windows a virus scanner can hold new files
/// for a moment, so a refusal is tried again.
fn take_name(folder: &Path, target: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        if std::fs::symlink_metadata(target).is_ok() {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        match std::fs::rename(folder, target) {
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied && tries < 30 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            result => return result,
        }
    }
}

fn read_installed(root: &Path, file: &Wanted, step: &mut dyn FnMut(u64) -> bool) -> Result<Vec<u8>, Problem> {
    let failed = |error: String| problem(FOLDER_DIFFERS, format!("{}: {}: {error}", root.display(), file.path));
    let path = find(root, file.path).ok_or_else(|| failed("missing".to_string()))?;
    let mut input = std::fs::File::open(path).map_err(|error| failed(error.to_string()))?;
    let mut bytes = vec![0u8; file.size as usize];
    let mut done = 0;
    for part in bytes.chunks_mut(1 << 20) {
        input.read_exact(part).map_err(|error| failed(error.to_string()))?;
        done += part.len() as u64;
        if !step(done) {
            break;
        }
    }
    Ok(bytes)
}

/// The image's sheet, with each file by its full path, when it has audio tracks.
fn sheet_with_full_paths(image: &Path) -> Option<String> {
    let sheet = if image.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("cue")) {
        image.to_path_buf()
    } else {
        ["cue", "CUE"].map(|extension| image.with_extension(extension)).into_iter().find(|path| path.is_file())?
    };
    if std::fs::metadata(&sheet).ok()?.len() > 1 << 16 {
        return None;
    }
    let text = String::from_utf8_lossy(&std::fs::read(&sheet).ok()?).into_owned();
    let is_audio = |line: &str| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.len() == 3 && words[0].eq_ignore_ascii_case("TRACK") && words[2].eq_ignore_ascii_case("AUDIO")
    };
    if !text.lines().any(is_audio) {
        return None;
    }
    let folder = std::fs::canonicalize(&sheet).ok()?.parent()?.to_path_buf();
    let mut kept = String::new();
    for line in text.lines() {
        let names_file = line.trim_start().get(..4).is_some_and(|word| word.eq_ignore_ascii_case("FILE"));
        match line.split('"').nth(1).filter(|_| names_file) {
            Some(name) => kept.push_str(&format!("FILE \"{}\"{}\n", plain(&folder.join(name)), line.rsplit('"').next().unwrap_or_default())),
            None => kept.push_str(&format!("{line}\n")),
        }
    }
    Some(kept)
}

fn keep_sheet(image: &Path, install: &Path) {
    let Some(sheet) = sheet_with_full_paths(image) else { return };
    let path = install.join(KEPT_SHEET);
    if !std::fs::read_to_string(&path).is_ok_and(|old| old == sheet) {
        let _ = std::fs::write(&path, sheet);
    }
}

#[cfg(test)]
pub(crate) mod tests;
