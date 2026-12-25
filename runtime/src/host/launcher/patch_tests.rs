//! The launcher from a picked disc to the install that runs, as the player
//! goes: pick, add the patch, start, start again. Made-up data only.

use super::*;
use crate::host::patch445::tests::World;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

struct Player {
    world: World,
    game: Game,
    settings: Settings,
    choice: Choice,
    /// Saving and loading settings reads and sets the hotkeys, which other tests change.
    _hotkeys: std::sync::MutexGuard<'static, ()>,
}

fn settings() -> Settings {
    Settings {
        folder: String::new(),
        scale: 3,
        fullscreen: false,
        vsync: true,
        processor: false,
        anisotropy: 16,
        msaa: None,
        bump_mapping: None,
        xdg: false,
        skip_launcher: false,
        switches: Vec::new(),
        renderer: 0,
        language: 0,
        mods: Vec::new(),
    }
}

impl Player {
    fn new() -> Player {
        let _hotkeys = hotkeys::list_lock();
        let world = World::new();
        recomp_host::settings::set_program_folder_for_tests(Some(world.beside.clone()));
        let module = |file: &'static str, contents: &[&str]| {
            let hashes: Vec<String> =
                contents.iter().map(|text| Sha256::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()).collect();
            loader::Module { file, base: 0, sha256: Box::leak(hashes.join(" ").into_boxed_str()), code: "", pointers: "", name: "patch 445" }
        };
        let modules = vec![
            module("Drakan.exe", &["program 445"]),
            module("Dragon.rfl", &["library 445"]),
            module("RERES.dll", &["english resources", "german resources"]),
        ];
        let game = Game {
            title: "Test",
            version: "0",
            needs: "patch 445",
            command: "Drakan.exe",
            switches: &[],
            renderers: &[],
            languages: &[],
            mods: &[],
            checks: &[],
            modules: Box::leak(modules.into_boxed_slice()),
            table: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            theme: "",
        };
        let choice = Choice::of(&game, &world.installer, "");
        Player { world, game, settings: settings(), choice, _hotkeys }
    }

    /// What the launcher does with a picked or dropped path.
    fn pick(&mut self, path: &Path) -> (String, bool) {
        let path = path.display().to_string();
        if self.world.installer.looks_like_patch(Path::new(&path), self.choice.offer().is_some()) {
            if add_patch(&self.game, &self.world.installer, &self.settings.folder, &mut self.choice, &path, &mut |_, _| true) {
                save(&self.game, &self.settings);
            }
        } else {
            self.settings.folder = game_place(&self.game, &self.world.installer, &path);
            self.choice = Choice::of(&self.game, &self.world.installer, &self.settings.folder);
        }
        self.choice.status.clone()
    }

    fn starts_from(&self) -> Result<PathBuf, String> {
        loader::game_folder(&self.game, &self.world.installer, &self.settings.folder, None).map(PathBuf::from)
    }

    fn has_patch_row(&self) -> bool {
        rows(&self.game, Tab::Main, &self.choice).contains(&Row::Patch)
    }

    fn next_launch(&mut self) {
        self.settings = settings();
        load(&self.game, &mut self.settings, false);
        self.choice = Choice::of(&self.game, &self.world.installer, &self.settings.folder);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        recomp_host::settings::set_program_folder_for_tests(None);
    }
}

#[test]
fn an_image_gets_the_patch_and_stays_chosen() {
    let mut player = Player::new();
    let image = player.world.image(true);
    assert!(!player.has_patch_row(), "nothing is chosen");
    assert_eq!(player.pick(&image), ("Found: German CD, needs patch 445".to_string(), false));
    assert!(player.has_patch_row() && player.choice.waiting);
    let all = rows(&player.game, Tab::Main, &player.choice);
    assert!(all[next_row(&all, &player.choice)] == Row::Patch, "the patch's row is selected");
    assert!(player.starts_from().unwrap_err().contains("drak445german.zip"));

    let zip = player.world.patch_zip(true);
    assert_eq!(player.pick(&zip), ("Found: patch 445 (German CD)".to_string(), true));
    assert!(!player.has_patch_row());
    assert_eq!(Path::new(&player.settings.folder), image);
    let install = player.world.beside.join(loader::own_folder_name());
    assert_eq!(player.starts_from().unwrap(), install);

    player.next_launch();
    assert_eq!(Path::new(&player.settings.folder), std::fs::canonicalize(&image).unwrap());
    assert!(player.choice.status.1);
    assert_eq!(player.starts_from().unwrap(), install);
}

/// Extreme Assault's bug (user, 2026-11-22): a German image started the English game.
#[test]
fn another_languages_install_never_starts_for_an_image() {
    let mut player = Player::new();
    let (english, german) = (player.world.image(false), player.world.image(true));
    player.pick(&english);
    let zip = player.world.patch_zip(false);
    assert!(player.pick(&zip).1);
    let english_install = player.starts_from().unwrap();

    assert_eq!(player.pick(&german), ("Found: German CD, needs patch 445".to_string(), false));
    assert!(player.starts_from().is_err());
    let zip = player.world.patch_zip(true);
    assert!(player.pick(&zip).1);
    let german_install = player.starts_from().unwrap();
    assert_eq!(german_install, player.world.beside.join(format!("{}-german", loader::own_folder_name())));
    assert_eq!(std::fs::read(german_install.join("RERES.dll")).unwrap(), b"german resources");
    assert_eq!(std::fs::read(english_install.join("RERES.dll")).unwrap(), b"english resources");

    assert!(player.pick(&english).1);
    assert_eq!(player.starts_from().unwrap(), english_install);
}

#[test]
fn every_way_of_picking_the_base_game() {
    let mut player = Player::new();
    let (disc, retail, image) = (player.world.disc(false), player.world.retail(false), player.world.image(false));
    let cases = [
        (disc.clone(), disc.clone(), "CD"),
        (disc.join("Setup"), disc.join("Setup"), "CD"),
        (disc.join("Setup/SETUP.EXE"), disc.clone(), "CD"),
        (disc.join("Setup/data1.cab"), disc.clone(), "CD"),
        (disc.join("Setup/layout.bin"), disc.clone(), "CD"),
        (image.clone(), image.clone(), "CD"),
        (image.with_extension("bin"), image.with_extension("bin"), "CD"),
        (image.parent().unwrap().to_path_buf(), image.clone(), "CD"),
        (retail.clone(), retail.clone(), "game"),
        (retail.join("Drakan.exe"), retail.clone(), "game"),
    ];
    for (picked, chosen, kind) in cases {
        assert_eq!(player.pick(&picked), (format!("Found: English {kind}, needs patch 445"), false), "{}", picked.display());
        assert_eq!(Path::new(&player.settings.folder), chosen);
    }
}

#[test]
fn a_wrong_patch_keeps_the_game_chosen_and_the_row() {
    let mut player = Player::new();
    let disc = player.world.disc(false);
    player.pick(&disc);
    let wrong = player.world.put("downloads/holiday.zip", b"photos");
    assert_eq!(player.pick(&wrong), ("That isn't patch 445".to_string(), false));
    assert!(player.has_patch_row() && !player.choice.waiting);
    let german = player.world.patch_zip(true);
    assert_eq!(player.pick(&german).0, "Needs the English patch, not German");
    assert_eq!(Path::new(&player.settings.folder), disc);
    let right = player.world.patch_zip(false);
    assert!(player.pick(&right).1);
}

#[test]
fn the_row_shows_only_where_it_does_something() {
    let mut player = Player::new();
    let zip = player.world.patch_zip(false);
    assert_eq!(player.pick(&zip), (patch445::NO_BASE.to_string(), false));
    assert!(!player.has_patch_row());

    let disc = player.world.disc(false);
    player.pick(&disc);
    assert!(player.has_patch_row());
    player.pick(&zip);
    let install = player.starts_from().unwrap();
    // The install chosen by itself is a game with 445 already.
    assert_eq!(player.pick(&install), ("Found: patch 445".to_string(), true));
    assert!(!player.has_patch_row());
    assert_eq!(player.pick(&zip), (ALREADY_PATCHED.to_string(), true));
}

#[test]
fn an_install_that_went_away_asks_for_the_patch_again() {
    let mut player = Player::new();
    let disc = player.world.disc(true);
    player.pick(&disc);
    let zip = player.world.patch_zip(true);
    player.pick(&zip);
    std::fs::remove_dir_all(player.starts_from().unwrap()).unwrap();
    player.next_launch();
    assert!(!player.choice.status.1 && player.has_patch_row());
}

#[test]
fn the_command_line_installs_too() {
    let mut player = Player::new();
    let image = player.world.image(false);
    player.settings.folder = image.display().to_string();
    let zip = player.world.patch_zip(false);
    let folder = loader::game_folder(&player.game, &player.world.installer, &player.settings.folder, Some(&zip.display().to_string())).unwrap();
    assert_eq!(Path::new(&folder), player.world.beside.join(loader::own_folder_name()));
    // And the next start needs no patch, also from the image's folder.
    player.settings.folder = image.parent().unwrap().display().to_string();
    assert_eq!(player.starts_from().unwrap(), Path::new(&folder));
}

#[test]
fn an_old_settings_file_counts_only_for_this_games_folder() {
    let mut player = Player::new();
    // A folder with the patched programs, and another port's.
    let ours = player.world.root.join("installed");
    for (file, contents) in [("Drakan.exe", "program 445"), ("Dragon.rfl", "library 445"), ("RERES.dll", "english resources")] {
        player.world.put(&format!("installed/{file}"), contents.as_bytes());
    }
    let theirs = player.world.root.join("other-port");
    std::fs::create_dir_all(&theirs).unwrap();
    // `settings.ini`, which every port's launcher wrote before each had its own name.
    let old = player.world.beside.join(OLD_SETTINGS_FILE);
    let write_old = |folder: &Path| std::fs::write(&old, format!("{SETTINGS_HEADER}folder={}\nscale=5\n", folder.display())).unwrap();

    write_old(&theirs);
    player.next_launch();
    assert_eq!((player.settings.folder.as_str(), player.settings.scale), ("", 3));
    write_old(&ours);
    player.next_launch();
    assert_eq!((Path::new(&player.settings.folder), player.settings.scale), (ours.as_path(), 5));
}

/// The mods the sound page holds (`SOUND_PAGE`), and one that stays on the first page.
fn sound_rows() -> &'static [loader::ModRow] {
    let row = |file: &'static str, label: &'static str, values: &'static [&'static str]| loader::ModRow { file, label, values, default: 0, advanced: false, hidden: false };
    Box::leak(Box::new([
        row("a3d", "A3D", &["Off", "On"]),
        row("eax", "EAX", &["Off", "On"]),
        row("sound", "3D sound", &["Off", "On"]),
        row("speakers", "Speakers", &["Stereo", "Headphones", "Surround 5.1"]),
        row("violence", "Violence", &["Game setting", "No blood"]),
    ]))
}

#[test]
fn the_sound_options_are_on_their_own_tab() {
    let mut player = Player::new();
    player.game.mods = sound_rows();
    player.settings.mods = vec![0; 6];
    let name = |row: &Row| match row {
        Row::Mod(index) => player.game.mods[*index].file,
        _ => "",
    };
    // The main tab keeps the other mods, and the Sound tab is in the bar after Graphics.
    let main = rows(&player.game, Tab::Main, &player.choice);
    assert_eq!(main.iter().map(name).filter(|file| !file.is_empty()).collect::<Vec<_>>(), ["violence"]);
    assert_eq!(tabs(&player.game)[..4], [Tab::Main, Tab::Graphics, Tab::Sound, Tab::Hotkeys]);
    // The tab: the dialog's options in its order, then the speaker test (user, 2026-12-11).
    let sound = rows(&player.game, Tab::Sound, &player.choice);
    assert_eq!(sound.iter().map(name).filter(|file| !file.is_empty()).collect::<Vec<_>>(), ["sound", "eax", "a3d", "speakers"]);
    assert_eq!(sound[sound.len() - 3..], [Row::SpeakerTest, Row::Start, Row::Quit]);
}

#[test]
fn a_sound_row_changed_and_left_with_quit_is_still_set_at_the_next_start() {
    let mut player = Player::new();
    player.game.mods = sound_rows();
    player.settings.mods = vec![0; 6];
    // Speakers from the first value to Headphones, as the player does before Quit.
    player.settings.mods[4] = 1;
    save(&player.game, &player.settings);
    player.settings.mods = vec![0; 6];
    load(&player.game, &mut player.settings, false);
    assert_eq!(player.settings.mods[4], 1);
}

#[test]
fn patch_texts_fit() {
    assert!(PATCH_LABEL.len() + 1 + PATCH_ACTION.len() <= LONGEST_TEXT);
    assert!(ALREADY_PATCHED.len() <= LONGEST_TEXT);
    for edition in &patch445::EDITIONS {
        assert!(font::SMALL.text_width(&patch_hint(edition)) <= WIDTH - 2.0 * MARGIN);
        for kind in ["CD", "game"] {
            assert!(format!("Found: {} {kind}, needs patch 445", edition.language).len() <= LONGEST_TEXT);
            assert!(format!("Found: patch 445 ({} {kind})", edition.language).len() <= LONGEST_TEXT);
        }
    }
    assert!(font::SMALL.text_width(patch445::DOWNLOAD) <= WIDTH - 2.0 * MARGIN);
}

/// Settings are saved and loaded with the hotkeys, one list for all tests: a player here waits
/// for a test that has changed it, and doesn't save that test's keys and load them later.
#[test]
fn a_player_waits_for_the_list_of_hotkeys() {
    let changed = hotkeys::list_lock();
    let (done, finished) = std::sync::mpsc::channel();
    let other = std::thread::spawn(move || {
        let mut player = Player::new();
        save(&player.game, &player.settings);
        player.next_launch();
        done.send(()).unwrap();
    });
    assert!(finished.recv_timeout(std::time::Duration::from_millis(300)).is_err(), "it didn't wait");
    drop(changed);
    other.join().unwrap();
    assert!(finished.recv().is_ok());
}
