//! Sets up guest memory and starts the game.
//!
//! The game's data sections are read from the player's own files at run time,
//! at the same addresses the recompiler used.

use crate::cpu::{Cpu, GuestFn, Host, IMPORT_BASE};
use crate::{host, pe};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

const STACK_TOP: u32 = 0x7000_0000;
const STACK_SIZE: u32 = 0x0040_0000;
const THREAD_BLOCK: u32 = 0x7ffd_0000;
/// Rust frames stand in for the guest's calls, so the host stack has to be deep.
const HOST_STACK: usize = 512 * 1024 * 1024;

/// DLLs Windows would start before the program, dependencies first. The others
/// wait for LoadLibrary.
const STARTED_FIRST: &[&str] = &["msvcrt.dll", "msvcirt.dll", "newtoolsr.dll"];

pub struct Module {
    pub file: &'static str,
    pub base: u32,
    pub sha256: &'static str,
    /// `pe::Image::fingerprint` of that file: its code, and the places in its
    /// data that name places in the code.
    pub code: &'static str,
    pub pointers: &'static str,
    /// The version players know the game by, from `recompVersionNames`, such
    /// as `GOG release 1.52e`, on the program's module. The launcher shows it.
    pub name: &'static str,
}

impl Module {
    /// `sha256` holds one hash per accepted version, separated by spaces: versions
    /// whose code is the same and only their data differs, such as a DLL's
    /// translated resources.
    pub fn accepts(&self, found: &str) -> bool {
        self.sha256.split(' ').any(|hash| hash == found)
    }
}

mod patched;

/// What a folder or disc image that passed its check holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    /// Whether any file is of a release nobody tried.
    pub untested: bool,
    /// The community patch its program comes from, if it's one.
    pub patch: Option<&'static str>,
}

impl Found {
    /// Takes note of one module's file. The program is the first module.
    fn add(&mut self, index: usize, fit: Fit) {
        match fit {
            Fit::Untested => self.untested = true,
            Fit::Patched(name) if index == 0 => self.patch = Some(name),
            _ => {}
        }
    }
}

/// The name of the version in a folder or disc image that passed `check_files` or `check_image`:
/// a community patch's, or the one the program's module names.
pub(crate) fn version_in(game: &Game, place: &str) -> Option<&'static str> {
    let patch = found_in(game, place).and_then(|found| found.patch);
    patch.or(Some(game.modules.first()?.name)).filter(|name| !name.is_empty())
}

/// Larger than any program of the game: nothing bigger is read as one.
const LARGEST_PROGRAM: usize = 16 << 20;

/// How a file stands to a module's translated code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// A release the module accepts by its hash.
    Supported,
    /// A program changed by the community patch of this name (`patched.rs`).
    Patched(&'static str),
    /// Another release, such as a translation, whose code and every address of
    /// it in its data are the translated one's: the code fits it, and its data
    /// comes from the player's file. Nobody tried it.
    Untested,
    /// Not a file the code fits, and why, for the log.
    Different(&'static str),
}

/// How the file with these contents and this SHA-256 stands to the module.
fn fit(module: &Module, data: &[u8], found: &str) -> Fit {
    if module.accepts(found) {
        return Fit::Supported;
    }
    if let Some(patched) = patched::find(module.file, found) {
        return Fit::Patched(patched.name);
    }
    let image = (data.len() <= LARGEST_PROGRAM).then(|| pe::Image::parse(data)).flatten();
    let Some(mut image) = image else { return Fit::Different("not a program this can read") };
    image.rebase(module.base);
    let (code, pointers) = image.fingerprint();
    if code != module.code {
        Fit::Different("its code differs")
    } else if pointers != module.pointers {
        Fit::Different("its data names other places in the code")
    } else {
        Fit::Untested
    }
}

fn sha256(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Checks a file against a module, and writes its hash and the verdict to
/// `recomp.log`, so a player's log says which version they have even when it
/// isn't a supported one. Once per file and contents, since the launcher
/// checks again whenever the folder changes.
fn checked_file(module: &Module, place: &str, data: &[u8]) -> Fit {
    static LOGGED: std::sync::Mutex<Vec<(String, Fit)>> = std::sync::Mutex::new(Vec::new());
    let found = sha256(data);
    let key = format!("{} {} {place} {found}", module.file, module.sha256);
    let mut logged = LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&(_, verdict)) = logged.iter().find(|(known, _)| *known == key) {
        return verdict;
    }
    let verdict = fit(module, data, &found);
    let words = match verdict {
        Fit::Supported => "supported".to_string(),
        Fit::Patched(name) => format!("supported ({name})"),
        Fit::Untested => "an untested release with the supported one's code".to_string(),
        Fit::Different(why) => format!("different version: {why}"),
    };
    host::patch445::log_line(&format!("checked {} ({place}): {} bytes, sha256 {found}, {words}", module.file, data.len()));
    logged.push((key, verdict));
    verdict
}

/// Where the game's files sit on a disc: the folder holding the program, with
/// the program's own folders in its name taken off, such as `GAME/` for a disc
/// with `GAME/PROGRAM.EXE`, or "" for the disc's top.
fn image_root(game: &Game, files: &[host::disc::Entry]) -> Option<String> {
    let program = game.modules.first()?.file.to_lowercase();
    let suffix = format!("/{program}");
    let mut roots: Vec<String> = files
        .iter()
        .map(|entry| entry.path.to_lowercase())
        .filter_map(|path| if path == program { Some(String::new()) } else { path.strip_suffix(&suffix).map(|root| format!("{root}/")) })
        .collect();
    // The shallowest copy, since a disc can carry a second one deeper down.
    roots.sort_by_key(|root| root.matches('/').count());
    let root = roots.into_iter().next()?;
    // Back to the disc's spelling, for the unpacked folder's name.
    let spelled = files.iter().find(|entry| entry.path.to_lowercase().starts_with(&root)).map(|entry| entry.path[..root.len()].to_string());
    Some(spelled.unwrap_or(root))
}

/// Checks a disc image as `check_files` checks a folder, with a reason short
/// enough for the launcher. Gives where on the disc the game is.
pub(crate) fn check_image(game: &Game, image: &std::path::Path) -> Result<String, String> {
    image_fit(game, image).map(|(root, _)| root)
}

/// `check_image`, also telling what the disc holds.
fn image_fit(game: &Game, image: &std::path::Path) -> Result<(String, Found), String> {
    let mut disc = host::disc::Disc::open(image).map_err(|_| "Not a disc image this can read".to_string())?;
    let files = disc.files();
    // The count tells a disc of something else from an image that couldn't be
    // read: that one has no files at all.
    let root = image_root(game, &files).ok_or_else(|| format!("Not this game's disc ({} files)", files.len()))?;
    let mut found = Found::default();
    for (index, module) in game.modules.iter().enumerate() {
        let place = format!("{root}{}", module.file);
        let entry = files.iter().find(|entry| entry.path.eq_ignore_ascii_case(&place)).ok_or_else(|| format!("Not on the disc: {}", module.file))?;
        let data = disc.read(entry).map_err(|_| "The disc image is damaged".to_string())?;
        match checked_file(module, &format!("{} : {place}", image.display()), &data) {
            Fit::Different(_) => return Err("This disc is a different version".to_string()),
            fit => found.add(index, fit),
        }
    }
    Ok((root, found))
}

/// What a folder or disc image holds, if it passes its check.
fn found_in(game: &Game, place: &str) -> Option<Found> {
    let path = std::path::Path::new(place);
    match host::disc::is_image(path) {
        true => image_fit(game, path).ok().map(|(_, found)| found),
        false => folder_fit(game, place).ok(),
    }
}

/// Whether a folder or disc image passes its check with a release nobody tried.
pub(crate) fn untested_in(game: &Game, place: &str) -> bool {
    found_in(game, place).is_some_and(|found| found.untested)
}

/// The game folder's name that every port knows: where earlier builds unpacked and
/// installed, and where a player may put the game's files by hand.
const PLAIN_FOLDER: &str = "game";

/// The folder a port unpacks, copies or installs a disc into, `<program>-game`, so that
/// ports whose programs are in one folder each keep their own.
pub(crate) fn own_folder_name() -> String {
    format!("{}-game", host::launcher::program_name())
}

/// Where a disc's files go under `base`, and whether they're there already: the port's own
/// folder, or a `game` that `holds` them, which stays in use, with its saves.
fn game_copy(base: &std::path::Path, holds: impl Fn(&std::path::Path) -> bool) -> (std::path::PathBuf, bool) {
    let own = base.join(own_folder_name());
    match [own.clone(), base.join(PLAIN_FOLDER)].into_iter().find(|folder| holds(folder)) {
        Some(copy) => (copy, true),
        None => (own, false),
    }
}

/// Unpacks a disc image that `check_image` passed into `<program>-game` beside the program
/// (or in the XDG data folder, when the player chose it), unless that's done, and gives the
/// game's folder in it. `progress` gets the bytes written so far and the total.
pub(crate) fn unpack_image(game: &Game, image: &std::path::Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let root = check_image(game, image)?;
    let inside = |target: &std::path::Path| target.join(root.trim_end_matches('/')).display().to_string();
    let base = host::launcher::files_folder().unwrap_or_default();
    // An install of patch 445 is another disc's, maybe in the other language.
    let (target, done) = game_copy(&base, |folder| !host::patch445::is_install(folder) && check_files(game, &inside(folder)).is_ok());
    if !done {
        if target.exists() {
            return Err(format!("{} is in the way: it holds other files. Move or delete it.", target.display()));
        }
        host::disc::unpack(image, &target, progress)?;
    }
    Ok(inside(&target))
}

/// A game folder that can't be written to, such as a disc with the whole game on it, is
/// copied into `<program>-game` beside the program, since the game writes its saves and
/// settings beside its files. Gives the folder to use: the copy, or `folder` itself when
/// it's writable or doesn't hold the game. (A retail disc without patch 445 goes through
/// `patch445` instead, which installs from it.)
pub(crate) fn copy_read_only(game: &Game, folder: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let path = std::path::Path::new(folder);
    if !path.is_dir() || check_files(game, folder).is_err() || host::disc::is_writable(path) {
        return Ok(folder.to_string());
    }
    let base = host::launcher::files_folder().unwrap_or_default();
    let (target, done) = game_copy(&base, |copy| !host::patch445::is_install(copy) && check_files(game, &copy.display().to_string()).is_ok());
    let copy = target.display().to_string();
    if done {
        return Ok(copy);
    }
    if target.exists() {
        return Err(format!("{folder} can't be written to, and {copy} is in the way of a copy: it holds other files. Move or delete it."));
    }
    host::disc::copy_folder(path, &target, progress)?;
    Ok(copy)
}

pub struct Game {
    pub title: &'static str,
    /// The release, from the generated repo's `VERSION` file, such as `0.5-beta`.
    pub version: &'static str,
    pub needs: &'static str,
    pub command: &'static str,
    /// Command-line switches, the guest address each sets to 1, and its label.
    pub switches: &'static [(&'static str, u32, &'static str)],
    /// The renderers the launcher offers, from `recompRenderers`: the game's own switch that
    /// picks each, and its label. The first is the default.
    pub renderers: &'static [(&'static str, &'static str)],
    /// The languages the launcher offers, from `recompLanguages`, the same way.
    pub languages: &'static [(&'static str, &'static str)],
    /// Mods with a row in the launcher. Mods not listed are always on.
    pub mods: &'static [ModRow],
    /// Mods' checks of the chosen folder and settings (`//! launcher-check:`),
    /// whose warnings the launcher shows.
    pub checks: &'static [LauncherCheck],
    pub modules: &'static [Module],
    pub table: &'static [(u32, GuestFn)],
    pub icon: &'static [u8],
    /// CD music files, from `recompMusic`: see `host::State::music`.
    pub music: &'static [(&'static str, u32, u32)],
    /// Registry strings the game expects from its installer, from
    /// `recompRegistry`: the key and name, and the text.
    pub registry: &'static [(&'static str, &'static str)],
    /// The volume label of the game's CD, from `recompCd`. With one, the game
    /// finds a CD drive D: with that label, which is the game folder.
    pub cd: &'static str,
    /// The launcher's look, from `launcherTheme` in port.json, as
    /// `name=value` pairs split by `;`: see `host::launcher::Theme`. Empty is
    /// the plain look.
    pub theme: &'static str,
}

/// A program with no console would otherwise end without a word, so a crash
/// goes into `<program>.log` (once `patch445::Installer::new` has named it) and
/// tells the player.
fn report_crashes(title: &'static str) {
    std::panic::set_hook(Box::new(move |information| {
        let text = format!("{title} stopped with an error:\n\n{information}");
        host::patch445::log_line(&text);
        host::video::show_error(title, &text);
    }));
}

#[cfg(test)]
mod fit_tests;
#[cfg(test)]
mod folder_tests;

/// Without a path, the game folder is `<program>-game` or `game` here or beside the
/// program, or else this folder or the program's own, for a build copied in with the game's
/// files.
pub(crate) fn default_folder(game: &Game) -> String {
    let program = std::env::current_exe().ok().and_then(|path| Some(path.parent()?.to_path_buf()));
    // With the XDG folders chosen, an unpacked disc is in the data folder.
    let bases = [Some(std::path::PathBuf::new()), program.clone(), host::launcher::files_folder()];
    let own = own_folder_name();
    let mut places: Vec<std::path::PathBuf> = bases.into_iter().flatten().flat_map(|base| [base.join(&own), base.join(PLAIN_FOLDER)]).collect();
    places.push(std::path::PathBuf::from("."));
    places.extend(program);
    let first_file = game.modules[0].file;
    let found = places.iter().map(|place| place.to_string_lossy().to_string()).find(|place| find_file(place, first_file).is_some());
    found.unwrap_or(own)
}

/// Checks the files the code was recompiled from, before anything starts.
pub(crate) fn check_files(game: &Game, folder: &str) -> Result<(), String> {
    folder_fit(game, folder).map(|_| ())
}

/// `check_files`, telling what the folder holds.
fn folder_fit(game: &Game, folder: &str) -> Result<Found, String> {
    let mut missing = Vec::new();
    let mut different = Vec::new();
    let mut found = Found::default();
    for (index, module) in game.modules.iter().enumerate() {
        match find_file(folder, module.file) {
            None => missing.push(module.file),
            Some(path) => {
                let file = std::fs::read(&path).unwrap_or_default();
                match checked_file(module, &path.display().to_string(), &file) {
                    Fit::Different(_) => different.push(module.file),
                    fit => found.add(index, fit),
                }
            }
        }
    }
    if missing.is_empty() && different.is_empty() {
        return Ok(found);
    }
    let absolute = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    let mut text = format!("{} can't start, because of the files in this folder:\n{absolute}\n", game.title);
    if !missing.is_empty() {
        text.push_str(&format!("\nMissing: {}\n", missing.join(", ")));
    }
    if !different.is_empty() {
        text.push_str(&format!("\nFrom a different version: {}\n", different.join(", ")));
    }
    text.push_str(&format!(
        "\n{} needs {}.\n\nPut this program in the game's folder, or put the game's files in a folder named {} beside it, or start it with the folder as its argument.",
        game.title,
        game.needs,
        own_folder_name()
    ));
    Err(text)
}

/// The folder the game runs in for what was chosen: that folder, a disc
/// image's unpacked copy, or a base game's install with patch 445, which
/// `patch` (`--add-patch=FILE`) makes.
pub(crate) fn game_folder(game: &Game, installer: &host::patch445::Installer, chosen: &str, patch: Option<&str>) -> Result<String, String> {
    use host::patch445::Chosen;
    let wrong_files = match check_files(game, chosen) {
        // A game on a disc, or anywhere else read-only, is copied first.
        Ok(()) => return copy_read_only(game, chosen, &mut |_, _| {}),
        Err(text) => text,
    };
    let mut place = std::path::PathBuf::from(chosen);
    // A folder that holds only a disc image stands for that image.
    if place.is_dir() && !installer.is_base_folder(&place) {
        place = host::disc::image_in(&place).unwrap_or(place);
    }
    let is_image = host::disc::is_image(&place);
    let shown = place.display().to_string();
    if is_image && check_image(game, &place).is_ok() {
        return unpack_image(game, &place, &mut |_, _| {})
            .map_err(|problem| format!("{} can't use this disc image:\n{shown}\n\n{problem}.\n\n{} needs {}.", game.title, game.title, game.needs));
    }
    let failed = |problem: &dyn std::fmt::Display| format!("{} can't install patch 445 for:\n{shown}\n\n{problem}", game.title);
    match installer.examine(&shown) {
        Chosen::Refused(problem) => Err(failed(&problem)),
        Chosen::Other if is_image => {
            let problem = check_image(game, &place).err().unwrap_or_default();
            Err(format!("{} can't use this disc image:\n{shown}\n\n{problem}.\n\n{} needs {}.", game.title, game.title, game.needs))
        }
        Chosen::Other => Err(wrong_files),
        Chosen::Unpatched(base) => {
            let install = match (installer.installed(base.edition), patch) {
                (Some(install), _) => {
                    println!("patch 445: using the install in {}", install.display());
                    install
                }
                (None, None) => {
                    return Err(format!(
                        "{} needs patch 445 for this {} {}:\n{shown}\n\nDownload {} from https://www.{} and add it in the launcher, or start with --add-patch=FILE.",
                        game.title,
                        base.edition.language,
                        base.kind(),
                        base.edition.zip,
                        host::patch445::DOWNLOAD
                    ));
                }
                (None, Some(file)) => {
                    let patch = installer.read_patch(&patch_file(chosen, file), base.edition).map_err(|problem| failed(&problem))?;
                    let install = installer.install(&base, &patch, &mut |_, _| true).map_err(|problem| failed(&problem))?;
                    println!("patch 445: installed in {}", install.display());
                    install
                }
            };
            installer.link_music(&base, &install);
            Ok(install.display().to_string())
        }
    }
}

/// The patch file `--add-patch=FILE` names: a name by itself may also be in
/// the chosen folder, as in tests.
pub(crate) fn patch_file(chosen: &str, file: &str) -> std::path::PathBuf {
    let path = std::path::PathBuf::from(file);
    if !path.exists() && std::path::Path::new(chosen).is_dir() {
        return std::path::Path::new(chosen).join(file);
    }
    path
}

fn find_file(folder: &str, name: &str) -> Option<std::path::PathBuf> {
    // A name may hold folders, such as `Z/WINZ.EXE` on a copy of a disc. Each
    // part is matched without regard to case.
    let mut path = std::path::PathBuf::from(folder);
    for part in name.split('/') {
        path = std::fs::read_dir(&path).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part)).map(|entry| entry.path())?;
    }
    Some(path)
}

fn load_images(modules: &[Module], folder: &str) -> Vec<(String, pe::Image)> {
    modules
        .iter()
        .map(|module| {
            let path = find_file(folder, module.file).unwrap_or_else(|| panic!("{} is missing from {folder}", module.file));
            let file = std::fs::read(path).expect("a game file can't be read");
            let mut image = pe::Image::parse(&file).expect("a game file isn't a 32-bit Windows program");
            image.rebase(module.base);
            if let Some(patched) = patched::find(module.file, &sha256(&file)) {
                patched.restore(&mut image);
            }
            // Other modules import it by its name alone, whatever folder it's in.
            (module.file.rsplit('/').next().unwrap_or(module.file).to_lowercase(), image)
        })
        .collect()
}

fn resolve(image: &pe::Image, others: &[(String, pe::Image)], cpu: &mut Cpu, known: &mut HashMap<String, u32>) {
    for import in &image.imports {
        let label = match &import.name {
            Some(name) => format!("{}!{name}", import.dll),
            None => format!("{}!#{}", import.dll, import.ordinal),
        };
        let export = others.iter().find(|(file, _)| *file == import.dll).and_then(|(_, other)| {
            other.exports.iter().find(|e| match &import.name {
                Some(name) => e.name.as_deref() == Some(name),
                None => e.ordinal == import.ordinal,
            })
        });
        let address = match export {
            Some(export) => export.address,
            None => *known.entry(label.clone()).or_insert_with(|| {
                let key = import.name.clone().unwrap_or_else(|| format!("#{}", import.ordinal));
                let function = host::find(&import.dll, &key);
                cpu.imports.push(Host { name: label.clone(), function });
                IMPORT_BASE + cpu.imports.len() as u32 - 1
            }),
        };
        cpu.w32(import.slot, address);
    }
}

fn start(game: &'static Game, folder: String, switches: Vec<bool>, mods: Vec<usize>, command: &'static str) {
    let table = game.table;
    let images = load_images(game.modules, &folder);
    let mut cpu = Cpu {
        eax: 0, ecx: 0, edx: 0, ebx: 0, esp: STACK_TOP - 0x100, ebp: 0, esi: 0, edi: 0,
        cf: false, zf: false, sf: false, of: false, df: false, parity: 1,
        fs_base: THREAD_BLOCK,
        st: [0.0; 8], top: 0, c0: false, c1: false, c2: false, c3: false, fpu_control: 0x27f,
        memory: crate::sys::reserve_memory(),
        functions: table.iter().copied().collect(),
        imports: Vec::new(),
        host: Box::new(host::State::new(&folder)),
        trace: std::env::var_os("RECOMP_TRACE").is_some(),
        trace_filter: std::env::var("RECOMP_TRACE").ok().filter(|value| value != "1"),
        watched: HashMap::new(),
        watch_counts: HashMap::new(),
        profiling: false,
        hits: HashMap::new(),
        error_function: None,
    };
    crate::sys::protect_null_page(cpu.memory);
    println!(
        "memory: guest {:p} to {:p}, the game thread's host heap at {:p}",
        cpu.memory,
        cpu.memory.wrapping_add(1 << 32),
        &*cpu.host as *const host::State
    );
    let errors = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("errors:").map(str::to_string));
    if let Some(address) = errors {
        cpu.host.script.steps.pop_front();
        cpu.error_function = u32::from_str_radix(&address, 16).ok();
        cpu.profiling = true;
    }
    // A script can name a DLL with a `watch:` first step, to log its exports.
    let watched = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("watch:").map(str::to_string));
    if let Some(watched) = watched {
        cpu.host.script.steps.pop_front();
        for (name, image) in &images {
            if *name == watched.to_lowercase() {
                for export in &image.exports {
                    cpu.watched.insert(export.address, export.name.clone().unwrap_or_default());
                }
            }
        }
    }
    for (_, image) in &images {
        unsafe { std::ptr::copy_nonoverlapping(image.memory.as_ptr(), cpu.memory.add(image.base as usize), image.memory.len()) };
    }
    let mut known = HashMap::new();
    for (_, image) in &images {
        resolve(image, &images, &mut cpu, &mut known);
    }
    for ((_, address, _), on) in game.switches.iter().zip(switches) {
        if on {
            cpu.w32(*address, 1);
        }
    }
    cpu.w32(THREAD_BLOCK, 0xffff_ffff); // No exception handlers yet.
    cpu.w32(THREAD_BLOCK + 4, STACK_TOP);
    cpu.w32(THREAD_BLOCK + 8, STACK_TOP - STACK_SIZE);
    cpu.w32(THREAD_BLOCK + 0x18, THREAD_BLOCK);

    println!("{} modules loaded, {} functions, {} imports for the runtime", images.len(), table.len(), cpu.imports.len());
    if let Ok(path) = std::env::var("RECOMP_IMPORTS") {
        let missing: Vec<&str> = cpu.imports.iter().filter(|host| host.function.is_none()).map(|host| host.name.as_str()).collect();
        let _ = std::fs::write(path, missing.join("\n"));
    }
    cpu.host.title = game.title;
    cpu.host.command = command;
    cpu.host.icon = game.icon;
    cpu.host.music = game.music;
    cpu.host.cd = game.cd;
    cpu.host.registry = host::registry::Registry::load(&cpu.host.folder, game.registry);
    cpu.host.mod_choices = game.mods.iter().zip(mods).map(|(row, chosen)| (row.file, chosen)).collect();
    let entry = images[0].1.entry;
    for (name, image) in images {
        cpu.host.modules.push(host::LoadedModule {
            name,
            base: image.base,
            entry: image.entry,
            exports: image.exports,
            started: !image.is_dll, // The program's entry point runs last, below.
        });
    }
    for name in STARTED_FIRST {
        if let Some(index) = cpu.host.modules.iter().position(|module| module.name == *name) {
            cpu.start_module(index);
        }
    }
    cpu.push(0); // Returning from here ends the game.
    cpu.call(entry);
    println!("the game's entry point returned");
}

/// What the player chose, on the command line or in the launcher.
pub struct Settings {
    pub folder: String,
    /// How many times 640x480 3D is drawn at, from 1 to 6.
    pub scale: u32,
    pub fullscreen: bool,
    /// Whether each picture waits for the display's refresh, so none is torn. Off by default.
    pub vsync: bool,
    /// Whether Glide is drawn by the processor instead of the graphics card.
    pub processor: bool,
    /// Anisotropic filtering on the graphics card: 1 (off), 2, 4, 8 or 16.
    pub anisotropy: u32,
    /// Anti-aliasing on the graphics card, when `--msaa=N` is given: samples per pixel, 1 (off), 2,
    /// 4 or 8. Without it the launcher's *Anti-aliasing* row decides (`mods/anti_aliasing.rs`, off by default).
    pub msaa: Option<u32>,
    /// Bump mapping, as the original's settings window has it, when `--bump-mapping=on` or `off`
    /// is given. Without it the launcher's *Bump mapping* row decides (`mods/bump_mapping.rs`,
    /// off by default).
    pub bump_mapping: Option<bool>,
    /// Whether settings, `recomp.log` and unpacked discs go to the XDG folders (Linux).
    pub xdg: bool,
    /// Whether later starts go straight into the game, past the launcher.
    pub skip_launcher: bool,
    /// One for each of the game's switches.
    pub switches: Vec<bool>,
    /// An index into the game's renderers.
    pub renderer: usize,
    /// An index into the game's languages.
    pub language: usize,
    /// One for each of the game's mod rows: the chosen value's index (0 is Off).
    pub mods: Vec<usize>,
}

/// What a mod's launcher check is told: the chosen game folder, and the
/// chosen text language's label, such as `English` (empty for a game with
/// no language list).
pub struct Choices<'a> {
    pub folder: &'a std::path::Path,
    pub language: &'a str,
}

/// A mod's check of the launcher's choices: two short lines of warning, or
/// `None` when all is well.
pub type LauncherCheck = fn(&Choices) -> Option<[String; 2]>;

/// The first warning any of the game's checks gives for these settings.
pub fn check_choices(game: &Game, settings: &Settings) -> Option<[String; 2]> {
    let language = game.languages.get(settings.language).map_or("", |(_, label)| *label);
    let choices = Choices { folder: std::path::Path::new(&settings.folder), language };
    game.checks.iter().find_map(|check| check(&choices))
}

/// A mod's row in the launcher: the file in `mods/`, its label, the values it
/// steps through (`Off`, `On` for an On/Off row), the index it starts with,
/// and whether it's on the launcher's advanced page.
pub struct ModRow {
    pub file: &'static str,
    pub label: &'static str,
    pub values: &'static [&'static str],
    pub default: usize,
    pub advanced: bool,
    /// Not shown in the launcher (`//! setting-choice:`): changed in the game
    /// with `host::set_mod_choice`, and only loaded and saved here.
    pub hidden: bool,
}

impl ModRow {
    /// A value's index, from its name (ignoring case) or its number.
    pub fn find(&self, value: &str) -> Option<usize> {
        let value = value.trim();
        self.values.iter().position(|name| name.eq_ignore_ascii_case(value)).or_else(|| value.parse().ok().filter(|&at| at < self.values.len()))
    }
}

/// The renderer or language named by a label or a switch, ignoring case.
pub fn find_choice(choices: &[(&str, &str)], name: &str) -> Option<usize> {
    choices.iter().position(|(switch, label)| label.eq_ignore_ascii_case(name) || switch.eq_ignore_ascii_case(name))
}

/// The game's command line, with the chosen renderer's and language's switches in place of
/// any others from those lists.
fn command_with_choices(game: &Game, settings: &Settings) -> String {
    let lists = [(game.renderers, settings.renderer), (game.languages, settings.language)];
    let listed = |word: &str| lists.iter().any(|(list, _)| list.iter().any(|(switch, _)| switch.eq_ignore_ascii_case(word)));
    let mut words: Vec<&str> = game.command.split_whitespace().filter(|word| !listed(word)).collect();
    for (list, index) in lists {
        if let Some((chosen, _)) = list.get(index) {
            words.push(chosen);
        }
    }
    words.join(" ")
}

pub const DEFAULT_SCALE: u32 = 3;
pub const DEFAULT_ANISOTROPY: u32 = 16;

/// The nearest offered anisotropy at or below `wanted`: 1 (off), 2, 4, 8 or 16.
pub fn anisotropy_step(wanted: u32) -> u32 {
    [16, 8, 4, 2].into_iter().find(|&step| wanted >= step).unwrap_or(1)
}

/// Reads `[folder] [--scale=N] [--fullscreen] [--vsync=on|off] [--drawing=processor|card] [--renderer=NAME] [--language=NAME]
/// [--mod-off=NAME] [--mod-on=NAME] [--mod=NAME:VALUE] [--play] [game switches]`. `--mod-off` picks a row's
/// first value and `--mod-on` its second; `--mod=` takes a value's name or number.
/// `[--add-patch=FILE] [--install-dir=DIR]` are patch 445's: see `game_folder` and `Installer::new`.
pub(crate) fn settings_from_arguments(game: &Game, arguments: &[String]) -> Settings {
    let has = |wanted: &str| arguments.iter().any(|argument| argument.eq_ignore_ascii_case(wanted));
    let scale = arguments.iter().find_map(|argument| argument.strip_prefix("--scale=")?.parse().ok());
    let scale = scale.or_else(|| std::env::var("RECOMP_SCALE").ok()?.parse().ok());
    Settings {
        folder: arguments.iter().find(|argument| !argument.starts_with("--")).cloned().unwrap_or_else(|| default_folder(game)),
        scale: scale.unwrap_or(DEFAULT_SCALE).clamp(1, 6),
        fullscreen: has("--fullscreen"),
        // Off unless asked for or saved: the launcher's VSync row and the F7 hotkey turn it on
        // (user, 2026-12-11; it was on by default before).
        vsync: has("--vsync=on"),
        processor: has("--drawing=processor"),
        anisotropy: arguments.iter().find_map(|argument| argument.strip_prefix("--anisotropy=")?.parse().ok()).map_or(DEFAULT_ANISOTROPY, anisotropy_step),
        msaa: recomp_msaa::from_arguments(arguments).map(|level| level as u32),
        bump_mapping: if has("--bump-mapping=on") { Some(true) } else if has("--bump-mapping=off") { Some(false) } else { None },
        xdg: host::launcher::xdg_on(),
        skip_launcher: false,
        switches: game.switches.iter().map(|(name, _, _)| has(name)).collect(),
        renderer: arguments.iter().find_map(|argument| find_choice(game.renderers, argument.strip_prefix("--renderer=")?)).unwrap_or(0),
        language: arguments.iter().find_map(|argument| find_choice(game.languages, argument.strip_prefix("--language=")?)).unwrap_or(0),
        mods: game.mods.iter().map(|row| mod_from_arguments(row, arguments).unwrap_or(row.default)).collect(),
    }
}

/// The value a command line chose for a mod row, if it named the row.
pub fn mod_from_arguments(row: &ModRow, arguments: &[String]) -> Option<usize> {
    let named = |prefix: &str| arguments.iter().any(|argument| argument.strip_prefix(prefix).is_some_and(|name| name.eq_ignore_ascii_case(row.file)));
    let chosen = arguments.iter().find_map(|argument| {
        let (file, value) = argument.strip_prefix("--mod=")?.split_once(':')?;
        file.eq_ignore_ascii_case(row.file).then(|| row.find(value)).flatten()
    });
    chosen.or(if named("--mod-off=") { Some(0) } else if named("--mod-on=") { Some(1) } else { None })
}

/// Ends a start that can't go on, saying why. A scripted run has nobody to
/// close a message box, so it only prints.
fn stop(title: &str, text: &str) -> ! {
    if std::env::var_os("RECOMP_SCRIPT").is_some_and(|script| !script.is_empty()) {
        eprintln!("{text}");
    } else {
        host::video::show_error(title, text);
    }
    std::process::exit(1);
}

/// Runs the game on a thread with a host stack deep enough for its calls.
pub fn run(game: &'static Game) {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    host::launcher::choose_folders(game, &arguments);
    // Names the log, so a crash from here on is in it.
    let installer = host::patch445::Installer::new(game.title, game.version, &arguments);
    report_crashes(game.title);
    let mut settings = settings_from_arguments(game, &arguments);
    host::launcher::snapshot(game, &settings);
    // `--speaker-test` plays on each speaker instead of starting the game.
    if arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--speaker-test")) {
        std::process::exit(host::launcher::speaker_test(game));
    }
    // The port's keys as the player set them, with or without the launcher.
    host::launcher::load_hotkeys(game);
    if host::launcher::wanted(&arguments) {
        // The launcher guesses no folder: it shows the one saved last time, or none to choose.
        if !arguments.iter().any(|argument| !argument.starts_with("--")) {
            settings.folder = String::new();
        }
        // A player starts in fullscreen unless they chose a window before
        // (the saved setting wins) or asked for one with `--window`.
        settings.fullscreen = !arguments.iter().any(|argument| argument == "--window");
        if host::launcher::skipped(game, &arguments, &mut settings) {
            // Straight into the game with the saved settings.
        } else {
            match host::launcher::show(game, settings) {
                host::launcher::Outcome::Start(chosen) => settings = chosen,
                host::launcher::Outcome::Quit => std::process::exit(0),
                host::launcher::Outcome::Unavailable(unchanged) => settings = unchanged,
            }
        }
    }
    // The graphics code reads these when the game opens its window.
    std::env::set_var("RECOMP_SCALE", settings.scale.to_string());
    if settings.fullscreen {
        std::env::set_var("RECOMP_FULLSCREEN", "1");
    }
    // Only ever set: the player's own RECOMP_NO_VSYNC wins, as it does for tests.
    if !settings.vsync {
        std::env::set_var("RECOMP_NO_VSYNC", "1");
    }
    if std::env::var_os("RECOMP_ANISOTROPY").is_none() {
        std::env::set_var("RECOMP_ANISOTROPY", settings.anisotropy.to_string());
    }
    // Only set when the command line asks: the launcher's rows decide otherwise.
    if let (Some(msaa), None) = (settings.msaa, std::env::var_os("RECOMP_MSAA")) {
        std::env::set_var("RECOMP_MSAA", msaa.to_string());
    }
    if let (Some(bump), None) = (settings.bump_mapping, std::env::var_os("RECOMP_BUMP_MAPPING")) {
        std::env::set_var("RECOMP_BUMP_MAPPING", if bump { "1" } else { "0" });
    }
    // The player's own RECOMP_GLIDE wins, as it does for tests.
    if settings.processor && std::env::var_os("RECOMP_GLIDE").is_none() {
        std::env::set_var("RECOMP_GLIDE", "cpu");
    }
    let command: &'static str = Box::leak(command_with_choices(game, &settings).into_boxed_str());
    let Settings { mut folder, switches, mods, .. } = settings;
    // A disc image or a base game given on the command line, or the base game chosen in the launcher.
    let patch = arguments.iter().find_map(|argument| argument.strip_prefix("--add-patch="));
    folder = game_folder(game, &installer, &folder, patch).unwrap_or_else(|text| stop(game.title, &text));
    host::patch445::log_line(&format!("game folder: {folder}\ncommand: {command}"));
    if let Err(text) = check_files(game, &folder) {
        stop(game.title, &text);
    }
    // Named, so that a crash report tells the game's thread from a library's.
    let thread = std::thread::Builder::new().name("game".to_string()).stack_size(HOST_STACK).spawn(move || start(game, folder, switches, mods, command));
    if thread.expect("couldn't start the game's thread").join().is_err() {
        std::process::exit(1);
    }
}
