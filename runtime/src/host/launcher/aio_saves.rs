//! Saves made with the AiO patch, which keeps them in `Documents\My Games\Drakan\Saves`
//! instead of the game's own folder, and the launcher's offer to copy them over.
//!
//! A copy only: the AiO folder stays as it was, and a save the game folder already has under
//! the same name is never replaced.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The row's label, and what its right side says (`action`).
pub const LABEL: &str = "Copy saves from the AiO patch";

/// Where the saves are, below a `Documents` folder.
const UNDER_DOCUMENTS: [&str; 3] = ["My Games", "Drakan", "Saves"];

/// The folder in `parent` called `name`, whatever its case.
fn child(parent: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(parent).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(name)).map(|entry| entry.path())
}

/// Where Steam keeps its files below a home folder: the usual link, the folder it points to,
/// and Flatpak's.
const STEAM_FOLDERS: [&str; 3] = [".steam/steam", ".local/share/Steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam"];

/// The Steam folders below a home folder that exist, each place once: `~/.steam/steam` is a
/// link to `~/.local/share/Steam`, and searching both would read every prefix twice.
pub fn steam_folders(home: &Path) -> Vec<PathBuf> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut found = Vec::new();
    for name in STEAM_FOLDERS {
        let folder = home.join(name);
        let Ok(real) = folder.canonicalize() else { continue };
        if !seen.contains(&real) {
            seen.push(real);
            found.push(folder);
        }
    }
    found
}

/// The AiO saves folders of this machine, once the search for them has ended. The search
/// reads every Proton prefix of a Steam Deck's library, which takes seconds there, so it runs
/// on a thread of its own (`start_search`) and the launcher opens without it.
static SOURCES: Mutex<Option<Vec<PathBuf>>> = Mutex::new(None);

/// Starts the search on its own thread, once.
pub fn start_search() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(|| search_now());
    });
}

/// Does the search here and keeps the result, for a run that draws the launcher once.
pub fn search_now() {
    let found = source_folders(&documents_folders());
    *SOURCES.lock().unwrap() = Some(found);
}

/// The folders the search found, or `None` while it still runs (or hasn't started).
pub fn found_sources() -> Option<Vec<PathBuf>> {
    SOURCES.lock().unwrap().clone()
}

/// The user folders of the Proton prefixes below a Steam folder
/// (`steamapps/compatdata/APPID/pfx/drive_c/users/NAME`): every app id's, since the game's
/// isn't known. Only the Steam folder's own library: a library on another disk isn't searched.
pub fn proton_users(steam: &Path) -> Vec<PathBuf> {
    let folders = |parent: PathBuf| {
        let mut found: Vec<PathBuf> = std::fs::read_dir(parent).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
        found.sort();
        found
    };
    folders(steam.join("steamapps").join("compatdata")).into_iter().flat_map(|app| folders(app.join("pfx").join("drive_c").join("users"))).collect()
}

/// The `Documents` folders this machine may have: the user's own on Windows (and the one
/// OneDrive moves it to), and the ones in a Wine prefix, a Steam Proton prefix or the home
/// folder on Linux.
pub fn documents_folders() -> Vec<PathBuf> {
    let variable = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    documents_folders_of(variable("USERPROFILE"), variable("HOME"), variable("WINEPREFIX"))
}

/// `documents_folders` for given `USERPROFILE`, `HOME` and `WINEPREFIX` values, so a test can
/// give it a made-up home folder instead of the machine's own.
pub fn documents_folders_of(profile: Option<PathBuf>, home: Option<PathBuf>, wine_prefix: Option<PathBuf>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(profile) = profile {
        roots.push(profile.join("OneDrive"));
        roots.push(profile);
    }
    if let Some(home) = home {
        let prefix = wine_prefix.unwrap_or_else(|| home.join(".wine"));
        if let Ok(users) = std::fs::read_dir(prefix.join("drive_c").join("users")) {
            roots.extend(users.flatten().map(|user| user.path()));
        }
        for steam in steam_folders(&home) {
            roots.extend(proton_users(&steam));
        }
        roots.push(home);
    }
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        for name in ["Documents", "My Documents"] {
            if let Some(folder) = child(&root, name) {
                // Wine links one of them to the other, and a home folder may be the profile.
                let same = |other: &PathBuf| other == &folder || matches!((other.canonicalize(), folder.canonicalize()), (Ok(a), Ok(b)) if a == b);
                if !found.iter().any(same) {
                    found.push(folder);
                }
            }
        }
    }
    found
}

/// The AiO saves folders below these `Documents` folders.
pub fn source_folders(documents: &[PathBuf]) -> Vec<PathBuf> {
    documents.iter().filter_map(|folder| UNDER_DOCUMENTS.iter().try_fold(folder.clone(), |at, name| child(&at, name))).collect()
}

/// The folder the game saves in, below its own folder: the one there, whatever its case, or
/// the one the game makes.
pub fn saves_folder(game: &Path) -> PathBuf {
    child(game, "Saves").unwrap_or_else(|| game.join("Saves"))
}

/// The saves to copy, and how many of the AiO folders' saves the game folder has already.
#[derive(Debug, Default, PartialEq)]
pub struct Offer {
    pub copy: Vec<PathBuf>,
    pub already: usize,
}

fn is_save(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("rsg")) && path.is_file()
}

/// What the `sources` hold that `target` doesn't (names compared without case). A save that
/// two sources hold is taken from the first.
pub fn offer(sources: &[PathBuf], target: &Path) -> Offer {
    let name_of = |path: &Path| path.file_name().map(|name| name.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut have: Vec<String> = std::fs::read_dir(target).into_iter().flatten().flatten().map(|entry| name_of(&entry.path())).collect();
    let mut offer = Offer::default();
    for source in sources {
        let mut files: Vec<PathBuf> = std::fs::read_dir(source).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| is_save(path)).collect();
        files.sort();
        for file in files {
            let name = name_of(&file);
            if have.contains(&name) {
                offer.already += 1;
            } else {
                have.push(name);
                offer.copy.push(file);
            }
        }
    }
    offer
}

/// Copies the offered saves into `target`, which is made if it isn't there. Never replaces a
/// file. Returns how many were copied.
pub fn copy(offer: &Offer, target: &Path) -> Result<usize, String> {
    std::fs::create_dir_all(target).map_err(|problem| format!("Can't make {}: {problem}", target.display()))?;
    let mut copied = 0;
    for file in &offer.copy {
        let Some(name) = file.file_name() else { continue };
        let mut from = std::fs::File::open(file).map_err(|problem| format!("Can't read {}: {problem}", file.display()))?;
        let destination = target.join(name);
        // `create_new` fails on a file that's there, so nothing is ever replaced.
        let mut to = match std::fs::OpenOptions::new().write(true).create_new(true).open(&destination) {
            Ok(to) => to,
            Err(problem) if problem.kind() == ErrorKind::AlreadyExists => continue,
            Err(problem) => return Err(format!("Can't write {}: {problem}", destination.display())),
        };
        if let Err(problem) = std::io::copy(&mut from, &mut to) {
            // A half-written copy would look like a save: take it away.
            drop(to);
            let _ = std::fs::remove_file(&destination);
            return Err(format!("Can't copy {}: {problem}", file.display()));
        }
        copied += 1;
    }
    Ok(copied)
}

/// What the row's right side says.
pub fn action(count: usize) -> String {
    format!("Copy {count}")
}

/// The two lines shown after a copy, in the place of the hints.
pub fn result_lines(copied: usize) -> [String; 2] {
    [format!("Copied {copied} save{} to the game's Saves folder", if copied == 1 { "" } else { "s" }), "The AiO folder was left as it was".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use recomp_host::font;
    use recomp_host::screen::{MARGIN, WIDTH};
    use std::sync::atomic::{AtomicU32, Ordering};

    /// An empty folder of its own, which the test takes away at its end.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Scratch {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let root = std::env::temp_dir().join(format!("aio saves tëst {} {}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            Scratch(root)
        }

        fn file(&self, path: &str, content: &str) -> PathBuf {
            let full = self.0.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(&full, content).unwrap();
            full
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_saves_folder_is_found_below_documents_whatever_its_case() {
        let scratch = Scratch::new();
        scratch.file("Documents/my games/DRAKAN/saves/a.rsg", "a");
        scratch.file("Other/My Games/Drakan/Saves/b.rsg", "b");
        let found = source_folders(&[scratch.0.join("Documents"), scratch.0.join("Other"), scratch.0.join("Missing")]);
        assert_eq!(found, vec![scratch.0.join("Documents/my games/DRAKAN/saves"), scratch.0.join("Other/My Games/Drakan/Saves")]);
    }

    #[test]
    fn the_user_folders_of_every_proton_prefix_are_found() {
        let scratch = Scratch::new();
        scratch.file("steam/steamapps/compatdata/1234/pfx/drive_c/users/steamuser/Documents/My Games/Drakan/Saves/a.rsg", "a");
        scratch.file("steam/steamapps/compatdata/99/pfx/drive_c/users/steamuser/Documents/readme.txt", "not drakan");
        scratch.file("steam/steamapps/compatdata/5/notaprefix.txt", "a file, not a folder");
        scratch.file("steam/steamapps/common/Game/file.txt", "another library folder");
        let users = proton_users(&scratch.0.join("steam"));
        assert_eq!(users, vec![scratch.0.join("steam/steamapps/compatdata/1234/pfx/drive_c/users/steamuser"), scratch.0.join("steam/steamapps/compatdata/99/pfx/drive_c/users/steamuser")]);
        // Below those, the saves are found like any others.
        let documents: Vec<PathBuf> = users.iter().map(|user| user.join("Documents")).collect();
        assert_eq!(source_folders(&documents), vec![scratch.0.join("steam/steamapps/compatdata/1234/pfx/drive_c/users/steamuser/Documents/My Games/Drakan/Saves")]);
    }

    /// The whole way a Steam player's saves take: a made-up home folder with a Proton prefix
    /// (and Steam's usual link to its folder, the way a real one has it), then the search, the
    /// offer and the copy into the game's own `Saves` folder.
    #[test]
    fn saves_in_a_steam_proton_prefix_reach_the_games_saves_folder() {
        let scratch = Scratch::new();
        let home = scratch.0.join("home");
        let documents = "home/.local/share/Steam/steamapps/compatdata/221380/pfx/drive_c/users/steamuser/Documents/My Games/Drakan/Saves";
        scratch.file(&format!("{documents}/quick.rsg"), "AiO quick save");
        scratch.file(&format!("{documents}/Level 2.rsg"), "AiO second save");
        scratch.file(&format!("{documents}/notes.txt"), "not a save");
        // Other games' prefixes hold nothing of Drakan's.
        scratch.file("home/.local/share/Steam/steamapps/compatdata/570/pfx/drive_c/users/steamuser/Documents/My Games/Other/Saves/other.rsg", "other game");
        // The game folder already has one of the saves, and it must stay as it is.
        scratch.file("game/Saves/QUICK.rsg", "the game's own quick save");
        #[cfg(unix)]
        {
            std::fs::create_dir_all(home.join(".steam")).unwrap();
            std::os::unix::fs::symlink(home.join(".local/share/Steam"), home.join(".steam/steam")).unwrap();
        }

        let sources = source_folders(&documents_folders_of(None, Some(home.clone()), None));
        // Steam's link and its folder are one place: it's found once, by whichever name comes first.
        let real = home.join(".local/share/Steam/steamapps/compatdata/221380/pfx/drive_c/users/steamuser/Documents/My Games/Drakan/Saves");
        assert_eq!(sources.len(), 1, "{sources:?}");
        assert_eq!(sources[0].canonicalize().unwrap(), real.canonicalize().unwrap());
        let target = saves_folder(&scratch.0.join("game"));
        let offer = offer(&sources, &target);
        assert_eq!(offer.already, 1, "quick.rsg is the game's already");
        assert_eq!(copy(&offer, &target), Ok(1));
        assert_eq!(std::fs::read_to_string(target.join("Level 2.rsg")).unwrap(), "AiO second save");
        assert_eq!(std::fs::read_to_string(target.join("QUICK.rsg")).unwrap(), "the game's own quick save");
        assert!(!target.join("notes.txt").exists() && !target.join("other.rsg").exists());
        // The Proton folder is left as it was.
        assert_eq!(std::fs::read_to_string(sources[0].join("quick.rsg")).unwrap(), "AiO quick save");
        assert_eq!(std::fs::read_to_string(sources[0].join("Level 2.rsg")).unwrap(), "AiO second save");
    }

    #[cfg(unix)]
    #[test]
    fn steams_link_and_its_folder_are_one_place_searched_once() {
        let scratch = Scratch::new();
        scratch.file("home/.local/share/Steam/steamapps/compatdata/1/x.txt", "x");
        std::fs::create_dir_all(scratch.0.join("home/.steam")).unwrap();
        std::os::unix::fs::symlink(scratch.0.join("home/.local/share/Steam"), scratch.0.join("home/.steam/steam")).unwrap();
        // The link comes first in the list, so it is the one kept.
        assert_eq!(steam_folders(&scratch.0.join("home")), vec![scratch.0.join("home/.steam/steam")]);
    }

    #[test]
    fn steam_folders_that_are_missing_are_left_out() {
        let scratch = Scratch::new();
        assert!(steam_folders(&scratch.0.join("home")).is_empty());
        scratch.file("home/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/x.txt", "x");
        assert_eq!(steam_folders(&scratch.0.join("home")), vec![scratch.0.join("home/.var/app/com.valvesoftware.Steam/.local/share/Steam")]);
    }

    #[test]
    fn flatpak_steam_is_searched_too() {
        let scratch = Scratch::new();
        scratch.file("home/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/compatdata/7/pfx/drive_c/users/steamuser/Documents/My Games/Drakan/Saves/a.rsg", "a");
        let sources = source_folders(&documents_folders_of(None, Some(scratch.0.join("home")), None));
        assert_eq!(sources.len(), 1);
        assert!(sources[0].ends_with("Drakan/Saves"));
    }

    #[test]
    fn no_steam_folder_gives_no_users() {
        let scratch = Scratch::new();
        assert!(proton_users(&scratch.0.join("missing")).is_empty());
        scratch.file("steam/steamapps/other.txt", "no compatdata folder");
        assert!(proton_users(&scratch.0.join("steam")).is_empty());
    }

    #[test]
    fn only_saves_the_game_folder_lacks_are_offered() {
        let scratch = Scratch::new();
        scratch.file("aio/one.rsg", "1");
        scratch.file("aio/Two.RSG", "2");
        scratch.file("aio/three.rsg", "3");
        scratch.file("aio/readme.txt", "not a save");
        scratch.file("game/Saves/ONE.rsg", "old");
        let offer = offer(&[scratch.0.join("aio")], &scratch.0.join("game/Saves"));
        assert_eq!(offer.already, 1);
        assert_eq!(offer.copy, vec![scratch.0.join("aio/Two.RSG"), scratch.0.join("aio/three.rsg")]);
    }

    #[test]
    fn a_save_two_folders_hold_is_taken_once() {
        let scratch = Scratch::new();
        scratch.file("a/x.rsg", "from a");
        scratch.file("b/X.rsg", "from b");
        let offer = offer(&[scratch.0.join("a"), scratch.0.join("b")], &scratch.0.join("nothing"));
        assert_eq!(offer.copy, vec![scratch.0.join("a/x.rsg")]);
        assert_eq!(offer.already, 1);
    }

    #[test]
    fn nothing_is_offered_without_saves_or_a_folder() {
        let scratch = Scratch::new();
        assert_eq!(offer(&[scratch.0.join("missing")], &scratch.0.join("game/Saves")), Offer::default());
        scratch.file("aio/readme.txt", "x");
        assert_eq!(offer(&[scratch.0.join("aio")], &scratch.0.join("game/Saves")), Offer::default());
    }

    #[test]
    fn copying_makes_the_folder_keeps_the_originals_and_replaces_nothing() {
        let scratch = Scratch::new();
        let first = scratch.file("aio/one.rsg", "AiO one");
        scratch.file("aio/two.rsg", "AiO two");
        let target = scratch.0.join("game/Saves");
        let found = offer(&[scratch.0.join("aio")], &target);
        assert_eq!(copy(&found, &target), Ok(2));
        assert_eq!(std::fs::read_to_string(target.join("one.rsg")).unwrap(), "AiO one");
        assert_eq!(std::fs::read_to_string(target.join("two.rsg")).unwrap(), "AiO two");
        assert_eq!(std::fs::read_to_string(first).unwrap(), "AiO one");
        // Offered again after the game folder has changed its own copy: not replaced, even when
        // an old offer is used.
        std::fs::write(target.join("one.rsg"), "played on").unwrap();
        assert_eq!(copy(&found, &target), Ok(0));
        assert_eq!(std::fs::read_to_string(target.join("one.rsg")).unwrap(), "played on");
        assert_eq!(offer(&[scratch.0.join("aio")], &target).copy, Vec::<PathBuf>::new());
    }

    #[test]
    fn the_games_saves_folder_keeps_its_case() {
        let scratch = Scratch::new();
        scratch.file("game/SAVES/a.rsg", "a");
        assert_eq!(saves_folder(&scratch.0.join("game")), scratch.0.join("game/SAVES"));
        assert_eq!(saves_folder(&scratch.0.join("none")), scratch.0.join("none/Saves"));
    }

    #[test]
    fn the_rows_texts_fit_their_line() {
        // The label and the action share a row, and the lines after a copy stand alone.
        for count in [1, 9, 99, 999] {
            assert!(font::ROW.text_width(LABEL) + font::ROW.width + font::ROW.text_width(&action(count)) <= WIDTH - 2.0 * MARGIN - 8.0, "{count}");
            for line in result_lines(count) {
                assert!(font::SMALL.text_width(&line) <= WIDTH - 2.0 * MARGIN, "{line:?}");
            }
        }
        assert_eq!(result_lines(1)[0], "Copied 1 save to the game's Saves folder");
    }
}
