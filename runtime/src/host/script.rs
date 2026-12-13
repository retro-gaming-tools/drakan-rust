//! Scripted input and screenshots, so a game can be driven with no display.
//!
//! `RECOMP_SCRIPT` holds steps separated by spaces: `wait:SECONDS`, `shot:NAME`
//! (written to `RECOMP_OUT`), `move:X,Y`, `click:X,Y`, `press:X,Y` and
//! `drop:X,Y` (the two halves of a click, to drag with), `key:CODE` (a virtual
//! key), `mousedown:N`, `mouseup:N`, `mousemove:DX,DY` and `wheel:NOTCHES`
//! (real mouse events, with a window), `type:TEXT` (characters, as typed),
//! `keyboard:TEXT` (typed through SDL's key and text events, `~` for a space, with a
//! window), `fps` (the
//! frame rate since the last `fps`), `stick:X,Y` (the left stick, from -1 to 1),
//! `pad:south`, `pad:east` or `pad:start` (a controller button), `trigger:rt` or
//! `trigger:lt` (a trigger pressed and released; `trigger-down:lt` and
//! `trigger-up:lt` hold and let go, for a game that polls), `peek:ADDRESS` (prints the
//! 32-bit value there, in hex), `poke:ADDRESS,VALUE` (writes one, both in hex), `answer:yes` or `answer:no` (how questions a
//! mod asks are answered, since there's no window to click) and `quit`.
//! `music`, `music:any|none|NAME`, `music-gain:LOW,HIGH`, `music-loops:LEAST`
//! and `music-record:NAME` measure, check and record DirectMusic (dmusic.rs).
//! `until-music:NAME,SECONDS` and `until-changed:SHOT,PERCENT,SECONDS` wait for the
//! game instead of the clock: until that piece plays, or the screen differs that much
//! from `shot:SHOT`; the run fails after SECONDS. `until-memory:ADDRESS[>OFFSET…]=VALUE,SECONDS`
//! (hex but SECONDS) waits until a value in the game's memory, read through pointers
//! on the way, equals VALUE. `until:NAME,SECONDS` waits for a state a port's mod
//! names with `set_condition`. `click-until:X,Y,ADDRESS[>OFFSET…]=VALUE,SECONDS` clicks
//! again every 3 s until the value is there, for a menu that shows before it takes input.
//! `until-bright:X,Y,SIZE,SECONDS` waits until `bright:X,Y,SIZE` holds.
//! With a display, as under `RECOMP_DISPLAY=1`, `stats` shows or hides the
//! frame counter, and `window:NAME` saves what the window shows, with the
//! counter or a mod's question over the picture, where `shot` saves the
//! game's frame alone.

use crate::cpu::Cpu;
use crate::host::{ddraw, gamepad};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const MK_LBUTTON: u32 = 1;

pub struct Script {
    pub steps: VecDeque<String>,
    pub next_step: Instant,
    pub output: String,
    pub fps_mark: (u64, Instant),
    /// What `host::ask` answers with no window: yes unless `answer:no` said otherwise.
    pub answer: bool,
    /// Whether the run has a script at all.
    pub scripted: bool,
    /// When the `until-…` step at the front began waiting.
    pub waiting: Option<Instant>,
    /// When `click-until:` last clicked.
    pub clicked: Option<Instant>,
    /// The game states a port's mods name for `until:NAME`, with `set_condition`.
    pub conditions: Vec<(&'static str, Condition)>,
}

/// A game state a mod can tell, such as Drakan's "no cut-scene runs".
pub type Condition = fn(&Cpu) -> bool;

/// Names a game state for the script's `until:NAME,SECONDS`. A second call
/// with the same name replaces the first.
pub fn set_condition(cpu: &mut Cpu, name: &'static str, condition: Condition) {
    let conditions = &mut cpu.host.script.conditions;
    conditions.retain(|(known, _)| *known != name);
    conditions.push((name, condition));
}

/// How often an `until-…` step looks again.
const UNTIL_POLL: Duration = Duration::from_millis(100);

/// Red plus green at least this high counts as bright for `bright:` and `until-bright:`.
const BRIGHT: u32 = 340;

/// How long `click-until:` waits for its click to count before clicking again.
const CLICK_AGAIN: Duration = Duration::from_secs(3);

impl Script {
    pub fn from_environment() -> Script {
        let text = std::env::var("RECOMP_SCRIPT").unwrap_or_default();
        Script {
            steps: text.split_whitespace().map(str::to_string).collect(),
            next_step: Instant::now(),
            output: std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string()),
            fps_mark: (0, Instant::now()),
            answer: true,
            scripted: !text.trim().is_empty(),
            waiting: None,
            clicked: None,
            conditions: Vec::new(),
        }
    }
}

fn pair(value: &str) -> (u32, u32) {
    let (x, y) = value.split_once(',').unwrap_or((value, "0"));
    (x.parse().unwrap_or(0), y.parse().unwrap_or(0))
}

/// `ADDRESS>OFFSET>OFFSET…` in hex: the value at ADDRESS, then for each offset the
/// value at what was read plus the offset. None when a pointer on the way is 0
/// (not set up yet) or the text isn't hex.
fn read_chain(cpu: &Cpu, chain: &str) -> Option<u32> {
    let mut parts = chain.split('>').map(|part| u32::from_str_radix(part, 16).ok());
    let mut value = cpu.r32(parts.next()??);
    for offset in parts {
        if value == 0 {
            return None;
        }
        value = cpu.r32(value.wrapping_add(offset?));
    }
    Some(value)
}

/// How many different colours an RGB picture has, counting up to 256.
pub(crate) fn colours(pixels: &[u8]) -> usize {
    let mut seen = std::collections::HashSet::new();
    for pixel in pixels.chunks_exact(3) {
        seen.insert((pixel[0], pixel[1], pixel[2]));
        if seen.len() >= 256 {
            break;
        }
    }
    seen.len()
}

thread_local! {
    /// Every `shot` of the run by name, for `changed:` to compare with.
    static SHOTS: std::cell::RefCell<std::collections::HashMap<String, (u32, u32, Vec<u8>)>> = Default::default();
}

fn remember(name: &str, width: u32, height: u32, pixels: &[u8]) {
    SHOTS.with(|shots| shots.borrow_mut().insert(name.to_string(), (width, height, pixels.to_vec())));
}

/// The share of pixels, from 0 to 1, that differ between two RGB pictures.
/// Pictures of different sizes differ entirely.
pub(crate) fn changed_share(a: (u32, u32, &[u8]), b: (u32, u32, &[u8])) -> f64 {
    if a.0 != b.0 || a.1 != b.1 || a.2.len() != b.2.len() || a.2.is_empty() {
        return 1.0;
    }
    let differing = a.2.chunks_exact(3).zip(b.2.chunks_exact(3)).filter(|(x, y)| x != y).count();
    differing as f64 / (a.2.len() / 3) as f64
}

/// The brightest red plus green, 0 to 510, in a square of an RGB picture from
/// its top left corner; what lies outside the picture doesn't count.
fn brightest(picture: (u32, u32, &[u8]), left: u32, top: u32, size: u32) -> u32 {
    let (width, height, pixels) = picture;
    let mut most = 0;
    for y in top..top.saturating_add(size).min(height) {
        for x in left..left.saturating_add(size).min(width) {
            let at = ((y * width + x) * 3) as usize;
            most = most.max(pixels[at] as u32 + pixels[at + 1] as u32);
        }
    }
    most
}

#[cfg(test)]
mod tests {
    #[test]
    fn brightest_looks_only_in_the_square() {
        let mut picture = [0u8; 27];
        (picture[12], picture[13]) = (200, 100);
        assert_eq!(super::brightest((3, 3, &picture), 1, 1, 2), 300);
        assert_eq!(super::brightest((3, 3, &picture), 2, 0, 3), 0);
        assert_eq!(super::brightest((3, 3, &picture), 5, 5, 4), 0);
    }

    #[test]
    fn changed_share_counts_differing_pixels() {
        let a = [0u8; 12];
        let mut b = a;
        b[3] = 9;
        assert_eq!(super::changed_share((2, 2, &a), (2, 2, &a)), 0.0);
        assert_eq!(super::changed_share((2, 2, &a), (2, 2, &b)), 0.25);
        assert_eq!(super::changed_share((2, 2, &a), (4, 1, &b)), 1.0);
    }

    #[test]
    fn read_chain_follows_pointers_and_stops_at_null() {
        let mut cpu = crate::cpu::test_cpu();
        cpu.w32(0x1000, 0x2000);
        cpu.w32(0x2010, 0x3000);
        cpu.w32(0x3004, 0x2a);
        assert_eq!(super::read_chain(&cpu, "1000"), Some(0x2000));
        assert_eq!(super::read_chain(&cpu, "1000>10>4"), Some(0x2a));
        assert_eq!(super::read_chain(&cpu, "1100>10"), None);
        assert_eq!(super::read_chain(&cpu, "zz"), None);
    }

    #[test]
    fn colours_counts_distinct_pixels() {
        assert_eq!(super::colours(&[0; 30]), 1);
        assert_eq!(super::colours(&[0, 0, 0, 1, 0, 0, 0, 0, 0]), 2);
        let many: Vec<u8> = (0..1000u32).flat_map(|i| [i as u8, (i >> 8) as u8, 0]).collect();
        assert_eq!(super::colours(&many), 256);
    }
}

/// Writes a PNG with stored blocks: it needs no compression library.
pub(crate) fn write_png(path: &str, width: u32, height: u32, pixels: &[u8]) {
    fn crc(data: &[u8]) -> u32 {
        let mut value = 0xffff_ffffu32;
        for &byte in data {
            value ^= byte as u32;
            for _ in 0..8 {
                value = if value & 1 != 0 { (value >> 1) ^ 0xedb8_8320 } else { value >> 1 };
            }
        }
        !value
    }
    fn chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        file.extend((data.len() as u32).to_be_bytes());
        let start = file.len();
        file.extend(kind);
        file.extend(data);
        let check = crc(&file[start..]);
        file.extend(check.to_be_bytes());
    }
    let mut raw = Vec::new();
    for row in pixels.chunks((width * 3) as usize) {
        raw.push(0);
        raw.extend(row);
    }
    let mut stream = vec![0x78, 1];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (index, block) in blocks.iter().enumerate() {
        stream.push(u8::from(index + 1 == blocks.len()));
        stream.extend((block.len() as u16).to_le_bytes());
        stream.extend((!(block.len() as u16)).to_le_bytes());
        stream.extend(*block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    stream.extend(((b << 16) | a).to_be_bytes());
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(width.to_be_bytes());
    header.extend(height.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    chunk(&mut file, b"IHDR", &header);
    chunk(&mut file, b"IDAT", &stream);
    chunk(&mut file, b"IEND", &[]);
    if let Err(error) = std::fs::write(path, file) {
        println!("couldn't write {path}: {error}");
    }
}

/// Runs every step that's due. Called each time the game looks for messages.
pub fn advance(cpu: &mut Cpu) {
    while Instant::now() >= cpu.host.script.next_step {
        let Some(step) = cpu.host.script.steps.pop_front() else { return };
        let (name, value) = step.split_once(':').unwrap_or((&step, ""));
        match name {
            // Taken before the game starts: see `launcher::snapshot`.
            "launcher" => {}
            "wait" => {
                let seconds: f64 = value.parse().unwrap_or(0.0);
                cpu.host.script.next_step = Instant::now() + Duration::from_secs_f64(seconds);
            }
            "shot" => match ddraw::current_frame(cpu) {
                Some((width, height, pixels)) => {
                    let path = format!("{}/{value}.png", cpu.host.script.output);
                    write_png(&path, width, height, &pixels);
                    // Checks fail a black or flat frame by this count.
                    println!("frame {} saved as {value}.png, {} colours", cpu.host.draw.frames, colours(&pixels));
                    remember(value, width, height, &pixels);
                }
                None => println!("no frame yet for {value}"),
            },
            "window" => match cpu.host.video.as_mut().and_then(|video| video.window_picture()) {
                Some((width, height, pixels)) => {
                    let path = format!("{}/{value}.png", cpu.host.script.output);
                    write_png(&path, width, height, &pixels);
                    println!("window saved as {value}.png");
                }
                None => println!("no window drawn with OpenGL for {value}"),
            },
            "stats" => crate::host::video::toggle_stats(cpu),
            "move" | "click" | "press" | "drop" => {
                let (x, y) = pair(value);
                cpu.host.pointer = (x, y);
                let position = x | (y << 16);
                // Buttons held by `mousedown` stay held, as with a real mouse.
                let held = crate::host::video::held_keys(cpu);
                cpu.host.post((WM_MOUSEMOVE, held, position));
                if name == "click" || name == "press" {
                    cpu.host.post((WM_LBUTTONDOWN, MK_LBUTTON | held, position));
                }
                if name == "click" || name == "drop" {
                    cpu.host.post((WM_LBUTTONUP, held, position));
                }
            }
            // `click-until:X,Y,ADDRESS[>OFFSET…]=VALUE,SECONDS` (hex but X, Y and
            // SECONDS): clicks, and clicks again every 3 s until the value is
            // there, such as the next menu's kind; the run fails after SECONDS.
            // A menu can show before it takes input: Drakan's main menu ignored
            // a click 2 s after it appeared when the game started slowly.
            "click-until" => {
                let mut parts = value.splitn(3, ',');
                let (x, y) = (parts.next().unwrap_or("0").parse().unwrap_or(0u32), parts.next().unwrap_or("0").parse().unwrap_or(0u32));
                let rest = parts.next().unwrap_or("");
                let (condition, seconds) = rest.rsplit_once(',').unwrap_or((rest, "60"));
                let limit = Duration::from_secs_f64(seconds.parse().unwrap_or(60.0));
                let (chain, wanted) = condition.split_once('=').unwrap_or((condition, "0"));
                let wanted = u32::from_str_radix(wanted, 16).unwrap_or(0);
                let since = *cpu.host.script.waiting.get_or_insert_with(Instant::now);
                if read_chain(cpu, chain) == Some(wanted) {
                    cpu.host.script.waiting = None;
                    cpu.host.script.clicked = None;
                    println!("click-until:{condition} after {:.1} s: ok", since.elapsed().as_secs_f64());
                    continue;
                }
                if since.elapsed() > limit {
                    println!("expect failed: click-until:{condition} not reached in {seconds} s");
                    std::process::exit(3);
                }
                if cpu.host.script.clicked.map_or(true, |at| at.elapsed() >= CLICK_AGAIN) {
                    if cpu.host.script.clicked.is_some() {
                        println!("click-until: {x},{y} again, {chain} is still {:?}", read_chain(cpu, chain));
                    }
                    cpu.host.script.clicked = Some(Instant::now());
                    cpu.host.pointer = (x, y);
                    let position = x | (y << 16);
                    let held = crate::host::video::held_keys(cpu);
                    cpu.host.post((WM_MOUSEMOVE, held, position));
                    cpu.host.post((WM_LBUTTONDOWN, MK_LBUTTON | held, position));
                    cpu.host.post((WM_LBUTTONUP, held, position));
                }
                let again = step.clone();
                cpu.host.script.steps.push_front(again);
                cpu.host.script.next_step = Instant::now() + UNTIL_POLL;
                return;
            }
            // `mousedown:N` / `mouseup:N` (1 left, 2 middle, 3 right, 4 and 5
            // the side buttons), `mousemove:DX,DY` and `wheel:NOTCHES` (positive
            // away from the player): real mouse events, as SDL delivers them,
            // through the same code as a player's. They need a window.
            "mousedown" | "mouseup" => {
                crate::host::video::script_mouse(cpu, value.parse().unwrap_or(1), name == "mousedown", 0.0, 0.0);
            }
            "mousemove" => {
                let (x, y) = value.split_once(',').unwrap_or((value, "0"));
                crate::host::video::script_mouse(cpu, 0, false, x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0));
            }
            "wheel" => crate::host::video::script_wheel(cpu, value.parse().unwrap_or(1.0)),
            // `keyboard:TEXT`: typed on a real (US) keyboard through SDL's key and text
            // events, as a player types; `~` is a space. Needs a window.
            "keyboard" => crate::host::video::script_typing(cpu, value),
            // `home`: the game's own pointer and the host's to the top left
            // corner, so that the next `move` is exact (games with DirectInput).
            "home" => {
                cpu.host.input.home();
                cpu.host.pointer = (0, 0);
            }
            "key" => {
                let code = value.parse().unwrap_or(0);
                cpu.host.post((WM_KEYDOWN, code, 0));
                // As the keyboard does: these keys are characters as well.
                if matches!(code, 8 | 9 | 13 | 27) {
                    cpu.host.post((WM_CHAR, code, 0));
                }
                cpu.host.post((WM_KEYUP, code, 0));
            }
            // `hold:CODE` and `release:CODE`: a virtual key held down over
            // several steps, such as walking forward for a while.
            "hold" => cpu.host.post((WM_KEYDOWN, value.parse().unwrap_or(0), 0)),
            "release" => cpu.host.post((WM_KEYUP, value.parse().unwrap_or(0), 0)),
            "type" => {
                for character in value.chars().filter(char::is_ascii) {
                    let code = character.to_ascii_uppercase() as u32;
                    cpu.host.post((WM_KEYDOWN, code, 0));
                    cpu.host.post((WM_CHAR, character as u32, 0));
                    cpu.host.post((WM_KEYUP, code, 0));
                }
            }
            "stick" => {
                let (x, y) = value.split_once(',').unwrap_or((value, "0"));
                gamepad::set_axis(cpu, 0, x.parse().unwrap_or(0.0));
                gamepad::set_axis(cpu, 1, y.parse().unwrap_or(0.0));
            }
            // `peek:ADDRESS[>OFFSET…]`, hex, read through pointers as `until-memory:` does.
            "peek" => match read_chain(cpu, value) {
                Some(found) => println!("peek {value} = {found:#x}"),
                None => println!("peek {value}: a null pointer on the way"),
            },
            // `expect:ADDRESS,VALUE[,MASK]`, all in hex: ends the run with an
            // error when the 32-bit value there, masked, differs, so a check
            // can prove the game reached the level or loaded the save it should.
            "expect" => {
                let mut parts = value.split(',').map(|part| u32::from_str_radix(part, 16).unwrap_or(0));
                let (at, wanted, mask) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(u32::MAX));
                let found = cpu.r32(at) & mask;
                if found != wanted & mask {
                    println!("expect failed: {at:x} holds {found:#x}, not {wanted:#x}");
                    std::process::exit(3);
                }
                println!("expect {at:x} = {found:#x}: ok");
            }
            // `pointed:POINTER,OFFSET[,VALUE]`, all in hex: the 32-bit value
            // OFFSET into what the pointer points to. With a VALUE it's an
            // `expect`, such as that the window on top is the one clicked for.
            "pointed" => {
                let parts: Vec<u32> = value.split(',').map(|part| u32::from_str_radix(part, 16).unwrap_or(0)).collect();
                let (pointer, offset) = (parts.first().copied().unwrap_or(0), parts.get(1).copied().unwrap_or(0));
                let base = cpu.r32(pointer);
                let found = if base == 0 { u32::MAX } else { cpu.r32(base + offset) };
                match parts.get(2) {
                    Some(&wanted) if wanted != found => {
                        println!("expect failed: what {pointer:x} points to holds {found:#x} at {offset:#x}, not {wanted:#x}");
                        std::process::exit(3);
                    }
                    Some(_) => println!("expect {pointer:x}->{offset:x} = {found:#x}: ok"),
                    None => println!("pointed {pointer:x}->{offset:x} = {found:#x}"),
                }
            }
            // `changed:NAME,PERCENT`: ends the run with an error unless at
            // least PERCENT of the pixels differ from the `shot:NAME` taken
            // earlier, so an animated menu doesn't pass for a new level.
            "changed" => {
                let (name, percent) = value.split_once(',').unwrap_or((value, "20"));
                let percent: f64 = percent.parse().unwrap_or(20.0);
                let earlier = SHOTS.with(|shots| shots.borrow().get(name).cloned());
                let share = match (earlier, ddraw::current_frame(cpu)) {
                    (Some((w, h, old)), Some((width, height, now))) => changed_share((w, h, &old), (width, height, &now)) * 100.0,
                    _ => 0.0,
                };
                if share < percent {
                    println!("expect failed: only {share:.1}% of the screen changed from {name}, not {percent}%");
                    std::process::exit(3);
                }
                println!("changed {share:.1}% from {name}: ok");
            }
            // `until-music:NAME,SECONDS` and `until-changed:SHOT,PERCENT,SECONDS`: wait
            // until that piece plays, or the screen differs that much from an earlier
            // shot, then go on; the run fails after SECONDS. Fixed waits made zones flaky
            // when three ran at once and the game was slower (Drakan's `pad-skip`:
            // the press came before the intro had begun).
            // `until-memory:ADDRESS[>OFFSET…]=VALUE,SECONDS`, hex but SECONDS: waits until the
            // 32-bit value equals VALUE. Each `>OFFSET` reads a pointer first and adds the
            // offset, as `pointed:` does for one, so a zone can wait on an engine's state.
            // `until:NAME,SECONDS`: waits for a game state a mod named with
            // `set_condition`, such as Drakan's `cut-scene-over`.
            // `until-bright:X,Y,SIZE,SECONDS`: waits until `bright:X,Y,SIZE` holds,
            // such as a message that shows once the player has walked somewhere.
            "until" | "until-music" | "until-changed" | "until-memory" | "until-bright" => {
                let (condition, seconds) = value.rsplit_once(',').unwrap_or((value, "60"));
                let limit = Duration::from_secs_f64(seconds.parse().unwrap_or(60.0));
                let met = if name == "until-bright" {
                    let parts: Vec<u32> = condition.split(',').map(|part| part.parse().unwrap_or(0)).collect();
                    let &[x, y, size] = &parts[..] else {
                        println!("expect failed: write until-bright:X,Y,SIZE,SECONDS");
                        std::process::exit(3);
                    };
                    ddraw::current_frame(cpu).map_or(0, |(width, height, pixels)| brightest((width, height, &pixels), x, y, size)) >= BRIGHT
                } else if name == "until" {
                    let found = cpu.host.script.conditions.iter().find(|(known, _)| *known == condition).map(|(_, test)| *test);
                    let Some(test) = found else {
                        println!("expect failed: no mod tells the state until:{condition}");
                        std::process::exit(3);
                    };
                    test(cpu)
                } else if name == "until-memory" {
                    let (chain, wanted) = condition.split_once('=').unwrap_or((condition, "0"));
                    let wanted = u32::from_str_radix(wanted, 16).unwrap_or(0);
                    read_chain(cpu, chain) == Some(wanted)
                } else if name == "until-music" {
                    crate::host::dmusic::playing_name(cpu).as_deref() == Some(condition)
                } else {
                    let (shot, percent) = condition.split_once(',').unwrap_or((condition, "20"));
                    let percent: f64 = percent.parse().unwrap_or(20.0);
                    let earlier = SHOTS.with(|shots| shots.borrow().get(shot).cloned());
                    match (earlier, ddraw::current_frame(cpu)) {
                        (Some((w, h, old)), Some((width, height, now))) => changed_share((w, h, &old), (width, height, &now)) * 100.0 >= percent,
                        _ => false,
                    }
                };
                let since = *cpu.host.script.waiting.get_or_insert_with(Instant::now);
                if met {
                    cpu.host.script.waiting = None;
                    println!("{name}:{condition} after {:.1} s: ok", since.elapsed().as_secs_f64());
                } else if since.elapsed() > limit {
                    println!("expect failed: {name}:{condition} not reached in {seconds} s");
                    std::process::exit(3);
                } else {
                    let again = step.clone();
                    cpu.host.script.steps.push_front(again);
                    cpu.host.script.next_step = Instant::now() + UNTIL_POLL;
                    return;
                }
            }
            // `bright:X,Y,SIZE`: ends the run with an error unless something
            // bright is drawn in that square, such as the mouse pointer where
            // the mouse is on a dark screen.
            "bright" => {
                let parts: Vec<u32> = value.split(',').map(|part| part.parse().unwrap_or(0)).collect();
                let &[x, y, size] = &parts[..] else {
                    println!("expect failed: write bright:X,Y,SIZE");
                    std::process::exit(3);
                };
                let found = ddraw::current_frame(cpu).map_or(0, |(width, height, pixels)| brightest((width, height, &pixels), x, y, size));
                if found < BRIGHT {
                    println!("expect failed: nothing bright at {x},{y} (red + green {found})");
                    std::process::exit(3);
                }
                println!("expect bright at {x},{y} = {found}: ok");
            }
            // Writes a 32-bit value, both in hex, such as a level number, so a
            // check can start where the game would otherwise take hours to reach.
            "poke" => {
                let (at, wanted) = value.split_once(',').unwrap_or((value, "0"));
                let (at, wanted) = (u32::from_str_radix(at, 16).unwrap_or(0), u32::from_str_radix(wanted, 16).unwrap_or(0));
                cpu.w32(at, wanted);
                println!("poke {at:x} = {wanted:#x}");
            }
            "trigger" | "trigger-down" | "trigger-up" => {
                let axis = if value == "lt" { gamepad::AXIS_LEFT_TRIGGER } else { gamepad::AXIS_RIGHT_TRIGGER };
                println!("{name} {value} at {:?}", cpu.host.pointer);
                if name != "trigger-up" {
                    gamepad::set_axis(cpu, axis, 1.0);
                }
                if name != "trigger-down" {
                    gamepad::set_axis(cpu, axis, 0.0);
                }
            }
            // A controller button held down and let go, by SDL's number, for
            // pressing two at once (Back with a shoulder).
            "pad-down" | "pad-up" => {
                let button = value.parse::<u8>().unwrap_or(0);
                println!("{name} {button}");
                gamepad::set_button(cpu, button, name == "pad-down");
            }
            "pad" => {
                let button = match value {
                    "east" => gamepad::BUTTON_EAST,
                    "start" => gamepad::BUTTON_START,
                    "north" => gamepad::BUTTON_NORTH,
                    // Any other button by SDL's number (11 is the D-pad's up).
                    number if number.parse::<u8>().is_ok() => number.parse().unwrap_or(0),
                    _ => gamepad::BUTTON_SOUTH,
                };
                println!("pad {value} at {:?}", cpu.host.pointer);
                gamepad::set_button(cpu, button, true);
                gamepad::set_button(cpu, button, false);
            }
            "f9" => {
                cpu.host.f9_presses += 1;
            }
            "f8" => {
                cpu.host.f8_presses += 1;
            }
            "music" | "music-gain" | "music-loops" | "music-record" => crate::host::dmusic::script_step(cpu, name, value),
            // Presses one of the port's hotkeys, by its name in `host/hotkeys.rs`.
            "hotkey" => crate::host::video::script_hotkey(cpu, value),
            "audio" => {
                let three_d = cpu.host.audio.report_3d();
                println!("sound peak {:.3}, music peak {:.3}, {three_d}", cpu.host.audio.peak, cpu.host.audio.peak_music);
                cpu.host.audio.peak = 0.0;
                cpu.host.audio.peak_music = 0.0;
                for line in cpu.host.audio.report_playing() {
                    println!("{line}");
                }
            }
            // `sound-record:NAME`: records the sound mix to NAME.wav in the output folder.
            "sound-record" => {
                let path = std::path::Path::new(&cpu.host.script.output).join(format!("{value}.wav"));
                match cpu.host.audio.record(&path) {
                    Ok(()) => println!("sound: recording to {value}.wav"),
                    Err(error) => {
                        println!("expect failed: can't record sound to {value}.wav: {error}");
                        std::process::exit(3);
                    }
                }
            }
            // `audio-3d:LOW,HIGH[,CHANNEL]`: the loudest 3D sound since the last
            // such step is in that range; CHANNEL (0 front left, 1 front right,
            // 2 centre, 4 rear left, 5 rear right) names one, else all count.
            "audio-3d" => {
                let mut parts = value.split(',');
                let mut number = || parts.next().map(|part| part.parse::<f32>().unwrap_or(f32::NAN));
                let (low, high) = (number().unwrap_or(f32::NAN), number().unwrap_or(f32::NAN));
                let channel = number().map(|channel| channel as usize);
                let peak = cpu.host.audio.take_peak_3d(channel);
                let of = channel.map_or(String::new(), |channel| format!(" in channel {channel}"));
                if !(low..=high).contains(&peak) {
                    println!("expect failed: the 3D sound's peak{of} is {peak:.4}, not {low} to {high}");
                    std::process::exit(3);
                }
                println!("expect 3D sound peak{of} {peak:.4}: ok");
            }
            // `audio-level:LOW,HIGH`: the level of the 3D sounds since the last
            // `audio` or `audio-level` step, in dB (see `Spatial::take_level`), is in that range.
            "audio-level" => {
                let mut parts = value.split(',').map(|part| part.parse::<f64>().unwrap_or(f64::NAN));
                let (low, high) = (parts.next().unwrap_or(f64::NAN), parts.next().unwrap_or(f64::NAN));
                let level = cpu.host.audio.take_level_3d();
                match level {
                    Some(level) if (low..=high).contains(&level) => println!("expect 3D sound level {level:.1} dB: ok"),
                    other => {
                        println!("expect failed: the 3D sound's level is {}, not {low} to {high} dB", other.map_or("silent".to_string(), |level| format!("{level:.1} dB")));
                        std::process::exit(3);
                    }
                }
            }
            // `audio-room:LOW,HIGH`: the most 3D sounds sent into EAX's room at once
            // since the last such step is in that range (0,0 with EAX off).
            "audio-room" => {
                let mut parts = value.split(',').map(|part| part.parse::<usize>().unwrap_or(usize::MAX));
                let (low, high) = (parts.next().unwrap_or(usize::MAX), parts.next().unwrap_or(usize::MAX));
                let most = cpu.host.audio.take_room_voices();
                if !(low..=high).contains(&most) {
                    println!("expect failed: {most} sounds in the room at most, not {low} to {high}");
                    std::process::exit(3);
                }
                println!("expect sounds in the room: {most}: ok");
            }
            "fps" => {
                let frames = cpu.host.draw.frames + cpu.host.glide.as_ref().map_or(0, |glide| glide.frames);
                let (last_frames, last_time) = std::mem::replace(&mut cpu.host.script.fps_mark, (frames, Instant::now()));
                let seconds = last_time.elapsed().as_secs_f64();
                println!("{:.1} frames a second", (frames - last_frames) as f64 / seconds);
                if let Some(glide) = cpu.host.glide.as_mut() {
                    let [drawing, flat, locks] = std::mem::take(&mut glide.spent);
                    println!("{:.0}% of the time drawing, {:.0}% on 2D, {:.1} 2D locks a frame", drawing / seconds * 100.0, flat / seconds * 100.0, locks / (frames - last_frames).max(1) as f64);
                    println!("longest frame {:.0} ms", std::mem::take(&mut glide.longest_frame) * 1000.0);
                    if glide.gpu.is_some() {
                        let counts = std::mem::take(&mut glide.counts);
                        let per_frame = |value: f64| value / (frames - last_frames).max(1) as f64;
                        println!(
                            "a frame on the card: {:.0} draws ({:.0} with the same settings as the one before), {:.0} triangles, {:.1} textures sent, {:.0} KB sent, {:.2} reads",
                            per_frame(counts.draws as f64),
                            per_frame(counts.same_state as f64),
                            per_frame(counts.triangles as f64),
                            per_frame(counts.texture_uploads as f64),
                            per_frame(counts.bytes as f64 / 1024.0),
                            per_frame(counts.reads as f64)
                        );
                    }
                }
                let waited = std::mem::take(&mut cpu.host.waited);
                let presented = std::mem::take(&mut cpu.host.presented);
                println!("{:.0}% asleep, {:.0}% putting frames on screen", waited / seconds * 100.0, presented / seconds * 100.0);
                // How evenly frames reached the screen, which an average hides.
                let mut shown = std::mem::take(&mut cpu.host.shown_frames);
                if !shown.is_empty() {
                    shown.sort_by(f32::total_cmp);
                    let at = |share: f32| shown[((shown.len() - 1) as f32 * share) as usize];
                    println!(
                        "frames shown {:.1} ms apart in the middle, 10% to 90% {:.1} to {:.1}, 1% {:.1}, longest {:.1}",
                        at(0.5), at(0.1), at(0.9), at(0.99), shown[shown.len() - 1]
                    );
                }
            }
            "profile" => {
                cpu.hits.clear();
                cpu.profiling = true;
            }
            "hits" => {
                cpu.profiling = false;
                let low: u32 = u32::from_str_radix(value, 16).unwrap_or(0);
                let mut hits: Vec<(u32, u64)> = cpu.hits.iter().map(|(a, n)| (*a, *n)).filter(|(a, _)| *a >= low && *a < low + 0x0100_0000).collect();
                hits.sort();
                for (address, count) in hits {
                    println!("hit {:06x} {count}", address - low + 0x40_0000);
                }
            }
            "answer" => cpu.host.script.answer = value != "no",
            "quit" => {
                println!("the script ended the run");
                std::process::exit(0);
            }
            _ => println!("unknown script step: {step}"),
        }
    }
}
