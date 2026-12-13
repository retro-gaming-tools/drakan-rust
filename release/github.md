Drakan Recompiled: Drakan: Order of the Flame (Surreal Software, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Drakan: Order of the Flame** with the official patch 445: English, German, French or Italian (the launcher can install the patch from your retail CD or a disc image and the patch file), or an already patched Spanish game. No game data is included.

## Changes in 0.60-beta

The first public release.

- Any resolution up to 3840 x 2160, with Hor+ widescreen: a wide or 16:10 screen shows more at the sides instead of cutting the top and bottom.
- The HUD, the menus and the inventory grow with the resolution (F8 steps the HUD size), and the map keeps its shape.
- The whole game: menus, every level, cut-scenes, music, saving and loading, quick save and quick load, and saves made with the original.
- 3D sound, EAX and A3D, made with OpenAL Soft, with stereo, headphones (HRTF) or 5.1 surround, and a speaker test. EAX, A3D and headphones have never been compared with the original sound cards: if you remember how they sounded, the README's *Feedback wanted* section says what helps most.
- A controller without set-up: a twin-stick layout with quick save and quick load, the controller as the mouse in menus, the inventory and the map, and every button can be changed in Options > Commands.
- Anti-aliasing (F6 in the game) and bump mapping, VSync on or off (F7), fullscreen or a window (F11), a frame counter (F10).
- Installing the game from the retail CD, a disc image or an unpatched folder, with the official patch 445 file added.
- A launcher in the look of the game, with tabs for the game files, graphics, sound, hotkeys and advanced settings.

The full history is in `CHANGELOG.md`.

## Downloads

- `drakan-rust-0.60-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `drakan-rust-0.60-beta-linux-x64.AppImage`: make it executable and start it.
- `openal-soft-1.25.2.tar.bz2`: the unchanged source of the OpenAL Soft library that both programs come with (LGPL). You don't need it to play.
- `drakan-rust-0.60-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

No multiplayer. If something doesn't work, please open an issue and attach `drakan-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/drakan-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
