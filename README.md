# Drakan: Order of the Flame, recompiled

A native Windows and Linux version of Drakan: Order of the Flame, made by translating the game's original Windows program statically into Rust, on a new runtime built on SDL3. The version is in `VERSION`, and releases are at https://github.com/retro-gaming-tools/drakan-rust/releases.

The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**No game data is included.** You need Drakan: Order of the Flame with the official patch 445 (English, German, French or Italian; Spanish already patched). The program reads the game's files from your copy when it starts, and checks every program file by SHA-256 before it runs.

## Enhancements

- **Widescreen**: Hor+, so a wide or 16:10 screen shows more at the sides instead of cutting the top and bottom.
- **Any resolution** from 640 x 480 to 3840 x 2160, at up to 60 frames a second.
- **Scaled HUD, menus and map**: the HUD and menus grow with the resolution, and the map keeps its shape.
- **Controller support**: a full twin-stick layout without set-up, quick save and load included, and every button can be changed in the game ([controls](#controller)).
- **3D sound, EAX and A3D** brought back with OpenAL Soft: sounds placed round you, with stereo, headphones (HRTF) or 5.1 surround, the echo of caves and halls, and a speaker test ([sound](#sound)).
- **Native on Windows and Linux** (AppImage): no Wine, compatibility settings or Direct3D wrappers.
- **Easy installation**: the port installs the game with patch 445 from your retail CD or a disc image.
- **A launcher** in the look of the game, which finds and checks your game files.
- **VSync on or off**, in the launcher's Graphics tab or with F7 while you play.
- **Anti-aliasing** (2x, 4x or 8x; **F6** steps through it while you play) and **bump mapping**, on the launcher's Graphics tab.
- **Crashes of the original fixed**: with bump mapping on, the ice on a frozen Arokh shows and the game no longer crashes when he shatters; leaving the difficulty screen, and something aiming at Rynn when she's gone, no longer crash it either. UCyborg's unofficial AiO patch fixed these first and showed where to look, with thanks; the port's fixes are written from scratch.
- **Saves of the AiO patch** can be copied into the game's `Saves` folder from the launcher's *Main* tab.
- **Fog distance up to 200%**: the *Max Fog Distance* bar in the game's Options > Graphics page reaches 200% instead of 100%, as in the AiO and Community Patches (the original's "foghack" cheat). Up to 100% nothing changes. Above it the level's own fog limit is ignored; the stock levels' visibility data stops at 100%, so geometry may pop into view at the far edge there, and the AiO patch notes that frames cost more in busy scenes (the Community Patch's levels have data for 200%). The label beside the bar shows the whole percent, where the original's reads one too low (39% for 40%). Not compared with the Community Patch.
- **Player-made levels**: a row on the launcher's *Main* tab turns on the game's own developer mode, so that New Game lists every level under the game folder by its title (the Community Patch's added levels, Mountain World Sandbox) and starts the one you pick.
- **Brightness**: the *Brightness/Gamma* bar in the game's Options > Graphics page works, in a window too. The game starts at 1.20, a little brighter than its plain picture; set it to 1.00 for that.
- **Lens flares fixed**: the game's check of what hides a flare read an empty depth buffer, so every flare counted as hidden. It reads the real depth now (with *Lens Flares* on in the game's graphics options). Not compared with the original.

## The launcher

![The launcher](release/launcher.png)

The launcher opens before the game. Your choices are saved in `drakan-rust.settings.ini` beside the program (beside the `.AppImage` file on Linux), and `--play` on the command line skips the launcher.

The settings are on tabs along the top: **Main**, **Graphics**, **Sound**, **Hotkeys** and **Advanced**. Change tab with LB and RB on a controller, Q and E, Page Up and Page Down, Ctrl+Tab (with Shift to go back), or a click on the tab. Escape or B goes back to *Main*, and leaves the launcher from there. *Start game* and *Quit* stay at the bottom of every tab.

**Main**

- **Game files** (information only): where your copy of the game is, and which version was found, or what's missing.
- **Choose folder...**: pick a folder in a dialog. You can also drop a folder or disc image onto the window.
- **Choose a disc image or game file**: pick any file of the game, a disc image, or the CD itself.
- **Add patch 445**: shown only for an unpatched retail disc or folder. Pick `drak445english.zip`, `drak445german.zip`, `drak445french.zip` or `drak445italian.zip` (or the `data1.cab` inside it), or drop it on the window; the port installs the game with the patch from your disc and that file. The port never downloads anything.
- **Copy saves from the AiO patch**: shown only when the game can start and saves made with UCyborg's AiO patch are in `Documents\My Games\Drakan\Saves` (on Linux also in a Wine prefix's Documents, or in a Steam Proton prefix's, if Steam is in `~/.steam/steam`, `~/.local/share/Steam` or its Flatpak folder; a Steam library on another disk isn't searched) that the game's own `Saves` folder doesn't have yet. It copies them there, never replaces a save of the same name, and leaves the AiO folder as it was. The row goes once none are left to copy. The search runs while the launcher is open, so on a machine with many Steam prefixes the row can appear a moment after the launcher does.
- **Player-made levels (developer mode)**: *Off* (the default) or *On*. On turns on the game's developer mode: New Game opens a list of every level (`.lvl` file) under the game folder, headed "LoadGame", and a double-click starts one. It mixes in the main game's levels and the multiplayer maps, which aren't made to be played alone (the one tried, "Alwarren of Death (air)", went back to the menu). There is no difficulty screen then (the original shows it when you hold Ctrl while clicking New Game; not tried here), and the main menu has no landscape behind it. Rynn starts the main game's Alwarren with empty hands and an empty inventory, so she can't attack there. The game's developer commands, which only work in this mode, do nothing unless you bind a key to them.
- **Violence**: *Blood and gibs* (the default), *Blood, no gibs*, *No blood*, or *Game setting* (whatever the game's own options say).

**Graphics**

![The graphics tab](release/launcher-graphics.png)

- **Display**: *Window* or *Fullscreen*. The resolution is picked in the game's own Options > Graphics page.
- **VSync**: *Off* by default; *On* shows each picture at the screen's refresh, so none is torn. The same as F7 in the game.
- **Anti-aliasing**: *Off* (the default), *2x*, *4x* or *8x*: smooths the jagged edges of Rynn, buildings, fences and the landscape (not the leaves of trees, which the textures draw with blocky edges and the game blends), at the cost of speed and video memory (most at 8x and high resolutions). Your graphics card may offer fewer samples than you ask for; the log (`drakan-rust.log`) says how many it gave. **F6** in the game steps through the levels (off, 2x, 4x, 8x) with a short note saying which, and keeps the choice for the next start. `--msaa=2`, `--msaa=4` or `--msaa=8` on the command line sets it for one start.
- **Bump mapping**: *On* (the default) or *Off*, the same checkbox as in the original's settings window (off there by default). On, Arokh's scales and the water get the relief and sheen the original had on a card with environment-mapped bump mapping. `--bump-mapping=on` or `--bump-mapping=off` on the command line sets it for one start.
- **Adjusted widescreen (no cut-off)**: on a wide screen you see more at the sides (Hor+), with the camera as far away as at 4:3. *Off* is the original, which cuts the top and bottom instead.
- **Scaled HUD**: the HUD grows with the resolution, to the size F8 picks in the game.
- **Scaled menus**: the menus grow with the resolution instead of staying small in the middle.
- **Unstretched map**: the map keeps its own shape, with black bars at the sides. *Off* stretches it to the screen.

*Adjusted widescreen*, *Scaled HUD*, *Scaled menus* and *Unstretched map* are on by default; *Off* gives the original's behaviour.

**Sound**

![The sound tab](release/launcher-sound.png)

These rows stand in for the sound page of the original's settings window (*Use 3D Sound Buffers*, *Enable EAX*, *Enable A3D Support*), which the port never opens. Its *Sound Driver* box listed the PC's sound drivers; the port plays on the system's default device, so it has no such row. What each one does is in [Sound](#sound) below. The settings are kept when you start the game or quit the launcher.

- **3D sound**: *On* (the default) or *Off*.
- **EAX**: *On* (the default) or *Off*.
- **A3D**: *On* (the default) or *Off*.
- **Speakers**: *Stereo* (the default), *Headphones* or *Surround 5.1*.
- **Speaker test...**: plays a noise on each speaker and then once round you, so you can hear which speaker is which.

**Hotkeys**

- Change the port's own keys (anti-aliasing, VSync, HUD size, frame counter, fullscreen, listed by their default keys): choose a row, press the new key or controller button (B or Escape cancels); Delete, Backspace or X turns a hotkey off, and *Reset to defaults* brings back F6, F7, F8, F10 and F11. While a row waits for its key, every key and button is taken for it, so the tab keys can be chosen as hotkeys too.

**Advanced**

- **Skip launcher next time**: *On* starts the game straight away from then on. `--launcher` on the command line, or Shift held while the port starts, brings the launcher back.
- **Files kept** (Linux only): *Beside program*, or *Home (XDG)* for settings, logs, unpacked discs and new patch 445 installs in your home folders. A change counts at once and saves the settings; files already there aren't moved, and the running program's log stays where it was opened.

When something is wrong with the game files, or adding patch 445 or unpacking or copying a disc fails, the whole message is shown on a page of its own (Up and Down or the wheel scroll a long one); *Start game* shows it again. *Copy to clipboard* on that page (or C, or X on a controller) copies the message with the version number, to paste into a report; on Linux, paste it before closing the launcher unless your desktop keeps a clipboard history.

The launcher works with the mouse, the keyboard (arrow keys to choose and change, Enter to confirm, Escape to go back or quit) and a controller (d-pad to choose and change, A to confirm, Start to start the game, B to go back or quit, LB and RB to change tab).

In the game, **F11** switches between fullscreen and a window, **F10** shows or hides a frame counter, and **F8** steps the HUD size through Original, 75%, 100%, 125% and 150% (kept for the next start). **F7** turns VSync off and on, with a short note saying which: on shows each picture at the screen's refresh, so none is torn; off (the default) shows it at once, for a little less input delay, and it can tear (turn it on if you see tearing). The choice is kept for the next start, and `--vsync=off` or `--vsync=on` on the command line sets it too. **F6** steps the anti-aliasing through off, 2x, 4x and 8x (as far as your graphics card goes), with a note saying the level; the choice is kept for the next start. **The hotkeys belong to the port**: the game never sees them, so they can't be bound in its Commands page. Move or turn them off on the launcher's *Hotkeys* tab if you need those keys.

## Supported versions

The port needs *Drakan: Order of the Flame* with the official patch 445, English, German, French or Italian; Spanish too, when already patched. All run from the same build: they share the program and differ only in `RERES.dll`.

| Version | Program | Where it comes from |
|---|---|---|
| English, patch 445 | `Drakan.exe` | The English (Europe) retail CD with patch 445 installed, or installed by the launcher |
| German, patch 445 | `Drakan.exe` | The German retail CD with patch 445 installed, or installed by the launcher |
| French, patch 445 | `Drakan.exe` | The French retail CD with patch 445 installed, or installed by the launcher |
| Italian, patch 445 | `Drakan.exe` | The Italian retail CD with patch 445 installed, or installed by the launcher |
| Spanish, patch 445 | `Drakan.exe` | An installed game already patched with the Spanish patch 445; the launcher can't install it from a disc yet |
| AiO patch 2.174 | `Drakan.exe` | A game folder with UCyborg's unofficial AiO patch, such as the Collection Chamber's repack (unpack it first) |
| Community Patch 155.07 | `Drakan.exe` | A game folder with the unofficial Community Patch |

With the AiO patch or the Community Patch, the port uses the folder as it is and never changes the patch's program files. It runs its own translation of patch 445 with the patch's data, so fixes and extras that the patch makes in the program itself aren't active, apart from the crash fixes listed under [Enhancements](#enhancements), which the port has for every version.

Their SHA-256 values:

- `Drakan.exe`: `d635997c70df4f476adb5f7a7c11183840ebb073c28320c67f5620daa896ec27`
- `Dragon.rfl`: `ec1642d4db17a0a34c1c13a1616d09d681f2bfaf225b56174ed5294373c72b93`
- `RERES.dll` (English): `c89cc9f692c4a3d34ad017fdfda73bc0daa802fcf01a61c8e6dd9db135c20dae`
- `RERES.dll` (German): `47498b7a872e17f4d7a9294f3510e0cac1c2ff580a185e2e55fee871b4808086`
- `RERES.dll` (French): `39ac6763a09c7fc3758da8ef12c661ff05968c30962d825d02bf53e2c56872ac`
- `RERES.dll` (Italian): `a8b0c018679360253377f60651514a0e5e468e48b06958b78bf898eb12a3932b`
- `RERES.dll` (Spanish): `35c85698da3fb976bdd947ff5b550d56e0bda647cc6e9589cabda3ed4d95d2e4`

To see your files' values, open a terminal in the game's folder and run `sha256sum Drakan.exe` (Linux), `Get-FileHash Drakan.exe` (Windows PowerShell) or `certutil -hashfile Drakan.exe SHA256` (Windows Command Prompt).

Other pressings (US, budget releases, Japanese and other languages), versions before patch 445 and other versions of the unofficial patches aren't supported. A copy whose program files hold the same code as these and differ only elsewhere (such as their texts or build date) starts too, with a warning in the launcher that it may not work: please report how it goes. Copies with other code are refused, and the launcher writes their size and SHA-256 to `drakan-rust.log`: please open an issue with it, so they can be added.

## Starting

In the launcher, pick your installed game's folder, any file in it, a disc image (`.cue`, `.bin`, `.iso`) or the CD, or drop it on the window.

- A game already patched to 445 runs where it is. If its folder is read-only (such as a mounted disc), it's copied once into a `drakan-rust-game` folder beside the program (under `~/.local/share` with *Files kept* on *Home (XDG)*).
- An unpatched English, German, French or Italian retail CD, its image or an unpatched installed folder needs the patch: get `drak445english.zip`, `drak445german.zip`, `drak445french.zip` or `drak445italian.zip` (for example from https://www.patches-scrolls.de/patch/1336/7/23502) and add it with the *Add patch 445* row. The port installs the game into `drakan-rust-game` beside the program, or under `~/.local/share` with *Files kept* on *Home (XDG)* (`drakan-rust-game-english` / `-german` / `-french` / `-italian` if that name is taken), about 320 MB, and only reads the disc and the patch file. An install made before keeps being used from either place, with its saves. Keep the disc image where it is.
- Saves are in the game folder's `Saves` folder, as with the original, so saves made with the original load too. The AiO patch keeps its saves in `Documents\My Games\Drakan\Saves` instead; the launcher's *Copy saves from the AiO patch* row copies them over.

## What works

- The whole game, English, German, French and Italian, with patch 445.
- Direct3D, drawn with OpenGL 3.3.
- Music, sound effects and speech, with the original's 3D sound, EAX and A3D choices, headphones and 5.1 (see [Sound](#sound) below).
- A speaker test.
- Saving and loading, quick save and quick load, and saves made with the original.
- Changing keys and controller buttons in the game's Options > Commands page.
- Installing patch 445 from the retail CD, a disc image or an unpatched folder.
- Mouse and keyboard. The left, right and middle buttons, the first side button and the wheel can all be bound in Options > Commands; the middle button is one of the default keys for Alternate Attack.

### Sound

The original's settings window had a sound page: *Sound Driver*, *Use 3D Sound Buffers*, *Enable EAX (Environmental Audio)* and *Enable A3D Support*. The port never opens that window; the launcher's *Sound* tab has the same choices, and a *Speakers* row the original lacked. Click *Speaker test...* there to check them.

What to choose:

| You listen on | Speakers | A3D |
|---|---|---|
| Headphones | *Headphones* | *On* or *Off*, no difference |
| Stereo speakers or a TV | *Stereo* | *Off* for plain stereo; *On* (the default) gives the headphone rendering, which can sound odd on loudspeakers |
| A 5.1 system | *Surround 5.1* | no difference |

- **3D sound** (*Use 3D Sound Buffers*): *On* gives the sounds that come from somewhere in the game world, such as creatures, footsteps and weapons, their direction, their distance (6 dB quieter each time the distance doubles) and the pitch change of something moving past you (Doppler). *Off* plays them in flat stereo. Music, the sounds without a place and the background loops of an area (such as a cave's rumble, which the game pans itself) always stay as they are.
- **Speakers**: *Stereo* pans the 3D sounds between two speakers. *Headphones* places them all round you, behind you too (HRTF: each ear gets the sound as it would arrive from that direction). *Surround 5.1* opens a six-channel output and places the 3D sounds in all its speakers but the subwoofer, which stays silent (the receiver's bass management feeds it); music, speech and the sounds without a place stay on the front pair. The system has to offer the rear speakers: on Windows, set the output's speaker setup to 5.1 (Sound settings, *More sound settings*, *Playback*, *Configure*); on Linux, choose a 5.1 surround profile for the output in the desktop's sound settings.
- **A3D** (*Enable A3D Support*): Aureal's A3D was a 3D sound card for headphones and two speakers. The port can't use Aureal's driver, so *On* gives *Stereo* and *Headphones* the same HRTF rendering as *Headphones*; *Surround 5.1* keeps its six channels. It is OpenAL Soft's HRTF, not Aureal's.
- **EAX** (*Enable EAX (Environmental Audio)*): Creative's environmental audio. The game's levels name an environment for the place you are in (a cave, a hall) and the port adds that room's echo to the sounds, more of it the further away a sound is. *Off* leaves the echo out. The echo is OpenAL Soft's own EAX, the same one DSOAL plays the original game with on Windows; it has never been compared with a sound card.
- **Sound driver**: there is no row for it. The original listed the sound drivers of the PC; the port always plays on the system's default sound device.
- The original's *Quality Mixing* buttons (11, 22, 44 kHz) were greyed out in its own window and changed nothing, so the port has none; it mixes at 44.1 kHz.

If OpenAL Soft can't start (the library is missing, or it can't open the device), the sounds play flat as with *3D sound* *Off*, and `drakan-rust.log` says why.

The 3D sound, the echo and the headphone sound are made by [OpenAL Soft](https://openal-soft.org/), which comes with the port as a library of its own under the GNU LGPL. Its licences are in the `OpenAL-Soft-licences` folder of the Windows zip, and in `usr/share/licenses/openal-soft` inside the AppImage; each release also holds its source (`openal-soft-*.tar.bz2`, which you don't need for playing). Its headphone data is based on the KEMAR measurements of Bill Gardner and Keith Martin, MIT Media Lab.

### Feedback wanted: EAX, A3D and headphones

The 3D sound is new, and only a few people have heard it. **EAX, A3D and headphones need your ears most**: all three are estimates made with OpenAL Soft, and nobody has compared them with the original sound cards. If you remember how Drakan sounded with EAX or A3D (a Sound Blaster Live or Audigy, an Aureal Vortex), your comparison is the most useful thing you can send.

Please open an issue and tell us:

- what you listen on (headphones, which stereo speakers or TV, or a 5.1 system), your system, and the settings of the launcher's *Sound* tab;
- with **EAX**: whether the echo in caves and halls is too strong, too weak or missing, and whether the game is louder or quieter with EAX *On* than *Off*;
- with **A3D** and **Headphones**: whether the sounds seem to come from the right directions (left, right, behind, above), and whether the sound is too quiet, too loud or tinny compared with *Stereo*; on loudspeakers, whether *A3D On* sounds odd;
- with **Surround 5.1**: which speakers you hear, and whether the rear speakers play what they should;
- anything too loud or too quiet, such as menu clicks, footsteps or speech.

Attach `drakan-rust.log`: it records your sound device, the speaker layout and whether the 3D sound started.

### Controller

Any controller SDL knows works, without set-up: the port turns on the game's joystick option. In play:

| Control | Does |
|---|---|
| Left stick | Move forward and back, strafe left and right |
| Right stick | Turn and look (steers Arokh in flight) |
| A | Jump; skips a cut-scene |
| B | Use item |
| X / RT | Primary attack |
| Y | Alternate attack |
| LT | Crouch |
| LB / RB | Previous / next weapon |
| Left stick click | Sneak |
| Right stick click | Dragon action (call and mount Arokh) |
| D-pad up | Inventory |
| D-pad down | Map |
| D-pad left | Stow weapon |
| D-pad right | Health potion |
| Back + RB | Quick save |
| Back + LB | Quick load |
| Start | The game's menu |

In the menus, the inventory and the map the controller is the mouse: the left stick moves the pointer, the right stick moves it slowly, A (or RT) clicks, B (or LT) right-clicks, Start is Escape and the D-pad gives the arrow keys. D-pad up closes the inventory, D-pad down or Back the map. On the save screen, A (or RT) on a slot names the save and saves it there. On the save and load screens, Back right-clicks (deletes the save under the pointer) while B does nothing.

Every button can be changed in Options > Commands, LT and RT included, where they're listed by their controller names; each command lists up to three keys or buttons. While the page waits for a button, A and B count as buttons too, not clicks, and Start cancels, as Escape does (Start stays the menu button). The sticks can't be bound: the game gives them fixed jobs. Back is unbound in this layout, as it's held for Back + LB and Back + RB (which can be bound too, as BACK+LB and BACK+RB); a command bound to Back runs each time it's held for those as well. The game knows 16 controller buttons, so LT takes the place of the extra button some pads have in the middle (Share, Capture), which does nothing. What you bind is kept in `Drakan.cfg` for the next start; *Defaults* there brings back this layout with the keyboard and mouse defaults. The port's own hotkeys, such as VSync (**F7** on the keyboard), have no buttons of their own; give them one on the launcher's *Hotkeys* tab. Stick sensitivity is in Options > Controls; to flip a stick's direction, tick *Reverse?* beside its axis at the bottom of that page. The *Reverse Y axis* box above them does nothing, in the original too. The layout is set on the first start without a `Drakan.cfg`: if your game folder already has one (from playing the original), its bindings stay as they are, so press *Defaults* in Options > Commands once to get this layout (it resets the keyboard and mouse keys too).

## Known limits

- No multiplayer.
- With *Surround 5.1* only the game's 3D sounds use the centre and rear speakers; music and flat sounds play on the front pair.
- A3D and EAX are made with OpenAL Soft, so they sound close to but not the same as the original hardware.
- The frame rate is held at 60, as the game's physics go wrong above it.
- The text on the options pages stays at the original's pixel size.
- Save names take what the original's menus take: English letters, digits, space and punctuation, typed in your keyboard's layout. Umlauts and other letters are left out, as in the original.
- F6, F7, F8, F10 and F11 are the port's and can't be used in the game; move them on the *Hotkeys* tab if needed.

If something doesn't work, please open an issue and attach `drakan-rust.log`, which is beside the program (beside the `.AppImage` file on Linux; in `~/.local/share/drakan-order-of-the-flame-rust` with *Files kept* on *Home (XDG)*) and records installs, the files the port checked and a crash.

## Why the source is here

So you don't have to trust a download. Everything that makes the release is in this repository:

- `src/`: the game's code, translated to Rust by the recompiler. Don't edit it by hand: it's regenerated.
- `mods/`: hand-written Rust that replaces some of the game's functions (see below).
- `runtime/`: the hand-written runtime: the CPU state, the Windows functions the game calls, video, sound and input on SDL3, and the launcher.
- `recompiler/`: the static recompiler that wrote `src/`.
- `build/`, `build.sh`, `regenerate.sh`: the Docker build for the release, and the check that the code matches your game.
- `.github/workflows/build.yml`: GitHub builds the release from a tagged commit, with build provenance.
- `CHANGELOG.md`: what changed in each version, and `changes.sh`, which shows the full diff between two versions.

## Building

You need Docker, and nothing else.

    ./build.sh

This builds an image with pinned tools (Rust, MinGW, SDL3, appimagetool), then the Windows zip and the Linux AppImage, into `dist/`.

## Checking the code against your game

    ./regenerate.sh /path/to/your/game

This builds the recompiler, runs it on your copy of the game with the settings in `recomp.json`, and compares the result with `src/` and the rest of this repository. No difference means the published code is exactly what the recompiler makes from the game.

## Checking a release

Release files built by GitHub carry a provenance attestation. With the GitHub CLI:

    gh attestation verify <file> --repo retro-gaming-tools/drakan-rust

It tells you which workflow run and which commit built the file.

## Comparing versions

Each version has a tag `v<version>`, such as `v0.5-beta`.

    ./changes.sh 0.5-beta 0.6-beta > changes.diff

This lists the changelog entries, the commits and the files that changed, then the diff of everything written by hand: the runtime, the mods, the recompiler and the build. The translated code in `src/code/` is only summarised, because a regeneration rewrites much of it. Add `--code` for its full diff.

## Mods

Each `.rs` file in `mods/` is hand-written Rust, and a `pub fn f_XXXXXXXX(cpu: &mut Cpu)` in one replaces the game's function at that address everywhere. The translated original stays callable as `o_XXXXXXXX`. Start a mod file with `use crate::code::*;` and `use recomp_runtime::Cpu;`. A line `//! launcher: LABEL` gives the mod an On/Off row in the launcher (`launcher-off:` for one that starts off, `launcher-advanced:` for one on the advanced page), and its functions then begin with `if !host::mod_enabled(cpu, "FILE") { return o_XXXXXXXX(cpu); }`. `//! launcher-choice: LABEL = A | *B | C` gives a row with several values (`*` marks the default), read with `host::mod_choice(cpu, "FILE")`.

## Licence

The recompiler, the runtime, the mods and the build scripts are under the MIT licence in `LICENSE`.

The launcher's text is drawn in two bitmap fonts that are built into the program: Unscii-16 by Viznut (https://github.com/viznut/unscii, public domain; see `host/assets/Unscii-LICENSE.txt`) and Spleen by Frederic Cambus (https://github.com/fcambus/spleen, BSD 2-Clause; its licence is in `host/assets/Spleen-LICENSE.txt`).

The code in `src/code/` is translated from the program files of the original game, including the Microsoft C runtime it comes with. That code belongs to its rights holders, so no licence is granted for it here. This project isn't affiliated with or endorsed by them. Please buy the game.

Generated for `drakan` by the recompiler in `recompiler/`.
