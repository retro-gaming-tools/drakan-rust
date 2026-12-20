//! The speaker test (the launcher's advanced page, or `--speaker-test`): beeps
//! on each speaker of the chosen layout in turn, then a noise OpenAL Soft
//! carries once round the listener (`recomp-audio3d`). The page lights the
//! speaker that should be heard, and what the sound device offers goes to
//! `<program>.log`.
//!
//! The layout is `--speakers=stereo`, `headphones` or `surround` (5.1, the
//! default for now: the launcher's Speakers row will choose it).

use super::*;
use crate::host::audio::Output;
use recomp_audio3d::speaker_test::{Phase, SpeakerTest};
use recomp_audio3d::{Layout, RATE};

/// Frames put in the stream at a time, and how far ahead of the device.
const CHUNK: usize = 735;
const PANEL: [f32; 4] = [MARGIN, 36.0, WIDTH - 2.0 * MARGIN, 174.0];
/// The text under the title: where it starts, how far apart its lines are, and
/// the most there are (three messages of two lines each).
const LINES_TOP: f32 = PANEL[1] + 18.0;
const LINE_STEP: f32 = font::SMALL.height;
const MOST_LINES: usize = 6;
/// The line saying what plays, and the listener in the middle.
const DOING_Y: f32 = 127.0;
const YOU_Y: f32 = 175.0;

/// What the page says when the device offers fewer channels than the layout has.
fn too_few(offered: usize, layout: Layout) -> String {
    format!("The system offers {offered} channels: {} needs {}. Check its sound settings.", layout_name(layout), layout.channels())
}

fn say(text: &str) {
    println!("speaker test: {text}");
    crate::host::patch445::log_line(&format!("speaker test: {text}"));
}

/// The layout asked for on the command line, with `--speakers=` or the
/// launcher row's own `--mod=speakers:VALUE`; 5.1 without either.
pub(super) fn wanted_layout() -> Layout {
    let arguments: Vec<String> = std::env::args().collect();
    let asked = arguments.iter().find_map(|argument| argument.strip_prefix("--speakers=").or_else(|| argument.strip_prefix("--mod=speakers:")).map(str::to_ascii_lowercase));
    match asked.as_deref() {
        Some("stereo" | "0") => Layout::Stereo,
        Some("headphones" | "1") => Layout::Headphones,
        _ => Layout::Surround,
    }
}

/// The layout of a value of the launcher's *Speakers* row (Stereo, Headphones,
/// Surround 5.1), with *A3D* on, which gives two speakers the HRTF as it does in
/// the game (`layout_for` in `host/audio/spatial.rs`).
pub(super) fn layout_of_choice(choice: usize, a3d: bool) -> Layout {
    match choice {
        0 if a3d => Layout::Headphones,
        0 => Layout::Stereo,
        1 => Layout::Headphones,
        _ => Layout::Surround,
    }
}

/// The layout the settings name: the *Speakers* row with *A3D*, or `wanted_layout`
/// for a game with no such row.
pub(super) fn layout_of_settings(game: &Game, settings: &super::Settings) -> Layout {
    let value = |file: &str| game.mods.iter().position(|row| row.file == file).map(|index| settings.mods[index]);
    match value("speakers") {
        Some(choice) => layout_of_choice(choice, value("a3d") == Some(1)),
        None => wanted_layout(),
    }
}

/// The speakers' places on the page, in `speakers`' order: as in the room,
/// with the listener in the middle.
fn boxes(layout: Layout) -> Vec<[f32; 4]> {
    match layout {
        Layout::Surround => vec![
            [22.0, 140.0, 90.0, 16.0],
            [208.0, 140.0, 90.0, 16.0],
            [115.0, 140.0, 90.0, 16.0],
            [115.0, 158.0, 90.0, 16.0],
            [22.0, 190.0, 90.0, 16.0],
            [208.0, 190.0, 90.0, 16.0],
        ],
        Layout::Quad => vec![[34.0, 144.0, 100.0, 20.0], [186.0, 144.0, 100.0, 20.0], [34.0, 189.0, 100.0, 20.0], [186.0, 189.0, 100.0, 20.0]],
        Layout::Stereo | Layout::Headphones | Layout::Matrix => vec![[34.0, 144.0, 100.0, 20.0], [186.0, 144.0, 100.0, 20.0]],
    }
}

/// Where each speaker that takes a placed sound is, in degrees clockwise from
/// ahead, as OpenAL Soft draws for the layout.
fn places(layout: Layout) -> Vec<(usize, f32)> {
    match layout {
        Layout::Surround => vec![(0, -30.0), (1, 30.0), (2, 0.0), (4, -110.0), (5, 110.0)],
        Layout::Quad => vec![(0, -45.0), (1, 45.0), (2, -135.0), (3, 135.0)],
        Layout::Stereo | Layout::Headphones | Layout::Matrix => vec![(0, -90.0), (1, 90.0)],
    }
}

/// The speaker nearest to a direction of the circling noise.
fn nearest(layout: Layout, degrees: f32) -> usize {
    let apart = |from: f32| (degrees - from + 180.0).rem_euclid(360.0) - 180.0;
    places(layout).into_iter().min_by(|a, b| apart(a.1).abs().total_cmp(&apart(b.1).abs())).map_or(0, |(speaker, _)| speaker)
}

fn renderer_line(test: &SpeakerTest) -> String {
    match test.renderer() {
        Ok(version) => format!("3D: OpenAL {version}"),
        Err(problem) => format!("No 3D sound: {problem}"),
    }
}

/// What the layout is called on the page and in the log.
fn layout_name(layout: Layout) -> &'static str {
    match layout {
        Layout::Surround => "5.1 surround",
        Layout::Quad => "four speakers",
        Layout::Headphones => "headphones",
        Layout::Stereo | Layout::Matrix => "stereo",
    }
}

/// The speaker to light at a frame, and the line under the title.
fn showing(test: &SpeakerTest, frame: u64) -> (Option<usize>, String) {
    match test.phase_at(frame).0 {
        Phase::Speaker(speaker) => (Some(speaker), format!("Beeps: {}", test.speakers()[speaker])),
        Phase::Circle(degrees) => (Some(nearest(test.layout(), degrees)), "Noise going round, clockwise".to_string()),
        Phase::Pause => (None, String::new()),
    }
}

fn page(sdl: &Sdl, game: &Game, test: &SpeakerTest, lines: &[(String, bool)], frame: u64, leave: &str) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    // A flat panel: the themes' `panel` is a button, glossy over its top half in Drakan's.
    sdl.rect(PANEL, theme().panel, true);
    sdl.rect(PANEL, shade(theme().border, -45), false);
    let left = MARGIN + 4.0;
    sdl.write(left, PANEL[1] + 2.0, &format!("Speaker test: {}", layout_name(test.layout())), theme().value);
    let mut y = LINES_TOP;
    for (line, bad) in lines {
        for part in wrap(line, SMALL_LONGEST).into_iter().take(2) {
            sdl.write_small(left, y, &part, if *bad { theme().bad } else { theme().text });
            y += LINE_STEP;
        }
    }
    let (lit, doing) = showing(test, frame);
    sdl.write_small((WIDTH - font::SMALL.text_width(&doing)) / 2.0, DOING_Y, &doing, theme().value);
    for (speaker, area) in boxes(test.layout()).iter().enumerate() {
        let chosen = lit == Some(speaker);
        sdl.panel(*area, chosen);
        let label = test.speakers()[speaker];
        let [x, y, width, height] = *area;
        sdl.write_small(x + (width - font::SMALL.text_width(label)) / 2.0, y + (height - font::SMALL.height) / 2.0, label, theme().text);
    }
    sdl.write_small((WIDTH - font::SMALL.text_width("You")) / 2.0, YOU_Y, "You", theme().dim);
    let hint = format!("Esc, B or a click: {leave}");
    sdl.write_small((WIDTH - font::SMALL.text_width(&hint)) / 2.0, HEIGHT - 22.0, &hint, theme().dim);
}

/// With no device (`RECOMP_HEADLESS`): one round, each part's loudest samples.
fn headless(mut test: SpeakerTest) -> i32 {
    let circle = test.has_circle();
    let channels = test.layout().channels();
    say(&format!("layout: {} ({channels} channels)", layout_name(test.layout())));
    let mut frame = 0;
    while frame < test.round_frames() {
        let (phase, left) = test.phase_at(frame);
        // The circle in quarters, each from one speaker to the next.
        let frames = match phase {
            Phase::Circle(_) => left.min(RATE as u64 * 3 / 2),
            _ => left,
        };
        let mut out = vec![0.0f32; frames as usize * channels];
        test.fill(&mut out);
        let mut peaks = vec![0.0f32; channels];
        for samples in out.chunks_exact(channels) {
            for (peak, sample) in peaks.iter_mut().zip(samples) {
                *peak = peak.max(sample.abs());
            }
        }
        let name = match phase {
            Phase::Speaker(speaker) => format!("beeps on {}", test.speakers()[speaker]),
            Phase::Circle(degrees) => format!("noise from {degrees:.0} degrees"),
            Phase::Pause => String::new(),
        };
        if !name.is_empty() {
            let peaks: Vec<String> = peaks.iter().map(|peak| format!("{peak:.2}")).collect();
            say(&format!("{name}: peaks {}", peaks.join(" ")));
        }
        frame += frames;
    }
    if circle { 0 } else { 1 }
}

/// `--speaker-test`: the test in its own window, until the player leaves it.
/// Returns the exit code.
pub fn run(game: &Game) -> i32 {
    // `--speakers=` names the layout; without it the saved settings do (the *Speakers*
    // and *A3D* rows, which `--mod=` can set too), as the launcher's test does.
    let layout = if std::env::args().any(|argument| argument.starts_with("--speakers=")) {
        wanted_layout()
    } else {
        let arguments: Vec<String> = std::env::args().skip(1).collect();
        let mut settings = crate::loader::settings_from_arguments(game, &arguments);
        super::load(game, &mut settings, true);
        layout_of_settings(game, &settings)
    };
    if std::env::var_os("RECOMP_HEADLESS").is_some() {
        let test = SpeakerTest::with_layout(layout);
        say(&renderer_line(&test));
        return headless(test);
    }
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        say(&format!("no window: {}", sdl_error()));
        return 1;
    };
    play(&sdl, game, "quit", layout);
    sdl.close();
    0
}

/// `text` with the letters the launcher's font lacks written plainly, such as a
/// German device name's "Kopfhörer" as "Kopfhoerer"; anything else it lacks is
/// a "?".
fn plain_letters(text: &str) -> String {
    text.chars()
        .map(|letter| match letter {
            'ä' => "ae".to_string(),
            'ö' => "oe".to_string(),
            'ü' => "ue".to_string(),
            'Ä' => "Ae".to_string(),
            'Ö' => "Oe".to_string(),
            'Ü' => "Ue".to_string(),
            'ß' => "ss".to_string(),
            'é' | 'è' | 'ê' => "e".to_string(),
            'á' | 'à' | 'â' => "a".to_string(),
            letter if letter.is_ascii() => letter.to_string(),
            _ => "?".to_string(),
        })
        .collect()
}

/// Plays the test in an open window until the player leaves it, which the
/// page's hint calls `leave`.
pub(super) fn play(sdl: &Sdl, game: &Game, leave: &str, layout: Layout) {
    let mut test = SpeakerTest::with_layout(layout);
    let channels = test.layout().channels();
    let frame_bytes = channels * std::mem::size_of::<f32>();
    let ahead_bytes = RATE as usize / 8 * frame_bytes;
    let renderer = renderer_line(&test);
    say(&format!("{}, {channels} channels", layout_name(test.layout())));
    say(&renderer);
    let circle = test.has_circle();
    let output = Output::open(channels as u32);
    let mut lines = Vec::new();
    match &output {
        Ok(output) => {
            say(&output.describe());
            lines.push((format!("Device: {} ({})", plain_letters(&output.device), output.driver), false));
            match output.offered {
                Some((offered, _)) if (offered as usize) < channels => {
                    lines.push((too_few(offered as usize, test.layout()), true))
                }
                Some((offered, rate)) => lines.push((format!("The system offers {offered} channels at {rate} Hz."), false)),
                None => lines.push(("The system didn't say how many channels it offers.".to_string(), false)),
            }
        }
        Err(problem) => {
            say(problem);
            lines.push((problem.clone(), true));
        }
    }
    lines.push((renderer, !circle));
    let started = std::time::Instant::now();
    let mut chunk = vec![0.0f32; CHUNK * channels];
    let mut sent: u64 = 0;
    let mut event = Event([0; 128]);
    loop {
        while unsafe { (sdl.poll)(&mut event) } {
            match event.u32_at(0) {
                EVENT_QUIT | EVENT_MOUSE_BUTTON_DOWN => return,
                EVENT_KEY_DOWN if event.u32_at(28) == KEY_ESCAPE => return,
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                }
                EVENT_GAMEPAD_BUTTON_DOWN if matches!(event.0[20], BUTTON_EAST | BUTTON_START) => return,
                _ => {}
            }
        }
        let heard = match &output {
            Ok(output) => {
                while output.queued_bytes() < ahead_bytes {
                    test.fill(&mut chunk);
                    output.put(&chunk);
                    sent += CHUNK as u64;
                }
                sent.saturating_sub((output.queued_bytes() / frame_bytes) as u64)
            }
            Err(_) => (started.elapsed().as_secs_f64() * RATE as f64) as u64,
        };
        page(sdl, game, &test, &lines, heard, leave);
        unsafe { (sdl.present)(sdl.renderer) };
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    }
}

/// The `speakers:NAME` script step: the page with the first speaker lit, saved
/// as NAME.png, with a made-up device so that it shows without one.
pub(super) fn picture(game: &Game, name: &str) {
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        println!("no window for the speaker test's picture");
        return;
    };
    let test = SpeakerTest::with_layout(wanted_layout());
    let lines = [
        // Long ones, so that the picture shows the page at its fullest.
        ("Device: Ryzen HD Audio Controller Analog Stereo (pipewire)".to_string(), false),
        (too_few(2, Layout::Surround), true),
        (renderer_line(&test), !test.has_circle()),
    ];
    TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
    page(&sdl, game, &test, &lines, 0, "back");
    save_picture(&sdl, name);
    TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
    sdl.close();
}

#[cfg(test)]
mod tests {
    use super::*;
    use recomp_audio3d::speaker_test::speakers;

    #[test]
    fn the_speaker_tests_text_and_boxes_stay_clear_of_each_other() {
        let small = font::SMALL.height;
        assert!(LINES_TOP >= PANEL[1] + 2.0 + font::NORMAL.height, "under the title");
        assert!(LINE_STEP >= small, "the lines of text overlap");
        assert!(LINES_TOP + MOST_LINES as f32 * LINE_STEP <= DOING_Y, "the text runs into what's playing");
        for layout in [Layout::Stereo, Layout::Headphones, Layout::Surround, Layout::Quad] {
            let boxes = boxes(layout);
            for (index, [x, y, width, height]) in boxes.iter().copied().enumerate() {
                assert!(y >= DOING_Y + small && height >= small && y + height <= PANEL[1] + PANEL[3], "{layout:?}");
                assert!(y + height <= YOU_Y || y >= YOU_Y + small || x + width <= (WIDTH - font::SMALL.text_width("You")) / 2.0 || x >= (WIDTH + font::SMALL.text_width("You")) / 2.0, "{layout:?}");
                for other in &boxes[index + 1..] {
                    assert!(x + width <= other[0] || other[0] + other[2] <= x || y + height <= other[1] || other[1] + other[3] <= y, "{layout:?}");
                }
            }
        }
    }

    #[test]
    fn the_warning_of_too_few_channels_is_shown_whole() {
        for layout in [Layout::Surround, Layout::Quad] {
            for offered in 1..layout.channels() {
                assert!(wrap(&too_few(offered, layout), SMALL_LONGEST).len() <= 2, "{}", too_few(offered, layout));
            }
        }
    }

    #[test]
    fn the_test_is_of_the_layout_the_rows_name() {
        assert_eq!(layout_of_choice(0, false), Layout::Stereo);
        assert_eq!(layout_of_choice(1, false), Layout::Headphones);
        assert_eq!(layout_of_choice(2, false), Layout::Surround);
        // A3D puts two speakers' sounds through the HRTF, in the game and here.
        assert_eq!(layout_of_choice(0, true), Layout::Headphones);
        assert_eq!(layout_of_choice(2, true), Layout::Surround);
    }

    #[test]
    fn a_device_name_with_umlauts_is_shown_in_plain_letters() {
        assert_eq!(plain_letters("Kopfhörer (Realtek)"), "Kopfhoerer (Realtek)");
        assert_eq!(plain_letters("Lautsprecher Größe Ü"), "Lautsprecher Groesse Ue");
        assert_eq!(plain_letters("Headset 日本"), "Headset ??");
    }

    #[test]
    fn the_circling_noise_lights_the_speaker_it_is_nearest_to() {
        // 5.1: front left, centre, front right, surround right, surround left.
        assert_eq!(nearest(Layout::Surround, -30.0), 0);
        assert_eq!(nearest(Layout::Surround, 2.0), 2);
        assert_eq!(nearest(Layout::Surround, 40.0), 1);
        assert_eq!(nearest(Layout::Surround, 120.0), 5);
        assert_eq!(nearest(Layout::Surround, 180.0 + 40.0), 4, "behind, left of the middle");
        assert_eq!(nearest(Layout::Surround, 350.0), 2, "just left of ahead is the centre or front left, never the sides");
        // Stereo: the side the sound is on.
        assert_eq!(nearest(Layout::Stereo, -45.0), 0);
        assert_eq!(nearest(Layout::Stereo, 135.0), 1);
    }

    #[test]
    fn every_layout_has_a_box_and_a_name_for_each_speaker() {
        for layout in [Layout::Stereo, Layout::Headphones, Layout::Surround, Layout::Quad] {
            assert_eq!(boxes(layout).len(), speakers(layout).len(), "{layout:?}");
            assert!(places(layout).iter().all(|(speaker, _)| *speaker < speakers(layout).len()), "{layout:?}");
        }
        // Each box sits inside the panel.
        for area in boxes(Layout::Surround) {
            assert!(area[0] >= PANEL[0] && area[0] + area[2] <= PANEL[0] + PANEL[2] && area[1] + area[3] <= PANEL[1] + PANEL[3], "{area:?}");
        }
    }
}
