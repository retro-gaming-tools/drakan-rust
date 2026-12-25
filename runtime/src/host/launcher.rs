//! A settings screen before the game starts: the game folder, how sharp 3D is,
//! window or fullscreen, the game's own switches, and the mods that can be
//! turned off, on tabs (Main, Graphics, Sound, Hotkeys, Advanced). It writes in the
//! shared host crate's bitmap fonts (`recomp_host::font`), works with the mouse, the keyboard
//! and a controller (LB and RB change tabs), and keeps the choices for next time.

use crate::host::patch445::{self, Base, Chosen, Edition, Installer};
use crate::host::video::{symbol, Event};
use crate::host::{disc, hotkeys};
use crate::loader::{self, Game, Settings};
use crate::sys;
use recomp_host::folder_names;
use recomp_host::font;
// The launcher's logical screen, the same in every runtime.
use recomp_host::screen::{HEIGHT, MARGIN, WIDTH};
use recomp_host::tabs::{self, Tab};
// Where settings and files go is the host crate's, the same code in every runtime.
pub(crate) use recomp_host::settings::{files_folder, program_folder, program_name, xdg_data_folder, xdg_on};
use recomp_host::settings::{settings_beside_program, settings_file, with_setting, OLD_SETTINGS_FILE, SETTINGS_HEADER, SETTINGS_OWNER, USER_SETTINGS_FILE, XDG_OFFERED};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::Mutex;

mod aio_saves;
mod message;
mod speakers;
pub use speakers::run as speaker_test;

type Pointer = *mut c_void;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_RESIZABLE: u64 = 0x20;
const LOGICAL_LETTERBOX: c_int = 2;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const ICON_SIZE: c_int = 64;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_DROP_FILE: u32 = 0x1000;
const KEY_RETURN: u32 = 13;
const KEY_ESCAPE: u32 = 27;
const KEY_SPACE: u32 = 32;
const KEY_RIGHT: u32 = 0x4000_004f;
const KEY_LEFT: u32 = 0x4000_0050;
const KEY_DOWN: u32 = 0x4000_0051;
const KEY_UP: u32 = 0x4000_0052;
const BUTTON_SOUTH: u8 = 0;
const BUTTON_EAST: u8 = 1;
const BUTTON_WEST: u8 = 2;
const KEY_BACKSPACE: u32 = 8;
const KEY_DELETE: u32 = 0x7f;
const BUTTON_START: u8 = 6;
const BUTTON_UP: u8 = 11;
const BUTTON_DOWN: u8 = 12;
const BUTTON_LEFT: u8 = 13;
const BUTTON_RIGHT: u8 = 14;

/// The screen is laid out at 320x240 (`recomp_host::screen`), and scaled up to the window.
/// How many characters of the usual font fit a row's line.
const LONGEST_TEXT: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / 8.0) as usize;
/// The window opens at the largest whole scale of 320x240 that fits the screen's usable area
/// with room for a title bar, up to this.
const WINDOW_SCALE: c_int = 4;
/// When the screen's size isn't known: 640x480, which fits a 1024x768 screen.
const FALLBACK_WINDOW_SCALE: c_int = 2;
/// Room for the window's title bar and frame, which the usable area doesn't take off.
const WINDOW_FRAME: c_int = 48;

/// The window's scale for a usable screen area of `usable` (width, height), if known.
fn window_scale(usable: Option<(c_int, c_int)>) -> c_int {
    match usable {
        Some((width, height)) if width > 0 && height > 0 => {
            let fits = (width / WIDTH as c_int).min((height - WINDOW_FRAME) / HEIGHT as c_int);
            fits.clamp(1, WINDOW_SCALE)
        }
        _ => FALLBACK_WINDOW_SCALE,
    }
}
/// How many characters of the small font (6 pixels wide) fit a line, such as the game folder's
/// path, which is written small so a long one fits on two lines.
const SMALL_LONGEST: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / 6.0) as usize;
/// The header line `TITLE - RUST - version` gets the window's width less 4
/// pixels at each side. The recompiler refuses a title too long for it even in
/// the small font (`HEADER_LONGEST` in its `main.rs`), so it's never cut off.
const HEADER_ROOM: f32 = WIDTH - 8.0;
/// The height of the header's text line, in the middle of the plaque.
const HEADER_MIDDLE: f32 = 16.0;

/// The font the header is written in: the usual one, or the small one when that doesn't fit.
fn header_font(title: &str, rest: &str) -> &'static font::Font {
    let characters = title.chars().count() + rest.chars().count();
    if characters as f32 * font::NORMAL.width <= HEADER_ROOM { &font::NORMAL } else { &font::SMALL }
}

/// What follows the title in the header: ` - RUST - version`, but ` - RUST` alone in the pictures
/// of the README (`snapshot`), so that a release doesn't make them stale (user, 2026-12-20).
fn header_rest(version: &str, picture: bool) -> String {
    if picture { " - RUST".to_string() } else { format!(" - RUST - {version}") }
}
const FRAME_MILLISECONDS: u32 = 16;
const FIRST_SCALE: u32 = 1;
const LAST_SCALE: u32 = 6;

pub enum Outcome {
    Start(Settings),
    Quit,
    /// SDL couldn't open a window, so the game goes on with what it had.
    Unavailable(Settings),
}

/// The launcher shows unless `--play` is given, or a run is scripted or headless.
pub fn wanted(arguments: &[String]) -> bool {
    let scripted = std::env::var("RECOMP_SCRIPT").is_ok_and(|script| !script.trim().is_empty());
    let play = arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--play"));
    !play && !scripted && std::env::var_os("RECOMP_HEADLESS").is_none()
}

/// Whether this start skips the launcher, as its "Skip launcher next time" row chose, and if so
/// fills `settings` with what was saved. The launcher still opens with `--launcher`, with Shift
/// held as the program starts, and when the saved game folder no longer checks out or still
/// needs the launcher (a disc image to unpack, a base game to install, a read-only folder).
pub fn skipped(game: &Game, arguments: &[String], settings: &mut Settings) -> bool {
    if arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--launcher")) {
        return false;
    }
    let gave_folder = arguments.iter().any(|argument| !argument.starts_with("--"));
    load(game, settings, gave_folder);
    if !settings.skip_launcher {
        return false;
    }
    if shift_held() {
        eprintln!("launcher: Shift held, showing it");
        return false;
    }
    let installer = Installer::new(game.title, game.version, arguments);
    let choice = Choice::of(game, &installer, &settings.folder);
    let path = std::path::Path::new(&settings.folder);
    if !choice.status.1 || choice.base.is_some() || disc::is_image(path) || !disc::is_writable(path) {
        eprintln!("launcher: skipping is on, but the game folder needs it ({})", choice.status.0);
        return false;
    }
    eprintln!("launcher: skipped, as chosen; --launcher or Shift at start brings it back");
    true
}

/// Whether a Shift key is held now, before any window of ours is open.
fn shift_held() -> bool {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
        }
        const VK_SHIFT: i32 = 0x10;
        unsafe { GetAsyncKeyState(VK_SHIFT) < 0 }
    }
    #[cfg(not(windows))]
    unsafe {
        // SDL knows the keyboard only for a window that has the focus, so on Linux this
        // finds Shift only where the system tells SDL at once; `--launcher` always works.
        let library = sys::open_sdl();
        if library.is_null() {
            return false;
        }
        let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
        if !init(INIT_VIDEO) {
            return false;
        }
        let pump: unsafe extern "C" fn() = symbol(library, "SDL_PumpEvents");
        let modifiers: unsafe extern "C" fn() -> u16 = symbol(library, "SDL_GetModState");
        pump();
        const SHIFT: u16 = 0x0003;
        modifiers() & SHIFT != 0
    }
}

/// Reads the hotkeys from the saved settings, for every start, the launcher's or not.
pub fn load_hotkeys(game: &Game) {
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            hotkeys::read_setting(key.trim(), value);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Picks a folder in a folder dialog. The folder itself is shown above the rows, as
    /// information.
    Folder,
    /// Picks a disc image, or the game folder by a file in it such as the program.
    File,
    /// Picks the patch 445 file, for a base game without it.
    Patch,
    /// Copies the saves the AiO patch made in `Documents` into the game's `Saves` folder.
    /// Offered only while there are some the game folder lacks (`Choice::saves`).
    AioSaves,
    Scale,
    /// Whether the graphics card or the processor draws Glide.
    Drawing,
    Display,
    Renderer,
    /// Whether each picture waits for the display's refresh. Off by default (user, 2026-12-11).
    Vsync,
    Language,
    Switch(usize),
    Mod(usize),
    /// Where settings, `recomp.log` and unpacked discs go: beside the program or in the XDG
    /// folders (Linux only).
    Files,
    /// Whether later starts go straight into the game. Offered once the game folder checks out.
    SkipLauncher,
    /// A key the port adds, on the Hotkeys tab: Enter waits for its new key.
    Hotkey(usize),
    /// Puts every hotkey back to its default.
    HotkeysReset,
    /// Plays a tone on each speaker in turn, then a noise going round (`speakers`), on the
    /// Sound tab.
    SpeakerTest,
    Start,
    Quit,
}

#[derive(Clone, Copy, PartialEq)]
enum Picked {
    Game,
    /// From the patch's row, so it's the patch or nothing.
    Patch,
}

/// Where what's chosen in SDL's dialogs arrives, from their callbacks.
static PICKED: Mutex<Option<(String, Picked)>> = Mutex::new(None);

unsafe fn keep_picked(list: *const *const c_char, what: Picked) {
    if list.is_null() || (*list).is_null() {
        return; // Cancelled, or the system has no folder dialog.
    }
    let path = CStr::from_ptr(*list).to_string_lossy().into_owned();
    *PICKED.lock().unwrap() = Some((path, what));
}

unsafe extern "C" fn folder_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    keep_picked(list, Picked::Game);
}

unsafe extern "C" fn patch_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    keep_picked(list, Picked::Patch);
}

/// The patch row's texts, which share its one line (a test checks they fit).
const PATCH_LABEL: &str = "Add patch 445";
const PATCH_ACTION: &str = "Choose file...";
const ALREADY_PATCHED: &str = "Patch 445 is already in this game";

/// The chosen place, as the launcher shows it.
struct Choice {
    status: (String, bool),
    /// The base game that stands behind it.
    base: Option<Base>,
    /// That base game's install, which is what starts.
    install: Option<std::path::PathBuf>,
    /// The status only says that the patch is needed, so it isn't an error.
    waiting: bool,
    /// Why it can't be used, in full, with the message page's title: what the patch's
    /// installer, or a failed unpack or copy, said. The folder row has only the status.
    problem: Option<(&'static str, String)>,
    /// The AiO patch's saves the game folder lacks, and the folder they would go to.
    saves: Option<(aio_saves::Offer, std::path::PathBuf)>,
}

impl Choice {
    fn of(game: &Game, installer: &Installer, folder: &str) -> Choice {
        let mut choice = Choice { status: folder_status(game, folder), base: None, install: None, waiting: false, problem: None, saves: None };
        if choice.status.1 {
            choice.find_saves(folder);
            return choice; // A game with patch 445.
        }
        match installer.examine(folder) {
            Chosen::Other => {}
            Chosen::Refused(problem) => {
                choice.problem = Some(("Game files", problem.to_string()));
                choice.status = (problem.short, false);
            }
            Chosen::Unpatched(base) => {
                let (language, kind) = (base.edition.language, base.kind());
                choice.install = installer.installed(base.edition);
                choice.status = match choice.install {
                    Some(_) => (format!("Found: patch 445 ({language} {kind})"), true),
                    None => (format!("Found: {language} {kind}, needs patch 445"), false),
                };
                choice.waiting = choice.install.is_none();
                choice.base = Some(base);
                choice.find_saves(folder);
            }
        }
        choice
    }

    /// Looks for saves of the AiO patch that a game that can start doesn't have yet. A game on
    /// a disc image, or anywhere that can't be written to, is copied before it starts, so the
    /// offer waits for that.
    fn find_saves(&mut self, folder: &str) {
        self.saves = None;
        if !self.status.1 {
            return;
        }
        let game = self.install.clone().unwrap_or_else(|| std::path::PathBuf::from(folder));
        if !game.is_dir() || !disc::is_writable(&game) {
            return;
        }
        // The machine-wide search runs on its own thread (`aio_saves::start_search`): until it
        // has ended there is nothing to offer, and `show` looks again when it has.
        let Some(sources) = aio_saves::found_sources() else { return };
        let target = aio_saves::saves_folder(&game);
        let found = aio_saves::offer(&sources, &target);
        if !found.copy.is_empty() {
            self.saves = Some((found, target));
        }
    }

    /// The language whose patch the launcher asks for, if it does.
    fn offer(&self) -> Option<&'static Edition> {
        self.base.as_ref().filter(|_| self.install.is_none()).map(|base| base.edition)
    }
}

/// Installs the picked patch for the chosen game. Returns whether it did. The
/// choice stays the player's image or folder: the install behind it starts.
fn add_patch(game: &Game, installer: &Installer, folder: &str, choice: &mut Choice, file: &str, progress: &mut dyn FnMut(u64, u64) -> bool) -> bool {
    let Some(base) = choice.base.as_ref().filter(|_| choice.install.is_none()) else {
        choice.status = if choice.status.1 { (ALREADY_PATCHED.to_string(), true) } else { (patch445::NO_BASE.to_string(), false) };
        choice.problem = (!choice.status.1).then(|| (PATCH_FAILED, patch445::NO_BASE.to_string()));
        return false;
    };
    let result = installer.read_patch(std::path::Path::new(file), base.edition).and_then(|patch| installer.install(base, &patch, progress));
    match result {
        Ok(_) => {
            *choice = Choice::of(game, installer, folder);
            true
        }
        Err(problem) => {
            choice.problem = Some((PATCH_FAILED, problem.to_string()));
            choice.status = (problem.short, false);
            choice.waiting = false;
            false
        }
    }
}

/// What the player picked or dropped, as the game's place: a disc image stays as it is, a
/// folder that holds only a disc image (a `.bin` and its `.cue`) stands for that image, and
/// any other file, such as the game's program, stands for the folder it's in.
fn game_place(game: &Game, installer: &Installer, picked: &str) -> String {
    let path = std::path::Path::new(picked);
    if path.is_dir() {
        if loader::check_files(game, picked).is_err() && !installer.is_base_folder(path) {
            if let Some(image) = disc::image_in(path).filter(|image| disc::Disc::open(image).is_ok()) {
                return image.display().to_string();
            }
        }
        return picked.to_string();
    }
    if disc::is_image(path) && disc::Disc::open(path).is_ok() {
        return picked.to_string();
    }
    // A disc's SETUP.EXE or cabinet stands for the disc.
    if let Some(disc) = patch445::disc_of_setup_file(path) {
        return disc.display().to_string();
    }
    path.parent().map_or(picked.to_string(), |folder| folder.display().to_string())
}

/// Unpacks a chosen disc image beside the program, showing how far it is, and returns the
/// game's folder there.
fn unpack_image(sdl: &Sdl, game: &Game, image: &str) -> Result<String, String> {
    loader::unpack_image(game, std::path::Path::new(image), &mut progress_screen(sdl, game, "Unpacking the disc"))
}

/// Copies a game folder that can't be written to, such as a disc with the whole game on
/// it, beside the program, showing how far it is.
fn copy_read_only(sdl: &Sdl, game: &Game, folder: &str) -> Result<String, String> {
    loader::copy_read_only(game, folder, &mut progress_screen(sdl, game, "Copying the game from the disc"))
}

fn progress_screen<'a>(sdl: &'a Sdl, game: &'a Game, doing: &'a str) -> impl FnMut(u64, u64) + 'a {
    let mut shown = u64::MAX;
    let mut event = Event([0; 128]);
    move |written, total| {
        let percent = written * 100 / total.max(1);
        if percent == shown {
            return;
        }
        shown = percent;
        // Reading the events keeps the system from calling the window frozen.
        while unsafe { (sdl.poll)(&mut event) } {}
        draw_progress(sdl, game, doing, percent, "");
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// A bar that shows how far something is, with a hint under it.
fn draw_progress(sdl: &Sdl, game: &Game, doing: &str, percent: u64, hint: &str) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    let text = format!("{doing}: {percent}%");
    sdl.write((WIDTH - font::NORMAL.text_width(&text)) / 2.0, HEIGHT / 2.0 - 22.0, &text, theme().text);
    let bar = [MARGIN, HEIGHT / 2.0 + 4.0, WIDTH - 2.0 * MARGIN, 10.0];
    sdl.rect(bar, theme().panel, true);
    sdl.rect([bar[0], bar[1], bar[2] * percent as f32 / 100.0, bar[3]], theme().border, true);
    sdl.write_small((WIDTH - font::SMALL.text_width(hint)) / 2.0, HEIGHT / 2.0 + 20.0, hint, theme().dim);
}

const INSTALLING: &str = "Installing patch 445";
const INSTALLING_HINT: &str = "Esc or B to stop";

/// What the player did while the patch was being installed.
#[derive(Clone, Copy, PartialEq)]
enum Waited {
    Through,
    Stopped,
    /// Closed the window, which quits.
    Closed,
}

/// Shows how far the install is, and reads the events, so that the player can
/// stop it and the system doesn't call the window frozen.
fn install_progress<'a>(sdl: &'a Sdl, game: &'a Game, waited: &'a mut Waited) -> impl FnMut(u64, u64) -> bool + 'a {
    let mut shown = u64::MAX;
    let mut polled = std::time::Instant::now();
    let mut event = Event([0; 128]);
    move |done, total| {
        let percent = done * 100 / total.max(1);
        if percent != shown || polled.elapsed().as_millis() >= 50 {
            polled = std::time::Instant::now();
            while unsafe { (sdl.poll)(&mut event) } {
                match event.u32_at(0) {
                    EVENT_QUIT => *waited = Waited::Closed,
                    EVENT_KEY_DOWN if event.u32_at(28) == KEY_ESCAPE => *waited = Waited::Stopped,
                    EVENT_GAMEPAD_BUTTON_DOWN if event.0[20] == BUTTON_EAST => *waited = Waited::Stopped,
                    _ => {}
                }
            }
            if percent != shown {
                shown = percent;
                draw_progress(sdl, game, INSTALLING, percent, INSTALLING_HINT);
                unsafe { (sdl.present)(sdl.renderer) };
            }
        }
        *waited == Waited::Through
    }
}

/// Where a dialog opens: the chosen folder, or the folder of the chosen file, if it's there,
/// else the program's folder. A folder that doesn't exist, such as the default `game`, makes
/// some dialogs fail to open.
fn dialog_start(chosen: &str) -> CString {
    let path = std::path::Path::new(chosen);
    let folder = if path.is_dir() { Some(path.to_path_buf()) } else if path.is_file() { path.parent().map(|p| p.to_path_buf()) } else { None };
    let start = match folder {
        Some(folder) => absolute(&folder.display().to_string()),
        None => program_folder().map(|p| p.display().to_string()).unwrap_or_default(),
    };
    let start = if start.ends_with(std::path::MAIN_SEPARATOR) { start } else { format!("{start}{}", std::path::MAIN_SEPARATOR) };
    CString::new(start).unwrap_or_default()
}

struct Sdl {
    window: Pointer,
    renderer: Pointer,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    clear: unsafe extern "C" fn(Pointer) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    outline: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    /// Fills many rectangles at once: how the bitmap fonts' letters are drawn.
    fill_rects: unsafe extern "C" fn(Pointer, *const [f32; 4], c_int) -> bool,
    present: unsafe extern "C" fn(Pointer) -> bool,
    poll: unsafe extern "C" fn(*mut Event) -> bool,
    convert: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    pick_folder: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_char, bool),
    pick_file: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_void, c_int, *const c_char, bool),
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    delay: unsafe extern "C" fn(u32),
    destroy_renderer: unsafe extern "C" fn(Pointer),
    destroy_window: unsafe extern "C" fn(Pointer),
    /// For the `launcher:NAME` script step: the drawn screen as a surface,
    /// turned into RGB.
    read_pixels: unsafe extern "C" fn(Pointer, *const c_void) -> Pointer,
    convert_surface: unsafe extern "C" fn(Pointer, u32) -> Pointer,
    destroy_surface: unsafe extern "C" fn(Pointer),
}

impl Sdl {
    fn open(game: &Game) -> Option<Sdl> {
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD);
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let title = CString::new(format!("{} - Rust - {} - Launcher", game.title, game.version)).unwrap();
            let primary: unsafe extern "C" fn() -> u32 = symbol(library, "SDL_GetPrimaryDisplay");
            let usable_bounds: unsafe extern "C" fn(u32, *mut [c_int; 4]) -> bool = symbol(library, "SDL_GetDisplayUsableBounds");
            let mut bounds = [0; 4];
            let usable = usable_bounds(primary(), &mut bounds).then_some((bounds[2], bounds[3]));
            let scale = window_scale(usable);
            let window = create_window(title.as_ptr(), WIDTH as c_int * scale, HEIGHT as c_int * scale, WINDOW_RESIZABLE);
            if window.is_null() {
                return None;
            }
            if game.icon.len() == (ICON_SIZE * ICON_SIZE * 4) as usize {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, game.icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let renderer = create_renderer(window, std::ptr::null());
            if renderer.is_null() {
                return None;
            }
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            set_logical(renderer, WIDTH as c_int, HEIGHT as c_int, LOGICAL_LETTERBOX);
            Some(Sdl {
                window,
                renderer,
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                clear: symbol(library, "SDL_RenderClear"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                outline: symbol(library, "SDL_RenderRect"),
                fill_rects: symbol(library, "SDL_RenderFillRects"),
                present: symbol(library, "SDL_RenderPresent"),
                poll: symbol(library, "SDL_PollEvent"),
                convert: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                pick_folder: symbol(library, "SDL_ShowOpenFolderDialog"),
                pick_file: symbol(library, "SDL_ShowOpenFileDialog"),
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                delay: symbol(library, "SDL_Delay"),
                destroy_renderer: symbol(library, "SDL_DestroyRenderer"),
                destroy_window: symbol(library, "SDL_DestroyWindow"),
                read_pixels: symbol(library, "SDL_RenderReadPixels"),
                convert_surface: symbol(library, "SDL_ConvertSurface"),
                destroy_surface: symbol(library, "SDL_DestroySurface"),
            })
        }
    }

    fn color(&self, (red, green, blue): (u8, u8, u8)) {
        unsafe { (self.set_color)(self.renderer, red, green, blue, 255) };
    }

    fn rect(&self, area: [f32; 4], colour: (u8, u8, u8), filled: bool) {
        self.color(colour);
        unsafe {
            if filled {
                (self.fill_rect)(self.renderer, area.as_ptr());
            } else {
                (self.outline)(self.renderer, area.as_ptr());
            }
        }
    }

    /// Draws `text` in `font`, its top left at (`x`, `y`): one filled rectangle for each run of
    /// lit pixels (`recomp_host::font`), which has Latin-1, so accents show.
    fn write_in(&self, font: &font::Font, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        let fill = |rectangles: &[[f32; 4]], colour: (u8, u8, u8)| {
            if !rectangles.is_empty() {
                self.color(colour);
                unsafe { (self.fill_rects)(self.renderer, rectangles.as_ptr(), rectangles.len() as c_int) };
            }
        };
        if theme().style == Style::Ornate {
            // A dark shadow below and right of the letters, so light text reads
            // on every button and on the stone (user, 2026-11-30, as FAKK 2's).
            fill(&font.rectangles(x + 1.0, y + 1.0, text), (0, 0, 0));
        }
        fill(&font.rectangles(x, y, text), colour);
    }

    /// Writes in the usual font, 8 by 16: the title and the Start and Quit buttons.
    fn write(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::NORMAL, x, y, text, colour);
    }

    /// Writes in the small font, 6 by 12.
    fn write_small(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::SMALL, x, y, text, colour);
    }

    /// A line of the folder's state, in the small font; of one longer than fits, its end.
    fn write_whole(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_small(x, y, &shorten_to(text, SMALL_LONGEST), colour);
    }

    /// A row's text, which is smaller than the title's and the buttons'.
    fn write_row(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::ROW, x, y, text, colour);
    }

    /// A row's value, against its right edge.
    fn write_right(&self, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_row(WIDTH - MARGIN - 4.0 - font::ROW.text_width(text), y, text, colour);
    }

    fn close(self) {
        unsafe {
            (self.destroy_renderer)(self.renderer);
            (self.destroy_window)(self.window);
        }
    }
}


/// How the launcher looks, from the game's `launcherTheme` (port.json): every
/// port gets one in the look of its game, drawn here in code, with no art of
/// the game's. `style=plain` is flat panels; `style=metal` is riveted metal
/// plates with bevelled edges and a striped header, for games with metal
/// menus such as Z; `style=leather` is dark crackled leather in a bevelled
/// metal frame, the title on a metal plaque and the rows as rimmed buttons
/// with a light at their left, lit on the chosen one, as in Incubation's
/// menus; `style=ornate` is mottled bronze stone in a bevelled gold frame
/// with corner studs and a blue gem at each side, the title on a gold-rimmed
/// plaque with pointed ends and the rows as gold-rimmed buttons with a
/// pointed tip at their right, as Drakan's menus. Colours are six hex digits: `background`, `panel`, `selected`,
/// `border` (also the accent: the header stripes, the frame and the chosen
/// row's rim), `text`, `value`, `good` (also the lit light), `bad`, `dim` and
/// `warning` (the warning lines at the bottom; yellow unless set).
#[derive(Clone, Copy)]
pub struct Theme {
    pub style: Style,
    pub background: (u8, u8, u8),
    pub panel: (u8, u8, u8),
    pub selected: (u8, u8, u8),
    pub border: (u8, u8, u8),
    pub text: (u8, u8, u8),
    pub value: (u8, u8, u8),
    pub good: (u8, u8, u8),
    pub bad: (u8, u8, u8),
    pub dim: (u8, u8, u8),
    /// The warning lines at the bottom, such as files there twice.
    pub warning: (u8, u8, u8),
}

/// The launcher's drawing styles (see `Theme`).
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Plain,
    Metal,
    Leather,
    Ornate,
}

impl Theme {
    const PLAIN: Theme = Theme {
        style: Style::Plain,
        background: (14, 18, 16),
        panel: (26, 34, 30),
        selected: (46, 92, 64),
        border: (90, 150, 110),
        text: (225, 230, 220),
        value: (235, 205, 110),
        good: (110, 225, 120),
        bad: (245, 105, 90),
        dim: (120, 130, 125),
        warning: (240, 200, 70),
    };

    /// `name=value` pairs split by `;`; what's missing keeps the plain look.
    pub fn parse(text: &str) -> Theme {
        let mut theme = Theme::PLAIN;
        for pair in text.split(';') {
            let Some((name, value)) = pair.split_once('=') else { continue };
            let value = value.trim().trim_start_matches('#');
            let colour = (value.len() == 6)
                .then(|| u32::from_str_radix(value, 16).ok())
                .flatten()
                .map(|rgb| ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
            match (name.trim(), colour) {
                ("style", _) => {
                    theme.style = match value.to_ascii_lowercase().as_str() {
                        "metal" => Style::Metal,
                        "leather" => Style::Leather,
                        "ornate" => Style::Ornate,
                        _ => Style::Plain,
                    }
                }
                ("background", Some(c)) => theme.background = c,
                ("panel", Some(c)) => theme.panel = c,
                ("selected", Some(c)) => theme.selected = c,
                ("border", Some(c)) => theme.border = c,
                ("text", Some(c)) => theme.text = c,
                ("value", Some(c)) => theme.value = c,
                ("good", Some(c)) => theme.good = c,
                ("bad", Some(c)) => theme.bad = c,
                ("dim", Some(c)) => theme.dim = c,
                ("warning", Some(c)) => theme.warning = c,
                _ => {}
            }
        }
        theme
    }
}

static THEME: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();

/// The game's theme, set when the launcher opens.
fn theme() -> Theme {
    *THEME.get().unwrap_or(&Theme::PLAIN)
}

/// A colour made lighter (`by` > 0) or darker, for bevelled edges.
fn shade((red, green, blue): (u8, u8, u8), by: i32) -> (u8, u8, u8) {
    let step = |c: u8| (c as i32 + by).clamp(0, 255) as u8;
    (step(red), step(green), step(blue))
}

impl Sdl {
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, colour: (u8, u8, u8)) {
        self.rect([x1.min(x2), y1.min(y2), (x2 - x1).abs() + 1.0, (y2 - y1).abs() + 1.0], colour, true);
    }

    /// A rivet: a bright dot with a shadow, at its top left.
    fn rivet(&self, x: f32, y: f32) {
        let base = theme().panel;
        self.rect([x + 1.0, y + 1.0, 2.0, 2.0], shade(base, -40), true);
        self.rect([x, y, 2.0, 2.0], shade(base, 70), true);
    }

    /// The screen behind everything: flat, or metal plates with seams and rivets.
    fn background(&self) {
        let theme = theme();
        self.rect([0.0, 0.0, WIDTH, HEIGHT], theme.background, true);
        if theme.style == Style::Leather {
            self.leather();
            return;
        }
        if theme.style == Style::Ornate {
            self.ornate();
            return;
        }
        if theme.style != Style::Metal {
            return;
        }
        // Plates 80 pixels square, their seams a dark line over a light one.
        let mut y = 0.0;
        while y < HEIGHT {
            self.line(0.0, y, WIDTH, y, shade(theme.background, -12));
            self.line(0.0, y + 1.0, WIDTH, y + 1.0, shade(theme.background, 14));
            y += 80.0;
        }
        let mut x = 0.0;
        while x < WIDTH {
            self.line(x, 0.0, x, HEIGHT, shade(theme.background, -12));
            self.line(x + 1.0, 0.0, x + 1.0, HEIGHT, shade(theme.background, 14));
            x += 80.0;
        }
    }

    /// Dark crackled leather in a bevelled metal frame with rivets, as behind
    /// Incubation's menus. The cracks are short dark lines with a lighter edge
    /// beside them, from a fixed sequence, so every frame looks the same.
    fn leather(&self) {
        let theme = theme();
        let mut seed: u32 = 0x1234_5678;
        let mut next = |range: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) % range.max(1)
        };
        for _ in 0..1500 {
            let (mut x, mut y) = (next(WIDTH as u32) as f32, next(HEIGHT as u32) as f32);
            // A crack wanders a few pixels in one general direction.
            let (dx, dy) = ([-1.0, 1.0][next(2) as usize], [-1.0, 0.0, 1.0][next(3) as usize]);
            for _ in 0..(3 + next(7)) {
                self.rect([x, y, 1.0, 1.0], shade(theme.background, -14), true);
                self.rect([x, y + 1.0, 1.0, 1.0], shade(theme.background, 11), true);
                x += dx;
                y += if next(3) == 0 { dy } else { 0.0 };
            }
        }
        // The frame: four bevelled metal bars, lit at the top and left.
        const FRAME: f32 = 6.0;
        let metal = shade(theme.border, -75);
        for bar in [[0.0, 0.0, WIDTH, FRAME], [0.0, HEIGHT - FRAME, WIDTH, FRAME], [0.0, 0.0, FRAME, HEIGHT], [WIDTH - FRAME, 0.0, FRAME, HEIGHT]] {
            self.rect(bar, metal, true);
        }
        self.line(0.0, 0.0, WIDTH - 1.0, 0.0, shade(metal, 50));
        self.line(0.0, 0.0, 0.0, HEIGHT - 1.0, shade(metal, 35));
        self.line(FRAME, HEIGHT - FRAME, WIDTH - FRAME, HEIGHT - FRAME, shade(metal, 35));
        self.line(WIDTH - FRAME, FRAME, WIDTH - FRAME, HEIGHT - FRAME, shade(metal, 35));
        self.line(0.0, HEIGHT - 1.0, WIDTH - 1.0, HEIGHT - 1.0, shade(metal, -40));
        self.line(WIDTH - 1.0, 0.0, WIDTH - 1.0, HEIGHT - 1.0, shade(metal, -40));
        self.line(FRAME - 1.0, FRAME - 1.0, WIDTH - FRAME, FRAME - 1.0, shade(metal, -45));
        self.line(FRAME - 1.0, FRAME - 1.0, FRAME - 1.0, HEIGHT - FRAME, shade(metal, -45));
        for (x, y) in [(2.0, 2.0), (WIDTH - 4.0, 2.0), (2.0, HEIGHT - 4.0), (WIDTH - 4.0, HEIGHT - 4.0), (WIDTH / 2.0 - 1.0, HEIGHT - 4.0), (2.0, HEIGHT / 2.0), (WIDTH - 4.0, HEIGHT / 2.0)] {
            self.rect([x + 1.0, y + 1.0, 2.0, 2.0], shade(metal, -50), true);
            self.rect([x, y, 2.0, 2.0], shade(metal, 70), true);
        }
    }

    /// A filled disc, drawn as one line per pixel row.
    fn disc(&self, cx: f32, cy: f32, radius: f32, colour: (u8, u8, u8)) {
        let mut dy = -radius;
        while dy <= radius {
            let half = (radius * radius - dy * dy).max(0.0).sqrt().round();
            self.rect([cx - half, cy + dy, 2.0 * half + 1.0, 1.0], colour, true);
            dy += 1.0;
        }
    }

    /// A plain dark bronze in a gold frame, as behind Drakan's menus but with
    /// no stone texture, so the text reads easily (user, 2026-11-30): a
    /// bevelled gold bar round the edge with a stud at each corner, and a
    /// blue gem in a gold setting halfway down each side.
    fn ornate(&self) {
        let theme = theme();
        // Darker towards the edges, as the lit middle of the game's panels.
        for step in 0..6 {
            let inset = step as f32 * 2.0;
            self.rect([inset, inset, WIDTH - 2.0 * inset, HEIGHT - 2.0 * inset], shade(theme.background, -24 + step * 4), false);
        }
        // The gold frame: an outer bar lit at the top and left, a dark gap,
        // and a thin inner gold line.
        let gold = theme.border;
        const BAR: f32 = 4.0;
        for bar in [[0.0, 0.0, WIDTH, BAR], [0.0, HEIGHT - BAR, WIDTH, BAR], [0.0, 0.0, BAR, HEIGHT], [WIDTH - BAR, 0.0, BAR, HEIGHT]] {
            self.rect(bar, shade(gold, -40), true);
        }
        self.line(0.0, 0.0, WIDTH - 1.0, 0.0, shade(gold, 40));
        self.line(0.0, 0.0, 0.0, HEIGHT - 1.0, shade(gold, 25));
        self.line(1.0, 1.0, WIDTH - 2.0, 1.0, gold);
        self.line(1.0, 1.0, 1.0, HEIGHT - 2.0, gold);
        self.line(0.0, HEIGHT - 1.0, WIDTH - 1.0, HEIGHT - 1.0, shade(gold, -90));
        self.line(WIDTH - 1.0, 0.0, WIDTH - 1.0, HEIGHT - 1.0, shade(gold, -90));
        self.rect([BAR, BAR, WIDTH - 2.0 * BAR, HEIGHT - 2.0 * BAR], shade(theme.background, -30), false);
        self.rect([BAR + 2.0, BAR + 2.0, WIDTH - 2.0 * BAR - 4.0, HEIGHT - 2.0 * BAR - 4.0], shade(gold, -55), false);
        // Corner studs: a gold boss with a bright point, over a small diamond.
        for (x, y) in [(5.0, 5.0), (WIDTH - 6.0, 5.0), (5.0, HEIGHT - 6.0), (WIDTH - 6.0, HEIGHT - 6.0)] {
            for d in 0..5 {
                let d = d as f32;
                self.rect([x - 4.0 + d, y - d, 1.0, 2.0 * d + 1.0], shade(gold, -50), true);
                self.rect([x + 4.0 - d, y - d, 1.0, 2.0 * d + 1.0], shade(gold, -50), true);
            }
            self.disc(x, y, 2.0, gold);
            self.rect([x - 1.0, y - 1.0, 1.0, 1.0], shade(gold, 70), true);
        }
        // The gems at the sides: a dark blue stone in a gold ring, lit at the top left.
        for x in [5.0, WIDTH - 6.0] {
            let y = HEIGHT / 2.0;
            self.disc(x, y, 5.0, shade(gold, -60));
            self.disc(x, y, 4.0, gold);
            self.disc(x, y, 3.0, theme.panel);
            self.disc(x, y + 1.0, 1.0, shade(theme.panel, -25));
            self.rect([x - 2.0, y - 2.0, 1.0, 1.0], shade(theme.panel, 110), true);
        }
    }

    /// A band from `x` to `x + w` whose ends come to a point `h / 2` beyond
    /// them, filled with `fill` and edged with `rim`, row by row.
    fn pointed(&self, x: f32, y: f32, w: f32, h: f32, fill: (u8, u8, u8), rim: (u8, u8, u8)) {
        let middle = (h - 1.0) / 2.0;
        for row in 0..h as i32 {
            let reach = (middle - (row as f32 - middle).abs()).floor();
            let (left, right) = (x - reach, x + w - 1.0 + reach);
            self.rect([left, y + row as f32, right - left + 1.0, 1.0], fill, true);
            self.rect([left, y + row as f32, 1.0, 1.0], rim, true);
            self.rect([right, y + row as f32, 1.0, 1.0], rim, true);
        }
    }

    /// A row's light, left of it in the margin: lit on the chosen row, as the
    /// lights on Incubation's menu buttons.
    fn light(&self, x: f32, y: f32, lit: bool) {
        let theme = theme();
        let colour = if lit { theme.good } else { shade(theme.good, -130) };
        // A round light in a dark metal socket, 4 pixels across.
        self.rect([x, y - 1.0, 4.0, 6.0], shade(theme.border, -95), true);
        self.rect([x - 1.0, y, 6.0, 4.0], shade(theme.border, -95), true);
        self.rect([x + 1.0, y, 2.0, 4.0], colour, true);
        self.rect([x, y + 1.0, 4.0, 2.0], colour, true);
        if lit {
            self.rect([x + 1.0, y + 1.0, 1.0, 1.0], shade(colour, 90), true);
        }
    }

    /// The title's band at the top: plain text, or a metal bar with hazard
    /// stripes at both ends and the accent along its bottom.
    /// The line reads `TITLE - RUST - version` in every port.
    fn header(&self, title: &str, version: &str) {
        let theme = theme();
        let rest = header_rest(version, TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed));
        let header_font = header_font(title, &rest);
        let width = header_font.text_width(title) + header_font.text_width(&rest);
        let left = (WIDTH - width) / 2.0;
        if theme.style == Style::Leather {
            // A dark metal plaque just wider than the title, as "Main Menu" sits on.
            let plaque = [(left - 10.0).max(8.0), 8.0, (width + 20.0).min(WIDTH - 16.0), 20.0];
            self.plate(plaque, shade(theme.panel, -6));
            self.rect([plaque[0] - 1.0, plaque[1] - 1.0, plaque[2] + 2.0, plaque[3] + 2.0], shade(theme.border, -20), false);
        }
        if theme.style == Style::Ornate {
            // A dark bronze plaque in a gold rim, its ends pointed, as the
            // arched plate "Options" sits on.
            let (x, w) = ((left - 12.0).max(14.0), (width + 24.0).min(WIDTH - 28.0));
            let (y, h) = (6.0, 20.0);
            let plaque = shade(theme.background, 14);
            self.pointed(x, y, w, h, plaque, theme.border);
            self.line(x, y, x + w - 1.0, y, shade(theme.border, 40));
            self.line(x, y + 1.0, x + w - 1.0, y + 1.0, shade(theme.border, -30));
            self.line(x, y + h - 1.0, x + w - 1.0, y + h - 1.0, shade(theme.border, -50));
            self.line(x, y + h - 2.0, x + w - 1.0, y + h - 2.0, theme.border);
        }
        if theme.style == Style::Metal {
            let bar = [0.0, 4.0, WIDTH, 22.0];
            self.plate(bar, theme.panel);
            self.line(0.0, 25.0, WIDTH, 25.0, theme.border);
            // Diagonal stripes in the accent colour, up to 30 pixels at each
            // end, shorter when a long title needs the room.
            let reach = (left - 6.0).clamp(0.0, 30.0);
            for (left, right) in [(2.0f32, 2.0 + reach), (WIDTH - 2.0 - reach, WIDTH - 2.0)] {
                let mut x = left;
                while x < right {
                    for step in 0..18 {
                        let (px, py) = (x + step as f32 * 0.5, 23.0 - step as f32);
                        if px < right {
                            self.rect([px, py, 3.0, 1.0], theme.border, true);
                        }
                    }
                    x += 8.0;
                }
            }
        }
        // Centred on the line the plaques share, whichever size.
        let top = HEADER_MIDDLE - header_font.height / 2.0;
        self.write_in(header_font, left, top, title, theme.value);
        self.write_in(header_font, left + header_font.text_width(title), top, &rest, theme.dim);
    }

    /// A raised metal plate: lit at the top and left, shadowed at the other
    /// sides, with a rivet in each corner when it's tall enough.
    fn plate(&self, [x, y, w, h]: [f32; 4], colour: (u8, u8, u8)) {
        self.rect([x, y, w, h], colour, true);
        self.line(x, y, x + w - 1.0, y, shade(colour, 45));
        self.line(x, y, x, y + h - 1.0, shade(colour, 30));
        self.line(x, y + h - 1.0, x + w - 1.0, y + h - 1.0, shade(colour, -35));
        self.line(x + w - 1.0, y, x + w - 1.0, y + h - 1.0, shade(colour, -35));
        // Rows are too low for rivets beside their text.
        if h >= 20.0 {
            for (rx, ry) in [(x + 3.0, y + 3.0), (x + w - 5.0, y + 3.0), (x + 3.0, y + h - 5.0), (x + w - 5.0, y + h - 5.0)] {
                self.rivet(rx, ry);
            }
        }
    }

    /// A row's panel, the chosen one in the chosen colour and framed.
    fn panel(&self, area: [f32; 4], chosen: bool) {
        let theme = theme();
        let colour = if chosen { theme.selected } else { theme.panel };
        if theme.style == Style::Leather {
            // A dark button with a metal rim, lit at the top, and a light at its left.
            let [x, y, w, h] = area;
            self.rect(area, colour, true);
            let rim = if chosen { theme.border } else { shade(theme.border, -60) };
            self.rect(area, rim, false);
            self.line(x + 1.0, y + 1.0, x + w - 2.0, y + 1.0, shade(colour, 22));
            self.line(x + 1.0, y + h - 2.0, x + w - 2.0, y + h - 2.0, shade(colour, -14));
            // Rounded ends: the corner pixels show the leather behind.
            for (cx, cy) in [(x, y), (x + w - 1.0, y), (x, y + h - 1.0), (x + w - 1.0, y + h - 1.0)] {
                self.rect([cx, cy, 1.0, 1.0], theme.background, true);
            }
            self.light(x - 7.0, y + (h - 4.0) / 2.0, chosen);
            return;
        }
        if theme.style == Style::Ornate {
            // A glossy button in a gold rim, its corners cut, as the game's
            // blue buttons (the chosen one green, as the game's chosen tab).
            let [x, y, w, h] = area;
            let rim = if chosen { shade(theme.border, 30) } else { shade(theme.border, -45) };
            self.rect([x + 2.0, y, w - 4.0, h], rim, true);
            self.rect([x + 1.0, y + 1.0, w - 2.0, h - 2.0], rim, true);
            self.rect([x, y + 2.0, w, h - 4.0], rim, true);
            self.rect([x + 2.0, y + 1.0, w - 4.0, h - 2.0], colour, true);
            self.rect([x + 1.0, y + 2.0, w - 2.0, h - 4.0], colour, true);
            // Gloss along the top half, shadow along the bottom.
            self.rect([x + 3.0, y + 2.0, w - 6.0, ((h - 4.0) / 2.0).floor()], shade(colour, 14), true);
            self.line(x + 3.0, y + 2.0, x + w - 4.0, y + 2.0, shade(colour, 40));
            self.line(x + 3.0, y + h - 3.0, x + w - 4.0, y + h - 3.0, shade(colour, -18));
            return;
        }
        if theme.style == Style::Metal {
            self.plate(area, colour);
            if chosen {
                self.rect([area[0] - 1.0, area[1] - 1.0, area[2] + 2.0, area[3] + 2.0], theme.border, false);
            }
        } else {
            self.rect(area, colour, true);
            if chosen {
                self.rect(area, theme.border, false);
            }
        }
    }
}

/// The folder's state, in a line short enough for the screen.
fn folder_status(game: &Game, folder: &str) -> (String, bool) {
    if disc::is_image(std::path::Path::new(folder)) {
        return match loader::check_image(game, std::path::Path::new(folder)) {
            Ok(_) => match loader::version_in(game, folder) {
                Some(name) => (format!("Found: {name}, disc image"), true),
                None => ("Disc image found, unpacked at start".to_string(), true),
            },
            Err(problem) => {
                note(&format!("the disc image can't be used: {problem}"));
                (message::IMAGE_PROBLEM.to_string(), false)
            }
        };
    }
    match loader::check_files(game, folder) {
        Ok(()) => {
            let disc = if disc::is_writable(std::path::Path::new(folder)) { "" } else { ", on disc" };
            match loader::version_in(game, folder) {
                Some(name) => (format!("Found: {name}{disc}"), true),
                None if disc.is_empty() => ("Game files found".to_string(), true),
                None => ("Game found on disc, copied at start".to_string(), true),
            }
        }
        Err(text) => {
            let problem = text.lines().find(|line| line.starts_with("Missing") || line.starts_with("From a different")).unwrap_or("Game files not found");
            // A long list doesn't fit, and names a wrong folder better than any file does.
            let files = problem.split_once(": ").map_or(0, |(_, list)| list.split(", ").count());
            let short = match problem {
                _ if files <= 2 && problem.len() <= LONGEST_TEXT => problem,
                _ if problem.starts_with("Missing") => "Game files are missing",
                _ => "Game files are from a different version",
            };
            (short.to_string(), false)
        }
    }
}

/// A step of the launcher in the log.
fn note(text: &str) {
    eprintln!("launcher: {text}");
}

/// What the message page (`message.rs`) takes from this launcher's look: the colours of a
/// problem's title, of its text and of the hint under it,
fn message_colours() -> ((u8, u8, u8), (u8, u8, u8), (u8, u8, u8)) {
    (theme().bad, theme().text, theme().dim)
}

/// the screen behind it,
fn message_backdrop(sdl: &Sdl, game: &Game) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
}

/// and its panel and buttons.
fn message_panel(sdl: &Sdl, area: [f32; 4], chosen: bool) {
    sdl.panel(area, chosen);
}

/// Remembers a file or folder dropped onto the window.
fn take_drop(event: &Event) {
    let pointer = usize::from_le_bytes(event.0[40..48].try_into().unwrap()) as *const c_char;
    if !pointer.is_null() {
        let dropped = unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
        *PICKED.lock().unwrap() = Some((dropped, Picked::Game));
    }
}

/// The page's title when adding the patch failed.
const PATCH_FAILED: &str = "Adding patch 445";

/// What there is to say about game files that can't be used, with the message page's title:
/// the folder row's one line only sums it up. Nothing when they can be used.
fn problem_text(game: &Game, folder: &str, choice: &Choice) -> Option<(&'static str, String)> {
    if choice.status.1 {
        return None;
    }
    if let Some(problem) = &choice.problem {
        return Some(problem.clone());
    }
    if let Some(edition) = choice.offer() {
        let text = format!("{}\n\nAdd it with the row \"{PATCH_LABEL}\", or drop it on this window: {}, from\n{}", choice.status.0, edition.zip, patch445::DOWNLOAD);
        return Some(("Game files", text));
    }
    let files = loader::check_files(game, folder).err()?;
    let path = std::path::Path::new(folder);
    if disc::is_image(path) {
        return loader::check_image(game, path).err().map(|problem| ("Game files", format!("{folder}\n\n{problem}")));
    }
    Some(("Game files", files))
}

/// Counts names in the game folder that another name in the same folder matches when case is
/// ignored. Windows can't hold both, so copying a patch over the game there replaces the old file,
/// but on Linux both stay, such as a translation's speech beside the original's, and the game
/// gets either one.
fn case_duplicates(folder: &str) -> usize {
    let mut count = 0;
    let mut folders = vec![std::path::PathBuf::from(folder)];
    while let Some(path) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(entry.path());
            }
            names.push(entry.file_name().to_string_lossy().to_lowercase());
        }
        names.sort();
        let all = names.len();
        names.dedup();
        if names.len() < all {
            eprintln!("launcher: {} has names that differ only in case", path.display());
        }
        count += all - names.len();
    }
    count
}

/// A warning about the folder or disc image, in two short lines: a release nobody tried, or
/// else files of a patch beside the ones it was meant to replace.
fn folder_warning(game: &Game, folder: &str) -> Option<[String; 2]> {
    if loader::untested_in(game, folder) {
        return Some(["Untested release: it may not work".to_string(), "Please report how it goes on GitHub".to_string()]);
    }
    match case_duplicates(folder) {
        0 => None,
        1 => Some(["Warning: 1 file is there twice".to_string(), "Patch not copied over the old one?".to_string()]),
        count => Some([format!("Warning: {count} files are there twice"), "Patch not copied over the old ones?".to_string()]),
    }
}

/// A message broken into lines of at most `width` characters: at spaces, and a longer word,
/// such as a path, after its last separator that fits.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line: Vec<char> = Vec::new();
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            if !line.is_empty() && line.len() + 1 + word.len() > width {
                lines.push(line.iter().collect());
                line.clear();
            }
            while word.len() > width {
                let cut = word[..width].iter().rposition(|c| matches!(c, '/' | '\\')).map_or(width, |at| at + 1);
                lines.push(word[..cut].iter().collect());
                word.drain(..cut);
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.extend(word);
        }
        lines.push(line.iter().collect());
    }
    lines
}

/// Why SDL couldn't do what was asked.
fn sdl_error() -> String {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return "SDL3 couldn't be loaded".to_string();
        }
        let error: unsafe extern "C" fn() -> *const c_char = symbol(library, "SDL_GetError");
        CStr::from_ptr(error()).to_string_lossy().into_owned()
    }
}

/// The end of a text, at most `longest` characters, with "..." for the rest.
fn shorten_to(text: &str, longest: usize) -> String {
    let count = text.chars().count();
    if count <= longest {
        return text.to_string();
    }
    let tail: String = text.chars().skip(count - (longest - 3)).collect();
    format!("...{tail}")
}

/// A path in two lines of the small font, broken after a separator. A path too long even for
/// that loses its start, which is the least telling part.
fn path_lines(path: &str) -> [String; 2] {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= SMALL_LONGEST {
        return [path.to_string(), String::new()];
    }
    let chars = if chars.len() > 2 * SMALL_LONGEST {
        let mut short: Vec<char> = "...".chars().collect();
        short.extend(&chars[chars.len() - (2 * SMALL_LONGEST - 3)..]);
        short
    } else {
        chars
    };
    // The second line takes at most a line's worth; the break goes after the last separator
    // that leaves the first line short enough.
    let earliest = chars.len().saturating_sub(SMALL_LONGEST);
    let split = (earliest..=SMALL_LONGEST.min(chars.len())).rev().find(|&at| at > 0 && matches!(chars[at - 1], '/' | '\\')).unwrap_or(SMALL_LONGEST.min(chars.len()));
    [chars[..split].iter().collect(), chars[split..].iter().collect()]
}

fn absolute(folder: &str) -> String {
    let full = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    // Windows gives the long-path form, which nobody types.
    full.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(full)
}

/// Where settings and files go is the host crate's (`recomp_host::settings`); these two only
/// log what it says. Called once at the start, before anything is written.
pub(crate) fn choose_folders(game: &Game, arguments: &[String]) {
    if let Err(problem) = recomp_host::settings::choose_folders(game.title, arguments) {
        note(&problem);
    }
}

/// Switches between the XDG folders and the program's (see `recomp_host::settings::set_xdg`).
fn set_xdg(game: &Game, on: bool) {
    if let Err(problem) = recomp_host::settings::set_xdg(game.title, on) {
        note(&problem);
    }
}

/// The saved settings beside the program (or in the XDG settings folder): the program's own
/// file, else the `settings.ini` of earlier builds when it's the launcher's and this game's.
fn read_beside_program(game: &Game) -> Option<String> {
    let path = settings_beside_program()?;
    std::fs::read_to_string(&path).ok().or_else(|| {
        let old = std::fs::read_to_string(path.with_file_name(OLD_SETTINGS_FILE)).ok()?;
        // Every port's launcher wrote that name with that first line. The XDG folder is
        // this game's own; beside the program, the game folder it names tells whose it is.
        let ours = |folder: &str| xdg_on() || folder_status(game, folder).1;
        (old.starts_with(SETTINGS_HEADER) && names_folder(&old, ours)).then_some(old)
    })
}

/// Whether saved settings name a game folder that `ours` takes.
fn names_folder(settings: &str, ours: impl Fn(&str) -> bool) -> bool {
    let folder = settings.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim() == "folder");
    folder.is_some_and(|(_, value)| !value.trim().is_empty() && ours(&saved_folder(value.trim())))
}

/// The game's place as a saved `folder=` means it. Earlier releases, such as Incubation's,
/// wrote the same key, always a folder: a file there means the folder it's in.
fn saved_folder(value: &str) -> String {
    let path = std::path::Path::new(value);
    match path.parent() {
        Some(parent) if path.is_file() && !disc::is_image(path) => parent.display().to_string(),
        _ => value.to_string(),
    }
}

/// SDL's settings folder for the game, used when the program's folder can't be written, and
/// where earlier builds kept their settings.
fn settings_path(game: &Game) -> Option<std::path::PathBuf> {
    settings_path_for(game.title)
}

fn settings_path_for(title: &str) -> Option<std::path::PathBuf> {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return None;
        }
        let pref_path: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char = symbol(library, "SDL_GetPrefPath");
        let (owner, name) = (CString::new(SETTINGS_OWNER).unwrap(), CString::new(folder_names::without_marks(title)).unwrap_or_default());
        let folder = pref_path(owner.as_ptr(), name.as_ptr());
        if folder.is_null() {
            return None;
        }
        let path = std::path::PathBuf::from(CStr::from_ptr(folder).to_string_lossy().into_owned()).join(USER_SETTINGS_FILE);
        Some(folder_names::settings_file_in_use(path, title))
    }
}

/// The folder those settings are in.
pub(crate) fn settings_folder(title: &str) -> Option<std::path::PathBuf> {
    Some(settings_path_for(title)?.parent()?.to_path_buf())
}

/// Fills in what the last run chose, where the command line didn't say.
fn load(game: &Game, settings: &mut Settings, arguments_gave_folder: bool) {
    let arguments_gave_renderer = std::env::args().any(|argument| argument.starts_with("--renderer="));
    let arguments_gave_language = std::env::args().any(|argument| argument.starts_with("--language="));
    let arguments_gave_vsync = std::env::args().any(|argument| argument.starts_with("--vsync="));
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "folder" if !arguments_gave_folder && !value.trim().is_empty() => settings.folder = saved_folder(value.trim()),
            "scale" => settings.scale = value.trim().parse().unwrap_or(settings.scale).clamp(FIRST_SCALE, LAST_SCALE),
            "fullscreen" => settings.fullscreen = value.trim() == "1",
            "vsync" if !arguments_gave_vsync => settings.vsync = value.trim() != "0",
            "skip_launcher" => settings.skip_launcher = value.trim() == "1",
            name if hotkeys::read_setting(name, value) => {}
            "drawing" if !std::env::args().any(|argument| argument.starts_with("--drawing=")) => settings.processor = value.trim() == "processor",
            "renderer" if !arguments_gave_renderer => settings.renderer = loader::find_choice(game.renderers, value.trim()).unwrap_or(settings.renderer),
            "language" if !arguments_gave_language => settings.language = loader::find_choice(game.languages, value.trim()).unwrap_or(settings.language),
            name => {
                if let Some(index) = game.switches.iter().position(|(switch, _, _)| *switch == name) {
                    settings.switches[index] = value.trim() == "1";
                }
                // `mod.FILE=N` is the value's index; an On/Off row's 0 and 1
                // read as before.
                let file = name.strip_prefix("mod.").unwrap_or_default();
                let arguments: Vec<String> = std::env::args().collect();
                if let Some(index) = game.mods.iter().position(|row| row.file == file) {
                    let row = &game.mods[index];
                    if loader::mod_from_arguments(row, &arguments).is_none() {
                        settings.mods[index] = row.find(value).unwrap_or(row.default);
                    }
                }
            }
        }
    }
}

fn save(game: &Game, settings: &Settings) {
    let mut text = format!("{SETTINGS_HEADER}folder={}\nscale={}\nfullscreen={}\nvsync={}\n", absolute(&settings.folder), settings.scale, settings.fullscreen as u8, settings.vsync as u8);
    text.push_str(&format!("drawing={}\n", if settings.processor { "processor" } else { "card" }));
    if let Some((_, label)) = game.renderers.get(settings.renderer) {
        text.push_str(&format!("renderer={label}\n"));
    }
    if let Some((_, label)) = game.languages.get(settings.language) {
        text.push_str(&format!("language={label}\n"));
    }
    for ((name, _, _), on) in game.switches.iter().zip(&settings.switches) {
        text.push_str(&format!("{name}={}\n", *on as u8));
    }
    for (row, chosen) in game.mods.iter().zip(&settings.mods) {
        text.push_str(&format!("mod.{}={chosen}\n", row.file));
    }
    text.push_str(&format!("skip_launcher={}\n", settings.skip_launcher as u8));
    text.push_str(&hotkeys::setting_lines());
    // The "Files kept" row moves the settings, and later logs and unpacked discs; this run's
    // log stays where it was opened.
    if settings.xdg != xdg_on() {
        eprintln!("files kept {}", if settings.xdg { "in the XDG folders" } else { "beside the program" });
        set_xdg(game, settings.xdg);
    }
    // A folder such as Program Files can refuse the write.
    let written = settings_beside_program().is_some_and(|path| std::fs::write(path, &text).is_ok());
    if !written {
        if let Some(path) = settings_path(game) {
            let _ = std::fs::write(path, text);
        }
    }
}

/// Keeps a choice made in the game for the next start: in the settings file
/// the launcher reads, beside the program or in SDL's settings folder,
/// wherever the last start's settings are.
pub(crate) fn save_setting(title: &str, key: &str, value: &str) {
    let beside = settings_beside_program().filter(|path| path.exists());
    let Some(path) = beside.or_else(|| settings_path_for(title)) else { return };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| SETTINGS_HEADER.to_string());
    let _ = std::fs::write(&path, with_setting(&text, key, value));
}

/// Keeps a mod's value chosen in the game (`host::set_mod_choice`) for the
/// next start.
pub(crate) fn save_mod_choice(title: &str, file: &str, index: usize) {
    save_setting(title, &format!("mod.{file}"), &index.to_string());
}

/// Where the tab bar sits: under the header's plaque.
const BAR_TOP: f32 = 29.0;
/// The folder's information, at the top of the main tab: a caption, the path on two lines, and
/// what was found. It's information, not a row.
const INFO_TOP: f32 = BAR_TOP + tabs::BAR_HEIGHT + 4.0;
const INFO_HEIGHT: f32 = 54.0;
const ROW_HEIGHT: f32 = 18.0;
const ROW_GAP: f32 = 2.0;
/// Where a tab's rows start under the bar, and on the main tab under the folder's information.
const ROWS_TOP: f32 = BAR_TOP + tabs::BAR_HEIGHT + 4.0;
const MAIN_ROWS_TOP: f32 = INFO_TOP + INFO_HEIGHT + 4.0;
/// Start and Quit sit in a footer of their own on every tab.
const FOOTER_TOP: f32 = 190.0;
const FOOTER_HEIGHT: f32 = 16.0;
const START_WIDTH: f32 = 188.0;
const FOOTER_GAP: f32 = 8.0;
/// Where the rows must end, above the footer.
const ROWS_BOTTOM: f32 = FOOTER_TOP - 4.0;

/// The mods (files in `mods/`) of the Sound tab, in the order they are shown: the
/// original's sound options under the names of its dialog, then the speakers.
const SOUND_PAGE: [&str; 4] = ["sound", "eax", "a3d", "speakers"];

/// The tabs this game has, in the bar's order. A tab with no rows isn't shown: the main one
/// always has some, and so do Graphics and Hotkeys; Sound and Advanced only for a game whose
/// mods or files put rows there.
fn tabs(game: &Game) -> Vec<Tab> {
    let mut shown = vec![Tab::Main];
    shown.extend([Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced].into_iter().filter(|tab| rows_for(game, *tab, false).len() > FOOTER_ROWS));
    shown
}

/// Start and Quit, the last rows of every tab.
const FOOTER_ROWS: usize = 2;

/// The rows of a tab, ending with Start and Quit. The Advanced tab holds what the defaults get
/// right for nearly everyone: the mods marked `launcher-advanced`, and where files are kept.
/// Who draws the 3D, the renderer and VSync are on Graphics, the original's sound options, the
/// speakers and their test on Sound.
fn rows(game: &Game, tab: Tab, choice: &Choice) -> Vec<Row> {
    let mut all = rows_for(game, tab, choice.offer().is_some());
    // The AiO saves' row comes right after the rows that choose the game.
    if tab == Tab::Main && choice.status.1 && choice.saves.is_some() {
        let at = all.iter().position(|row| !matches!(row, Row::Folder | Row::File | Row::Patch)).unwrap_or(all.len());
        all.insert(at, Row::AioSaves);
    }
    all
}

/// `rows`, with whether patch 445 is offered (the main tab's *Add patch 445* row) given.
fn rows_for(game: &Game, tab: Tab, patch_offered: bool) -> Vec<Row> {
    let mods = |on: Tab| {
        let mut shown: Vec<usize> = (0..game.mods.len()).filter(|index| mod_label(game, *index).1 == on && !game.mods[*index].hidden).collect();
        // The Sound tab's mods in the order of `SOUND_PAGE`.
        shown.sort_by_key(|index| SOUND_PAGE.iter().position(|file| *file == game.mods[*index].file));
        shown.into_iter().map(Row::Mod)
    };
    let switches = |on: Tab| (0..game.switches.len()).filter(move |index| switch_label(game, *index).1 == on).map(Row::Switch);
    // Only Glide is drawn by the runtime, so only it can go to the graphics card, and the 3D
    // resolution is Glide's too: only a game that draws with it gets those rows.
    let glide = game.renderers.iter().any(|(_, label)| label.eq_ignore_ascii_case("Glide"));
    let mut rows = Vec::new();
    match tab {
        Tab::Main => {
            rows.extend([Row::Folder, Row::File]);
            if patch_offered {
                rows.push(Row::Patch);
            }
            if game.languages.len() > 1 {
                rows.push(Row::Language);
            }
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Graphics => {
            if glide {
                rows.extend([Row::Scale, Row::Drawing]);
            }
            rows.push(Row::Display);
            if game.renderers.len() > 1 {
                rows.push(Row::Renderer);
            }
            rows.push(Row::Vsync);
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Sound => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
            rows.push(Row::SpeakerTest);
        }
        Tab::Hotkeys => {
            rows.extend((0..hotkeys::HOTKEYS.len()).map(Row::Hotkey));
            rows.push(Row::HotkeysReset);
        }
        Tab::Advanced => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
            rows.push(Row::SkipLauncher);
            if XDG_OFFERED {
                rows.push(Row::Files);
            }
        }
    }
    rows.extend([Row::Start, Row::Quit]);
    rows
}

/// A switch's label and its tab: a label that starts `advanced:`, `graphics:` or `sound:` in
/// `recompSwitches` sits on that tab.
fn switch_label(game: &Game, index: usize) -> (&'static str, Tab) {
    Tab::split_label(game.switches[index].2)
}

/// A mod's label and its tab: the original's sound options (`SOUND_PAGE`) are on Sound, a
/// `//! launcher-advanced:` mod on Advanced, and a label may start `graphics:` or `sound:` as a
/// switch's does.
fn mod_label(game: &Game, index: usize) -> (&'static str, Tab) {
    let row = &game.mods[index];
    let (label, tab) = Tab::split_label(row.label);
    let tab = match tab {
        Tab::Main if SOUND_PAGE.contains(&row.file) => Tab::Sound,
        Tab::Main if row.advanced => Tab::Advanced,
        other => other,
    };
    (label, tab)
}

/// A row's rectangle. A tab's rows get shorter when there are too many to fit at the usual
/// height, down to a little more than the font; Start and Quit have the footer.
fn row_area(rows: &[Row], index: usize, tab: Tab) -> [f32; 4] {
    match rows[index] {
        Row::Start => return [MARGIN, FOOTER_TOP, START_WIDTH, FOOTER_HEIGHT],
        Row::Quit => {
            let left = MARGIN + START_WIDTH + FOOTER_GAP;
            return [left, FOOTER_TOP, WIDTH - MARGIN - left, FOOTER_HEIGHT];
        }
        _ => {}
    }
    let top = if tab == Tab::Main { MAIN_ROWS_TOP } else { ROWS_TOP };
    let count = rows.len().saturating_sub(FOOTER_ROWS).max(1);
    let pitch = ((ROWS_BOTTOM - top) / count as f32).min(ROW_HEIGHT + ROW_GAP);
    let gap = (pitch * ROW_GAP / (ROW_HEIGHT + ROW_GAP)).max(1.0);
    [MARGIN, top + index as f32 * pitch, WIDTH - 2.0 * MARGIN, pitch - gap]
}

/// A row's label.
fn label_of(game: &Game, row: Row) -> &'static str {
    match row {
        Row::Folder => "Choose folder...",
        Row::File => "Choose a disc image or game file",
        Row::Patch => PATCH_LABEL,
        Row::AioSaves => aio_saves::LABEL,
        Row::Scale => "3D resolution",
        Row::Drawing => "3D drawn by",
        Row::Display => "Display",
        Row::Renderer => "Renderer",
        Row::Vsync => "VSync",
        Row::Language => "Text language",
        Row::Switch(switch) => switch_label(game, switch).0,
        Row::Mod(index) => mod_label(game, index).0,
        Row::Files => "Files kept",
        Row::SkipLauncher => "Skip launcher next time",
        Row::SpeakerTest => "Speaker test...",
        Row::Hotkey(index) => hotkeys::HOTKEYS[index].label,
        Row::HotkeysReset => "Reset to defaults",
        Row::Start => "Start game",
        Row::Quit => "Quit",
    }
}

/// The tab bar: the tabs, the open one in the chosen colour, and the marks that say LB and RB
/// change tabs.
fn draw_tab_bar(sdl: &Sdl, tabs: &[Tab], open: Tab) {
    for (area, tab) in tabs::areas(tabs, BAR_TOP).into_iter().zip(tabs) {
        let [x, y, width, _] = area;
        let is_open = *tab == open;
        sdl.panel(area, is_open);
        let label = tab.label();
        sdl.write_small(x + (width - font::SMALL.text_width(label)) / 2.0, y + 1.0, label, if is_open { theme().value } else { theme().dim });
    }
    for (area, label) in tabs::badges(BAR_TOP).into_iter().zip(["LB", "RB"]) {
        sdl.rect(area, theme().dim, false);
        sdl.write_small(area[0] + (area[2] - font::SMALL.text_width(label)) / 2.0, area[1] + 1.0, label, theme().dim);
    }
}

/// The game's folder and what was found in it, at the top of the main tab: information, not a
/// row.
fn draw_info(sdl: &Sdl, settings: &Settings, choice: &Choice) {
    let theme = theme();
    sdl.panel([MARGIN, INFO_TOP, WIDTH - 2.0 * MARGIN, INFO_HEIGHT], false);
    let left = MARGIN + 4.0;
    sdl.write_small(left, INFO_TOP + 3.0, "Game files", theme.text);
    let [first, second] = path_lines(&absolute(&settings.folder));
    sdl.write_small(left, INFO_TOP + 15.0, &first, theme.value);
    sdl.write_small(left, INFO_TOP + 26.0, &second, theme.value);
    let status = &choice.status;
    let colour = if status.1 { theme.good } else if choice.waiting { theme.warning } else { theme.bad };
    sdl.write_whole(left, INFO_TOP + 38.0, &status.0, colour);
}

/// The hint under the footer on tabs without a line of their own.
const TAB_HINT: [&str; 2] = ["LB/RB or Q/E: change tab", "Arrows/d-pad, Enter/A, Esc: back"];

fn draw(sdl: &Sdl, game: &Game, settings: &Settings, choice: &Choice, warning: &Option<[String; 2]>, selected: usize, tab: Tab, tabs: &[Tab], waiting: bool) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    draw_tab_bar(sdl, tabs, tab);
    let all = rows(game, tab, choice);
    let status = &choice.status;
    if tab == Tab::Main {
        draw_info(sdl, settings, choice);
    }
    for (index, row) in all.iter().enumerate() {
        let area = row_area(&all, index, tab);
        let [x, top, width, height] = area;
        sdl.panel(area, index == selected);
        // Start and Quit are the buttons of the footer, in the usual size; the rows' text is
        // smaller.
        let text_font = if matches!(row, Row::Start | Row::Quit) { &font::NORMAL } else { &font::ROW };
        let line = top + (height - text_font.height) / 2.0;
        let left = MARGIN + 4.0;
        let label = label_of(game, *row);
        let centred = x + (width - text_font.text_width(label)) / 2.0;
        // What is greyed out has nothing to choose: its label and value are dim.
        let greyed = match row {
            Row::SkipLauncher => !status.1,
            Row::Scale | Row::Drawing => fixed_resolution(game, settings),
            _ => false,
        };
        let right = right_text(game, settings, choice, *row, waiting && index == selected);
        match row {
            Row::HotkeysReset | Row::SpeakerTest => sdl.write_row(centred, line, label, theme().text),
            Row::Quit => sdl.write(centred, line, label, theme().text),
            Row::Start => sdl.write(centred, line, label, if status.1 { theme().good } else { theme().dim }),
            _ => {
                sdl.write_row(left, line, label, if greyed { theme().dim } else { theme().text });
                if let Some(right) = right {
                    let dim = greyed || matches!(row, Row::Patch | Row::AioSaves);
                    sdl.write_right(line, &right, if dim { theme().dim } else { theme().value });
                }
            }
        }
    }
    for (index, (text, colour)) in footer_lines(game, settings, choice, warning, tab, waiting).iter().enumerate() {
        // Between the last row and the frame's inner edge, clear of the gold (user, 2026-11-30).
        sdl.write_small((WIDTH - font::SMALL.text_width(text)) / 2.0, HEIGHT - 33.0 + index as f32 * 10.0, text, *colour);
    }
    if !TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// What a row shows at its right, between its arrows or as its action: what `draw` writes there,
/// and what `fingerprint` lists. `waiting_here` is a hotkey row that awaits its new key.
fn right_text(game: &Game, settings: &Settings, choice: &Choice, row: Row, waiting_here: bool) -> Option<String> {
    match row {
        Row::Patch => Some(PATCH_ACTION.to_string()),
        Row::AioSaves => Some(aio_saves::action(choice.saves.as_ref().map_or(0, |(found, _)| found.copy.len()))),
        // Offered only once the game folder checks out.
        Row::SkipLauncher if !choice.status.1 => Some("Off".to_string()),
        Row::Hotkey(_) if waiting_here => Some(HOTKEY_WAITING.to_string()),
        Row::Hotkey(hotkey) => Some(hotkeys::display_name(hotkeys::all()[hotkey])),
        // Greyed out, with no arrows: there's nothing to choose.
        Row::Scale if fixed_resolution(game, settings) => Some("640 x 480".to_string()),
        // The game's own software renderer runs on the processor.
        Row::Drawing if fixed_resolution(game, settings) => Some("CPU".to_string()),
        _ => value_text(game, row, settings),
    }
}

/// The two lines under the footer. A warning takes the place of the hints, which are the least
/// needed.
fn footer_lines(game: &Game, settings: &Settings, choice: &Choice, warning: &Option<[String; 2]>, tab: Tab, waiting: bool) -> [(String, (u8, u8, u8)); 2] {
    let wanted = choice.offer().filter(|_| tab == Tab::Main).map(patch_hint);
    let theme = theme();
    let (first, second) = match warning {
        Some([first, second]) => ((first.clone(), theme.warning), (second.clone(), theme.warning)),
        // The port never downloads it: the player does, from here.
        None if wanted.is_some() => ((wanted.unwrap_or_default(), theme.dim), (patch445::DOWNLOAD.to_string(), theme.value)),
        None if tab == Tab::Hotkeys && waiting => ((HOTKEY_WAITING_HINT[0].to_string(), theme.value), (HOTKEY_WAITING_HINT[1].to_string(), theme.dim)),
        None if tab == Tab::Hotkeys => ((HOTKEY_HINT[0].to_string(), theme.dim), (HOTKEY_HINT[1].to_string(), theme.dim)),
        None if tab == Tab::Main => {
            let keys = if !choice.status.1 { message::PROBLEM_HINT } else { "Arrows/d-pad, Enter/A, Esc to quit" };
            (("Drop a disc image or folder here".to_string(), theme.dim), (keys.to_string(), theme.dim))
        }
        None => {
            let hint = if tab == Tab::Graphics && fixed_resolution(game, settings) {
                "Software draws 3D at 640 x 480"
            } else if tab == Tab::Graphics && settings.processor && settings.scale >= 4 {
                "Higher 3D resolutions need a fast CPU"
            } else if tab == Tab::Sound {
                "Kept when you start or quit"
            } else {
                TAB_HINT[0]
            };
            ((hint.to_string(), theme.dim), (TAB_HINT[1].to_string(), theme.dim))
        }
    };
    [first, second]
}

/// A text of what a tab's picture shows, saved beside it as `NAME.txt` and kept in the README's
/// `release/launcher-rows/` folder: one line per row (label, then its right side) and per
/// footer line, and for the main tab the tabs, the status and the theme. It has no version: the
/// picture doesn't either. `./port check` compares it with a fresh one, so a picture that no
/// longer shows the launcher is found (`tools/check-readme.py`). The game folder's path is
/// left out, as it differs from run to run.
fn fingerprint(game: &Game, settings: &Settings, choice: &Choice, warning: &Option<[String; 2]>, tab: Tab, tabs: &[Tab], selected: usize, waiting: bool) -> String {
    let mut text = format!("tab: {}\n", tab.label());
    if tab == Tab::Main {
        text += &format!("title: {}\ntabs: {}\nstatus: {}\ntheme: {}\n", game.title.to_uppercase(), tabs.iter().map(|tab| tab.label()).collect::<Vec<_>>().join(", "), choice.status.0, game.theme);
    }
    for (index, row) in rows(game, tab, choice).iter().enumerate() {
        let right = right_text(game, settings, choice, *row, waiting && index == selected).unwrap_or_default();
        text += &format!("row: {} | {}\n", label_of(game, *row), right);
    }
    for (line, _) in footer_lines(game, settings, choice, warning, tab, waiting) {
        text += &format!("footer: {line}\n");
    }
    text
}

fn patch_hint(edition: &Edition) -> String {
    format!("Pick or drop {}, from", edition.zip)
}

/// Set while `snapshot` draws, so the drawing stays in the renderer to be read.
static TAKING_PICTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The `launcher:NAME` script step, for the README's picture of the launcher
/// (`release/launcher.png`): with a display (`./port recomp NAME "display
/// launcher:launcher"`), the launcher is drawn once and saved as NAME.png
/// beside the run's other pictures, and the scripted run goes on without it.
/// With `--add-patch=FILE` it then adds that patch as a picked one, and
/// also saves NAME-progress.png and, afterwards, NAME-after.png.
pub fn snapshot(game: &Game, settings: &Settings) {
    let Ok(script) = std::env::var("RECOMP_SCRIPT") else { return };
    // `speakers:NAME` is the speaker test's page, saved the same way.
    if let Some(name) = script.split_whitespace().find_map(|step| step.strip_prefix("speakers:")) {
        speakers::picture(game, name);
    }
    let Some(name) = script.split_whitespace().find_map(|step| step.strip_prefix("launcher:")) else { return };
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // The texts of an earlier run go, so that a tab the launcher no longer has leaves none.
    let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
    for entry in std::fs::read_dir(&out).into_iter().flatten().flatten() {
        let file = entry.file_name().to_string_lossy().to_string();
        if file.starts_with(name) && file.ends_with(".txt") && file.get(name.len()..name.len() + 1).is_none_or(|next| next == "." || next == "-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let installer = Installer::new(game.title, game.version, &arguments);
    let place = match settings.folder.as_str() {
        "" => String::new(),
        picked => game_place(game, &installer, picked),
    };
    let settings = &Settings { folder: place, switches: settings.switches.clone(), mods: settings.mods.clone(), ..*settings };
    // This run draws the launcher once, so it waits for the search of the AiO saves.
    aio_saves::search_now();
    let mut choice = Choice::of(game, &installer, &settings.folder);
    println!("launcher status: {}", choice.status.0);
    // Printed first, so that a run without a window can test the checks.
    let files_twice = || if choice.base.is_some() { None } else { folder_warning(game, &settings.folder) };
    let warning = loader::check_choices(game, settings).or_else(files_twice);
    if let Some([first, second]) = &warning {
        println!("launcher warning: {first} / {second}");
    }
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        println!("no window for the launcher's picture");
        return;
    };
    let tab_list = tabs(game);
    // `waiting` draws the Hotkeys tab as it is while a key is awaited, which has the longest texts.
    let picture_of = |choice: &Choice, name: &str, tab: Tab, waiting: bool| {
        let all = rows(game, tab, choice);
        let selected = next_row(&all, choice);
        TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
        draw(&sdl, game, settings, choice, &warning, selected, tab, &tab_list, waiting);
        TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
        save_picture(&sdl, name);
        let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
        let text = fingerprint(game, settings, choice, &warning, tab, &tab_list, selected, waiting);
        let _ = std::fs::write(format!("{out}/{name}.txt"), text);
    };
    let picture = |choice: &Choice, name: &str| picture_of(choice, name, Tab::Main, false);
    picture(&choice, name);
    // Each other tab too, as NAME-graphics.png and so on.
    for tab in tab_list.iter().skip(1) {
        picture_of(&choice, &format!("{name}-{}", tab.label().to_lowercase()), *tab, *tab == Tab::Hotkeys);
    }
    if let Some((title, text)) = problem_text(game, &settings.folder, &choice) {
        println!("launcher message: {text}");
        TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
        message::draw(&sdl, game, title, &message::lines(&text), 0, message::BACK, None);
        save_picture(&sdl, &format!("{name}-message"));
        TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(file) = arguments.iter().find_map(|argument| argument.strip_prefix("--add-patch=")) {
        let mut pictured = false;
        let file = loader::patch_file(&settings.folder, file).display().to_string();
        add_patch(game, &installer, &settings.folder, &mut choice, &file, &mut |done, total| {
            if !pictured && done * 100 >= total * 40 {
                pictured = true;
                draw_progress(&sdl, game, INSTALLING, done * 100 / total.max(1), INSTALLING_HINT);
                save_picture(&sdl, &format!("{name}-progress"));
            }
            true
        });
        println!("launcher status: {}", choice.status.0);
        picture(&choice, &format!("{name}-after"));
    }
    sdl.close();
}

/// Saves what was drawn and not yet presented as NAME.png.
fn save_picture(sdl: &Sdl, name: &str) {
    const PIXELFORMAT_RGB24: u32 = 0x1710_1803;
    unsafe {
        let read = (sdl.read_pixels)(sdl.renderer, std::ptr::null());
        let rgb = if read.is_null() { read } else { (sdl.convert_surface)(read, PIXELFORMAT_RGB24) };
        if !rgb.is_null() {
            let base = rgb as *const u8;
            let (width, height, pitch) = (*(base.add(8) as *const i32), *(base.add(12) as *const i32), *(base.add(16) as *const i32));
            let pixels = *(base.add(24) as *const *const u8);
            let mut rows = Vec::with_capacity((width * height * 3) as usize);
            for y in 0..height {
                rows.extend_from_slice(std::slice::from_raw_parts(pixels.add((y * pitch) as usize), (width * 3) as usize));
            }
            let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
            crate::host::script::write_png(&format!("{out}/{name}.png"), width as u32, height as u32, &rows);
            println!("launcher saved as {name}.png");
            (sdl.destroy_surface)(rgb);
        }
        if !read.is_null() {
            (sdl.destroy_surface)(read);
        }
    }
}

/// The row that's selected after a choice: what the player does next.
fn next_row(all: &[Row], choice: &Choice) -> usize {
    let wanted = if choice.status.1 {
        Row::Start
    } else if choice.offer().is_some() {
        Row::Patch
    } else {
        Row::Folder
    };
    all.iter().position(|row| *row == wanted).unwrap_or(0)
}

/// Whether the chosen renderer draws 3D at 640x480 whatever the resolution row says. Only Glide
/// is drawn by the runtime, at any size. The chosen resolution is kept for when Glide is chosen
/// again.
fn fixed_resolution(game: &Game, settings: &Settings) -> bool {
    game.renderers.get(settings.renderer).is_some_and(|(_, label)| label.eq_ignore_ascii_case("Software"))
}

/// The value a setting row shows on its right, between its arrows.
fn value_text(game: &Game, row: Row, settings: &Settings) -> Option<String> {
    let value = match row {
        Row::Scale if fixed_resolution(game, settings) => return None,
        Row::Scale => format!("{} x {}", 640 * settings.scale, 480 * settings.scale),
        Row::Drawing if fixed_resolution(game, settings) => return None,
        // "Graphics card (OpenGL)" doesn't fit beside the label.
        Row::Drawing => (if settings.processor { "CPU" } else { "GPU (OpenGL)" }).to_string(),
        Row::Display => (if settings.fullscreen { "Fullscreen" } else { "Window" }).to_string(),
        Row::Vsync => (if settings.vsync { "On" } else { "Off" }).to_string(),
        Row::Renderer => game.renderers.get(settings.renderer)?.1.to_string(),
        Row::Language => game.languages.get(settings.language)?.1.to_string(),
        Row::Switch(switch) => (if settings.switches[switch] { "On" } else { "Off" }).to_string(),
        Row::Mod(index) => game.mods[index].values.get(settings.mods[index])?.to_string(),
        Row::Files => (if settings.xdg { "Home (XDG)" } else { "Beside program" }).to_string(),
        Row::SkipLauncher => (if settings.skip_launcher { "On" } else { "Off" }).to_string(),
        _ => return None,
    };
    Some(format!("< {value} >"))
}

/// The step a click at `x` on a row means: down on its `<`, up on its `>`, and
/// otherwise what Enter does.
fn click_step(game: &Game, row: Row, settings: &Settings, x: f32) -> i32 {
    let Some(text) = value_text(game, row, settings) else { return 0 };
    let right = WIDTH - MARGIN - 4.0;
    let character = font::ROW.width;
    let left = right - font::ROW.text_width(&text);
    // A little wider than the arrow itself, which is one character.
    if (left - character..left + 1.5 * character).contains(&x) {
        -1
    } else if (right - 1.5 * character..right + character).contains(&x) {
        1
    } else {
        0
    }
}

/// Changes a setting by one step, or does what a button row does. Returns the
/// outcome when the launcher is done.
fn change(sdl: &Sdl, game: &Game, row: Row, step: i32, settings: &mut Settings, ready: bool) -> Option<bool> {
    match row {
        Row::Folder => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_folder)(folder_picked, std::ptr::null_mut(), sdl.window, start.as_ptr(), false) };
        }
        Row::File => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_file)(folder_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Patch => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_file)(patch_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Scale if fixed_resolution(game, settings) => {}
        Row::Scale => {
            let next = settings.scale as i32 + if step == 0 { 1 } else { step };
            settings.scale = if next > LAST_SCALE as i32 { FIRST_SCALE } else if next < FIRST_SCALE as i32 { LAST_SCALE } else { next as u32 };
        }
        Row::Drawing if fixed_resolution(game, settings) => {}
        Row::Drawing => settings.processor = !settings.processor,
        Row::Display => settings.fullscreen = !settings.fullscreen,
        Row::Vsync => settings.vsync = !settings.vsync,
        Row::Renderer => {
            let count = game.renderers.len() as i32;
            settings.renderer = (settings.renderer as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Language => {
            let count = game.languages.len() as i32;
            settings.language = (settings.language as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Switch(index) => settings.switches[index] = !settings.switches[index],
        Row::Mod(index) => {
            let count = game.mods[index].values.len() as i32;
            settings.mods[index] = (settings.mods[index] as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Files => settings.xdg = !settings.xdg,
        Row::SkipLauncher if ready => settings.skip_launcher = !settings.skip_launcher,
        Row::HotkeysReset if step == 0 => hotkeys::reset(),
        // The test is of the speakers the *Speakers* row names, if the port has one.
        Row::SpeakerTest if step == 0 => {
            let chosen = |file: &str| game.mods.iter().position(|row| row.file == file).map(|index| settings.mods[index]);
            crate::host::patch445::log_line(&format!(
                "speaker test: the Speakers row is {}, A3D {}",
                chosen("speakers").map_or("not in this port, so --speakers= or 5.1 decides".to_string(), |value| format!("value {value}")),
                chosen("a3d").map_or("not in this port".to_string(), |value| format!("value {value}"))
            ));
            speakers::play(sdl, game, "back", speakers::layout_of_settings(game, settings));
        }
        Row::Start if step == 0 && ready => return Some(true),
        Row::Quit if step == 0 => return Some(false),
        _ => {}
    }
    None
}

/// The Hotkeys tab's texts, each short enough for its line in the small font
/// (`hotkey_texts_fit_the_screen`).
const HOTKEY_WAITING: &str = "Press a key or button";
const HOTKEY_WAITING_HINT: [&str; 2] = ["Press a key or button", "Esc/B: cancel"];
const HOTKEY_HINT: [&str; 2] = ["Enter/A: change   Del/X: none", "LB/RB or Q/E: tab, Esc/B: back"];

/// What a key or button does on the Hotkeys tab while a hotkey waits for its new key: the
/// next key or button becomes the hotkey's, and Escape or B cancels. Returns the new key, if one
/// was set.
fn hotkey_answer(index: usize, kind: u32, key: u32, button: u8) -> Option<u32> {
    match kind {
        EVENT_KEY_DOWN if key != KEY_ESCAPE => {
            hotkeys::set(index, key);
            Some(key)
        }
        EVENT_GAMEPAD_BUTTON_DOWN if button != BUTTON_EAST => {
            hotkeys::set(index, hotkeys::pad(button));
            Some(hotkeys::pad(button))
        }
        _ => None,
    }
}

/// Where `row` is in a new list of rows, so that the player's row stays selected when rows
/// come or go; the old place, kept inside the list, when it's gone.
fn reselect(all: &[Row], row: Row, selected: usize) -> usize {
    all.iter().position(|other| *other == row).unwrap_or_else(|| selected.min(all.len().saturating_sub(1)))
}

pub fn show(game: &Game, mut settings: Settings) -> Outcome {
    let gave_folder = std::env::args().skip(1).any(|argument| !argument.starts_with("--"));
    load(game, &mut settings, gave_folder);
    let _ = THEME.set(Theme::parse(game.theme));
    // The search for the AiO patch's saves can take seconds (a Steam Deck holds many Proton
    // prefixes), so it runs beside the window and its row comes when it has finished.
    aio_saves::start_search();
    let Some(sdl) = Sdl::open(game) else { return Outcome::Unavailable(settings) };
    let mut tab = Tab::Main;
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let installer = Installer::new(game.title, game.version, &arguments);
    // `--add-patch=FILE` is taken as picked in the patch's row.
    if let Some(file) = arguments.iter().find_map(|argument| argument.strip_prefix("--add-patch=")) {
        *PICKED.lock().unwrap() = Some((file.to_string(), Picked::Patch));
    }
    let mut choice = Choice::of(game, &installer, &settings.folder);
    let tabs = tabs(game);
    let mut all = rows(game, tab, &choice);
    // Whether the chosen hotkey waits for its key.
    let mut waiting = false;
    // Files there twice, which walks the folder (not a base game's, which may
    // be a CD), and the mods' checks of the choices, which are quick and
    // follow every change.
    let warn = |choice: &Choice, folder: &str| if choice.base.is_some() { None } else { folder_warning(game, folder) };
    let mut warning = warn(&choice, &settings.folder);
    // Whether the warning lines hold the result of copying the AiO saves.
    let mut saves_note = false;
    let mut checked = loader::check_choices(game, &settings);
    // Start is ready to press, unless the folder or the patch needs choosing first.
    let mut selected = next_row(&all, &choice);
    let mut event = Event([0; 128]);
    // Whether the saves' search was over when `choice` was last made.
    let mut searched = aio_saves::found_sources().is_some();
    let finished = loop {
        let mut result = None;
        let mut show_problem = false;
        // The search has ended: the row appears, and the player's row stays selected.
        if !searched && aio_saves::found_sources().is_some() {
            searched = true;
            let row = all[selected];
            choice.find_saves(&settings.folder);
            all = rows(game, tab, &choice);
            selected = reselect(&all, row, selected);
        }
        while unsafe { (sdl.poll)(&mut event) } {
            unsafe { (sdl.convert)(sdl.renderer, &mut event) };
            let kind = event.u32_at(0);
            // A hotkey waits for its key: every key and button is the answer, the ones that
            // change tabs and rows too, and only Escape and B cancel.
            if waiting {
                if kind == EVENT_QUIT {
                    result = Some(false);
                    break;
                }
                if let Row::Hotkey(hotkey) = all[selected] {
                    let answer = hotkey_answer(hotkey, kind, event.u32_at(28), event.0[20]);
                    if let Some(key) = answer {
                        note(&format!("hotkey {} set to {}", hotkeys::HOTKEYS[hotkey].name, hotkeys::display_name(key)));
                    }
                    if answer.is_some() || matches!(kind, EVENT_KEY_DOWN | EVENT_GAMEPAD_BUTTON_DOWN) {
                        waiting = false;
                    }
                }
                continue;
            }
            // Delete, Backspace or X turns the chosen hotkey off: no key triggers it.
            let clear = match kind {
                EVENT_KEY_DOWN => matches!(event.u32_at(28), KEY_DELETE | KEY_BACKSPACE),
                EVENT_GAMEPAD_BUTTON_DOWN => event.0[20] == BUTTON_WEST,
                _ => false,
            };
            if clear {
                if let Row::Hotkey(hotkey) = all[selected] {
                    hotkeys::set(hotkey, hotkeys::NONE);
                    note(&format!("hotkey {} turned off", hotkeys::HOTKEYS[hotkey].name));
                }
                continue;
            }
            // LB and RB, Q and E, Page Up and Page Down, Ctrl+Tab, or a click on a tab.
            let tab_step = match kind {
                EVENT_KEY_DOWN => tabs::key_step(event.u32_at(28), event.0[32]),
                EVENT_GAMEPAD_BUTTON_DOWN => tabs::button_step(event.0[20]),
                _ => None,
            };
            let clicked = if kind == EVENT_MOUSE_BUTTON_DOWN { tabs::at(&tabs, BAR_TOP, event.f32_at(28), event.f32_at(32)).map(|index| tabs[index]) } else { None };
            if let Some(next) = clicked.or_else(|| tab_step.map(|step| tabs::stepped(&tabs, tab, step))) {
                if next != tab {
                    tab = next;
                    all = rows(game, tab, &choice);
                    selected = 0;
                    note(&format!("tab {}", tab.label()));
                    if saves_note {
                        saves_note = false;
                        warning = warn(&choice, &settings.folder);
                    }
                }
                continue;
            }
            let action = match kind {
                EVENT_QUIT => Some((None, 0, true)),
                EVENT_KEY_DOWN => match event.u32_at(28) {
                    KEY_UP => Some((Some(-1), 0, false)),
                    KEY_DOWN => Some((Some(1), 0, false)),
                    KEY_LEFT => Some((None, -1, false)),
                    KEY_RIGHT => Some((None, 1, false)),
                    KEY_RETURN | KEY_SPACE => Some((None, 0, false)),
                    KEY_ESCAPE => Some((None, 0, true)),
                    _ => None,
                },
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                    None
                }
                EVENT_GAMEPAD_BUTTON_DOWN => match event.0[20] {
                    BUTTON_UP => Some((Some(-1), 0, false)),
                    BUTTON_DOWN => Some((Some(1), 0, false)),
                    BUTTON_LEFT => Some((None, -1, false)),
                    BUTTON_RIGHT => Some((None, 1, false)),
                    BUTTON_SOUTH => Some((None, 0, false)),
                    BUTTON_START => {
                        // Start game, from any tab.
                        selected = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
                        Some((None, 0, false))
                    }
                    BUTTON_EAST => Some((None, 0, true)),
                    _ => None,
                },
                kind @ (EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN) => {
                    let (x, y) = (event.f32_at(28), event.f32_at(32));
                    let hit = (0..all.len()).find(|index| {
                        let [left, top, width, height] = row_area(&all, *index, tab);
                        (left..left + width).contains(&x) && (top..top + height).contains(&y)
                    });
                    match hit {
                        Some(index) => {
                            selected = index;
                            (kind == EVENT_MOUSE_BUTTON_DOWN).then(|| (None, click_step(game, all[index], &settings, x), false))
                        }
                        None => None,
                    }
                }
                EVENT_DROP_FILE => {
                    take_drop(&event);
                    None
                }
                _ => None,
            };
            let Some((movement, step, quit)) = action else { continue };
            // Escape and B go back to the main tab before they leave the launcher, and
            // closing the window always quits.
            if quit && kind != EVENT_QUIT && tab != Tab::Main {
                tab = Tab::Main;
                all = rows(game, tab, &choice);
                selected = 0;
                continue;
            }
            if quit {
                result = Some(false);
                break;
            }
            if let Some(movement) = movement {
                selected = (selected as i32 + movement).rem_euclid(all.len() as i32) as usize;
                continue;
            }
            let row = all[selected];
            // Left and right move between the two buttons of the footer.
            if step != 0 && matches!(row, Row::Start | Row::Quit) {
                if (row == Row::Start) == (step > 0) {
                    selected = all.iter().position(|other| *other != row && matches!(other, Row::Start | Row::Quit)).unwrap_or(selected);
                }
                continue;
            }
            // A hotkey's row waits for its new key.
            if step == 0 && matches!(row, Row::Hotkey(_)) {
                waiting = true;
                continue;
            }
            // The AiO patch's saves are copied at once. The row goes when none are left, and the
            // result takes the hints' place until the tab changes.
            if row == Row::AioSaves && step == 0 {
                if let Some((found, target)) = choice.saves.take() {
                    match aio_saves::copy(&found, &target) {
                        Ok(copied) => {
                            note(&format!("copied {copied} saves of the AiO patch into {}", target.display()));
                            warning = Some(aio_saves::result_lines(copied));
                            saves_note = true;
                        }
                        Err(problem) => {
                            eprintln!("launcher: {problem}");
                            if message::show(&sdl, game, "Saves", &problem) {
                                result = Some(false);
                                break;
                            }
                        }
                    }
                }
                choice.find_saves(&settings.folder);
                all = rows(game, tab, &choice);
                selected = selected.min(all.len() - 1);
                continue;
            }
            // Start with files that can't be used says why.
            if row == Row::Start && step == 0 && !choice.status.1 {
                show_problem = true;
                break;
            }
            let done = change(&sdl, game, row, step, &mut settings, choice.status.1);
            // Where files are kept holds from the moment it's picked, not only from the
            // start: unpacking and copying write there. Saving takes it up.
            if row == Row::Files {
                save(game, &settings);
                // The folders couldn't be made: the row says what's so.
                settings.xdg = xdg_on();
                choice = Choice::of(game, &installer, &settings.folder);
                all = rows(game, tab, &choice);
                selected = all.iter().position(|row| *row == Row::Files).unwrap_or(0);
            }
            checked = loader::check_choices(game, &settings);
            if let Some(done) = done {
                result = Some(done);
                break;
            }
        }
        // Taken first, so that the dialogs' callbacks don't wait while an install runs.
        let picked = PICKED.lock().unwrap().take();
        if let Some((picked, what)) = picked {
            // An install the player stopped needs no explaining.
            let mut stopped = false;
            if what == Picked::Patch || installer.looks_like_patch(std::path::Path::new(&picked), choice.offer().is_some()) {
                let mut waited = Waited::Through;
                let installed = add_patch(game, &installer, &settings.folder, &mut choice, &picked, &mut install_progress(&sdl, game, &mut waited));
                if installed {
                    // Kept now, so that the image is still chosen if the player quits here.
                    save(game, &settings);
                }
                if waited == Waited::Closed {
                    result = Some(false);
                }
                stopped = waited == Waited::Stopped;
            } else {
                settings.folder = game_place(game, &installer, &picked);
                choice = Choice::of(game, &installer, &settings.folder);
            }
            show_problem = !choice.status.1 && !choice.waiting && !stopped;
            warning = warn(&choice, &settings.folder);
            checked = loader::check_choices(game, &settings);
            // The folder's rows are on the main tab.
            tab = Tab::Main;
            waiting = false;
            all = rows(game, tab, &choice);
            selected = next_row(&all, &choice);
        }
        if result == Some(true) && choice.base.is_some() {
            // The image or folder stays chosen, and the install behind it starts,
            // unless that has gone since.
            choice = Choice::of(game, &installer, &settings.folder);
            if !choice.status.1 {
                tab = Tab::Main;
                all = rows(game, tab, &choice);
                selected = next_row(&all, &choice);
                result = None;
                show_problem = true;
            }
        } else if result == Some(true) && disc::is_image(std::path::Path::new(&settings.folder)) {
            // A disc image with the game on it is unpacked before the game starts, and the
            // folder it went to is what's remembered. If that fails the launcher stays, with
            // the reason where the folder's state is shown.
            match unpack_image(&sdl, game, &settings.folder) {
                Ok(folder) => settings.folder = folder,
                Err(problem) => {
                    eprintln!("launcher: {problem}");
                    choice.status = (message::UNPACK_FAILED.to_string(), false);
                    choice.problem = Some((message::UNPACK_FAILED, problem));
                    show_problem = true;
                    tab = Tab::Main;
                    all = rows(game, tab, &choice);
                    selected = 0;
                    result = None;
                }
            }
        } else if result == Some(true) && !disc::is_writable(std::path::Path::new(&settings.folder)) {
            // A whole game on a disc, or anywhere else read-only, is copied first: the
            // game saves beside its files.
            match copy_read_only(&sdl, game, &settings.folder) {
                Ok(folder) => settings.folder = folder,
                Err(problem) => {
                    eprintln!("launcher: {problem}");
                    choice.status = (message::COPY_FAILED.to_string(), false);
                    choice.problem = Some((message::COPY_FAILED, problem));
                    show_problem = true;
                    tab = Tab::Main;
                    all = rows(game, tab, &choice);
                    selected = 0;
                    result = None;
                }
            }
        }
        if show_problem && result.is_none() {
            if let Some((title, text)) = problem_text(game, &settings.folder, &choice) {
                if message::show(&sdl, game, title, &text) {
                    result = Some(false);
                }
            }
        }
        if let Some(done) = result {
            break done;
        }
        // A mod's check knows the game, so it says more than files there twice.
        draw(&sdl, game, &settings, &choice, &checked.clone().or_else(|| warning.clone()), selected, tab, &tabs, waiting);
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    };
    sdl.close();
    // Kept on Quit too: a row changed and then left with Quit (or Esc) stays
    // changed at the next start.
    save(game, &settings);
    if finished {
        Outcome::Start(settings)
    } else {
        Outcome::Quit
    }
}

#[cfg(test)]
mod patch_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_texts_fit_the_screen() {
        // A line centred stays inside the frame.
        for line in HOTKEY_WAITING_HINT.into_iter().chain(HOTKEY_HINT).chain(TAB_HINT) {
            assert!(font::SMALL.text_width(line) <= WIDTH - 2.0 * MARGIN, "{line:?}");
        }
        // A hotkey's name shares its row with the wait for its key.
        for hotkey in hotkeys::HOTKEYS.iter() {
            assert!(font::ROW.text_width(hotkey.label) + font::ROW.width + font::ROW.text_width(HOTKEY_WAITING) <= WIDTH - 2.0 * MARGIN - 8.0, "{}", hotkey.label);
        }
    }

    #[test]
    fn window_fits_the_screen() {
        // 1024x768 with a taskbar: 640x480.
        assert_eq!(window_scale(Some((1024, 728))), 2);
        // With no taskbar, 960x720 and its title bar just fit.
        assert_eq!(window_scale(Some((1024, 768))), 3);
        assert_eq!(window_scale(Some((1920, 1040))), 4);
        assert_eq!(window_scale(Some((3840, 2100))), 4);
        assert_eq!(window_scale(Some((800, 560))), 2);
        assert_eq!(window_scale(Some((640, 400))), 1);
        assert_eq!(window_scale(None), FALLBACK_WINDOW_SCALE);
        assert_eq!(window_scale(Some((0, 0))), FALLBACK_WINDOW_SCALE);
    }

    const FRAME_RATE: loader::ModRow = loader::ModRow { file: "frame_limiter", label: "Frame rate", values: &["Original", "30", "60"], default: 1, advanced: false, hidden: false };
    const ON_OFF: loader::ModRow = loader::ModRow { file: "give_up", label: "Ask", values: &["Off", "On"], default: 1, advanced: false, hidden: false };

    #[test]
    fn a_choice_made_in_the_game_replaces_or_joins_the_settings() {
        let text = "# settings\nfolder=/games/drakan\nmod.hud_scale=2\nmod.violence=1\n";
        assert_eq!(with_setting(text, "mod.hud_scale", "4"), "# settings\nfolder=/games/drakan\nmod.hud_scale=4\nmod.violence=1\n");
        // A mod with no line yet gets one; a mod whose name starts the same is left alone.
        assert_eq!(with_setting("mod.hud_scale_old=1\n", "mod.hud_scale", "0"), "mod.hud_scale_old=1\nmod.hud_scale=0\n");
        assert_eq!(with_setting("", "mod.hud_scale", "3"), "mod.hud_scale=3\n");
    }

    #[test]
    fn mod_values_by_name_or_number() {
        assert_eq!(FRAME_RATE.find("60"), Some(2));
        assert_eq!(FRAME_RATE.find("original"), Some(0));
        // A settings.ini from before choice rows: 1 was "on".
        assert_eq!(FRAME_RATE.find("1"), Some(1));
        assert_eq!(FRAME_RATE.find("3"), None);
        assert_eq!(ON_OFF.find("0"), Some(0));
        assert_eq!(ON_OFF.find("on"), Some(1));
    }

    #[test]
    fn mod_values_from_the_command_line() {
        let arguments = |list: &[&str]| list.iter().map(|argument| argument.to_string()).collect::<Vec<_>>();
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod=frame_limiter:60"])), Some(2));
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod-off=frame_limiter"])), Some(0));
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod=give_up:off"])), None);
        assert_eq!(loader::mod_from_arguments(&ON_OFF, &arguments(&["--mod=give_up:off"])), Some(0));
        assert_eq!(loader::mod_from_arguments(&ON_OFF, &arguments(&["--play"])), None);
    }

    #[test]
    fn header_is_never_cut_off() {
        let rest = |version| header_rest(version, false);
        assert_eq!(header_font("INCUBATION", &rest("0.6-beta")).width, font::NORMAL.width);
        // 45 characters: too many for the usual font, so the small one.
        assert_eq!(header_font("DRAKAN: ORDER OF THE FLAME", &rest("0.1-alpha")).width, font::SMALL.width);
        // The longest line the recompiler lets through still fits in the small font.
        let longest = "X".repeat(52 - " - RUST - ".len());
        let font = header_font(&longest, &rest(""));
        assert!(font.text_width(&longest) + font.text_width(&rest("")) <= HEADER_ROOM);
    }

    #[test]
    fn picture_header_has_no_version() {
        assert_eq!(header_rest("0.70-beta", false), " - RUST - 0.70-beta");
        assert_eq!(header_rest("0.70-beta", true), " - RUST");
        // Whatever the version, the picture's header is the same, so a release doesn't change it.
        assert_eq!(header_rest("0.60-beta", true), header_rest("0.70-beta", true));
        // The picture's header is shorter than the real one, so its font is never the smaller one.
        let title = "DRAKAN: ORDER OF THE FLAME";
        assert!(header_font(title, &header_rest("0.1", true)).width >= header_font(title, &header_rest("0.1", false)).width);
    }

    /// A game with the rows the tabs sort: a renderer choice, a switch on each tab, a mod on
    /// each tab and the sound options. `Choice` needs the game's files, so the rows are those of
    /// a game with no chosen folder.
    fn game_with(switches: &'static [(&'static str, u32, &'static str)], mods: &'static [loader::ModRow]) -> Game {
        Game {
            title: "Test",
            version: "0",
            needs: "",
            command: "",
            switches,
            renderers: &[("glide", "Glide"), ("software", "Software")],
            languages: &[],
            mods,
            checks: &[],
            // The settings read the first program's name to look for the game.
            modules: &[loader::Module { file: "Drakan.exe", base: 0, sha256: "", code: "", pointers: "", name: "patch 445" }],
            table: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            theme: "",
        }
    }

    const THREE_D: loader::ModRow = loader::ModRow { file: "sound", label: "3D sound", values: &["Off", "On"], default: 1, advanced: false, hidden: false };
    const SPEAKERS: loader::ModRow = loader::ModRow { file: "speakers", label: "Speakers", values: &["Stereo", "Headphones"], default: 0, advanced: false, hidden: false };
    const VIOLENCE: loader::ModRow = loader::ModRow { file: "violence", label: "Violence", values: &["No blood", "Blood"], default: 1, advanced: false, hidden: false };
    const WIDE_VIEW: loader::ModRow = loader::ModRow { file: "wide_view", label: "Wide view", values: &["Off", "On"], default: 1, advanced: true, hidden: false };
    const SHARPER: loader::ModRow = loader::ModRow { file: "sharper", label: "graphics: Sharper edges", values: &["Off", "On"], default: 1, advanced: false, hidden: false };

    #[test]
    fn a_mod_is_on_the_tab_its_row_names() {
        let game = game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]);
        let tab_of = |index: usize| mod_label(&game, index).1;
        // The sound options are on Sound whatever their other marks, `launcher-advanced` on
        // Advanced, a `graphics:` label on Graphics, and the rest on Main.
        assert_eq!([tab_of(0), tab_of(1), tab_of(2), tab_of(3), tab_of(4)], [Tab::Sound, Tab::Sound, Tab::Main, Tab::Advanced, Tab::Graphics]);
        assert_eq!(mod_label(&game, 4).0, "Sharper edges");
    }

    #[test]
    fn every_tab_ends_with_start_and_quit_in_the_footer() {
        let game = game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]);
        let shown = tabs(&game);
        assert_eq!(shown, [Tab::Main, Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced]);
        for tab in shown {
            // With and without the main tab's patch row.
            let all = rows_for(&game, tab, tab == Tab::Main);
            assert!(all.len() > FOOTER_ROWS, "{tab:?} has rows");
            assert_eq!(all[all.len() - FOOTER_ROWS..], [Row::Start, Row::Quit], "{tab:?}");
            // Every row fits above the footer, and is tall enough for the small font.
            let mut bottom = if tab == Tab::Main { INFO_TOP + INFO_HEIGHT } else { BAR_TOP + tabs::BAR_HEIGHT };
            for index in 0..all.len() - FOOTER_ROWS {
                let [_, top, _, height] = row_area(&all, index, tab);
                assert!(top >= bottom && height >= font::ROW.height, "{tab:?} row {index}");
                bottom = top + height;
            }
            assert!(bottom <= FOOTER_TOP, "{tab:?}");
        }
    }

    #[test]
    fn graphics_has_the_renderer_and_vsync_and_sound_has_the_speaker_test() {
        let game = game_with(&[], &[THREE_D, SPEAKERS]);
        let graphics = rows_for(&game, Tab::Graphics, false);
        assert_eq!(graphics[..5], [Row::Scale, Row::Drawing, Row::Display, Row::Renderer, Row::Vsync]);
        // The original's sound options in the order of `SOUND_PAGE`, then the test.
        let sound = rows_for(&game, Tab::Sound, false);
        assert_eq!(sound[..3], [Row::Mod(0), Row::Mod(1), Row::SpeakerTest]);
        // No mod puts a row on Advanced, but skipping the launcher is always there.
        let advanced = rows_for(&game, Tab::Advanced, false);
        assert_eq!(advanced[..1], [Row::SkipLauncher]);
        assert_eq!(advanced.contains(&Row::Files), XDG_OFFERED);
        assert!(tabs(&game).contains(&Tab::Advanced));
    }

    #[test]
    fn skip_launcher_is_on_the_advanced_tab_not_the_main_one() {
        let game = game_with(&[], &[VIOLENCE]);
        assert!(!rows_for(&game, Tab::Main, false).contains(&Row::SkipLauncher));
        assert!(rows_for(&game, Tab::Advanced, false).contains(&Row::SkipLauncher));
        assert_eq!(label_of(&game, Row::SkipLauncher), "Skip launcher next time");
    }

    #[test]
    fn vsync_starts_off_and_the_row_toggles_it() {
        let game = game_with(&[], &[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert!(!settings.vsync);
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< Off >"));
        settings.vsync = !settings.vsync;
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< On >"));
        assert!(loader::settings_from_arguments(&game, &["--vsync=on".to_string()]).vsync);
    }

    #[test]
    fn the_hotkeys_tab_has_a_row_for_each_key() {
        let game = game_with(&[], &[]);
        let all = rows_for(&game, Tab::Hotkeys, false);
        assert_eq!(all.len(), hotkeys::HOTKEYS.len() + 1 + FOOTER_ROWS);
        assert_eq!(all[hotkeys::HOTKEYS.len()], Row::HotkeysReset);
        assert_eq!(label_of(&game, Row::Hotkey(0)), hotkeys::HOTKEYS[0].label);
    }

    fn choice_with_saves(ready: bool, saves: bool) -> Choice {
        let offer = aio_saves::Offer { copy: vec![std::path::PathBuf::from("one.rsg")], already: 0 };
        Choice { status: (String::new(), ready), base: None, install: None, waiting: false, problem: None, saves: saves.then(|| (offer, std::path::PathBuf::from("Saves"))) }
    }

    #[test]
    fn the_aio_saves_row_comes_after_the_game_rows_and_only_when_there_is_something_to_copy() {
        let game = game_with(&[], &[]);
        let main = rows(&game, Tab::Main, &choice_with_saves(true, true));
        assert_eq!(main[..3], [Row::Folder, Row::File, Row::AioSaves]);
        assert_eq!(label_of(&game, Row::AioSaves), aio_saves::LABEL);
        // None to copy, or a game that can't start yet: no row. Other tabs never have it.
        assert!(!rows(&game, Tab::Main, &choice_with_saves(true, false)).contains(&Row::AioSaves));
        assert!(!rows(&game, Tab::Main, &choice_with_saves(false, true)).contains(&Row::AioSaves));
        assert!(!rows(&game, Tab::Advanced, &choice_with_saves(true, true)).contains(&Row::AioSaves));
    }

    #[test]
    fn the_row_that_arrives_late_leaves_the_players_row_selected() {
        let game = game_with(&[], &[]);
        let before = rows(&game, Tab::Main, &choice_with_saves(true, false));
        let after = rows(&game, Tab::Main, &choice_with_saves(true, true));
        assert_eq!(after.len(), before.len() + 1);
        // Whatever row the player is on stays the same row, as the new one shifts the rest.
        for (index, row) in before.iter().enumerate() {
            assert_eq!(after[reselect(&after, *row, index)], *row, "{row:?}");
        }
        // A row that is gone falls back to a row that exists.
        assert!(reselect(&before, Row::AioSaves, before.len() + 5) < before.len());
    }

    fn fingerprint_of(game: &Game, settings: &Settings, tab: Tab) -> String {
        fingerprint(game, settings, &choice_with_saves(true, true), &None, tab, &tabs(game), 0, false)
    }

    #[test]
    fn the_fingerprint_lists_every_row_of_every_tab_and_no_version() {
        let game = Game { version: "9.87-beta", ..game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]) };
        let settings = loader::settings_from_arguments(&game, &[]);
        for tab in tabs(&game) {
            let text = fingerprint_of(&game, &settings, tab);
            let all = rows(&game, tab, &choice_with_saves(true, true));
            let listed: Vec<&str> = text.lines().filter_map(|line| line.strip_prefix("row: ")).collect();
            assert_eq!(listed.len(), all.len(), "{tab:?}");
            for (line, row) in listed.iter().zip(&all) {
                assert!(line.starts_with(label_of(&game, *row)), "{tab:?} {line}");
            }
            assert!(text.starts_with(&format!("tab: {}\n", tab.label())), "{tab:?}");
            assert_eq!(text.lines().filter(|line| line.starts_with("footer: ")).count(), 2, "{tab:?}");
            assert!(!text.contains("9.87"), "{tab:?} has the version");
        }
        // The main tab also has what decides the look: the tabs, the status and the theme.
        let main = fingerprint_of(&game, &settings, Tab::Main);
        assert!(main.contains("tabs: Main, Graphics, Sound, Hotkeys, Advanced\n") && main.contains("theme: ") && main.contains("title: TEST\n"));
    }

    #[test]
    fn the_fingerprint_changes_with_a_value_a_row_or_the_hint() {
        let game = game_with(&[], &[VIOLENCE]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        let before = fingerprint_of(&game, &settings, Tab::Graphics);
        assert!(before.contains("row: VSync | < Off >\n"));
        settings.vsync = !settings.vsync;
        let after = fingerprint_of(&game, &settings, Tab::Graphics);
        assert!(after.contains("row: VSync | < On >\n"));
        assert_ne!(before, after);
        // A mod's value, as Bump mapping's, shows too.
        settings.mods[0] = 0;
        assert!(fingerprint_of(&game, &settings, Tab::Main).contains("row: Violence | < No blood >\n"));
        // The row with a hotkey's key waiting differs from the one that doesn't.
        let waiting = fingerprint(&game, &settings, &choice_with_saves(true, false), &None, Tab::Hotkeys, &tabs(&game), 0, true);
        let idle = fingerprint(&game, &settings, &choice_with_saves(true, false), &None, Tab::Hotkeys, &tabs(&game), 0, false);
        assert!(waiting.contains(HOTKEY_WAITING) && !idle.contains(HOTKEY_WAITING));
    }
}
