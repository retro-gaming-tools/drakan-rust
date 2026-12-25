Drakan Recompiled: Drakan: Order of the Flame (Surreal Software, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Drakan: Order of the Flame** with the official patch 445: English, German, French or Italian (the launcher can install the patch from your retail CD or a disc image and the patch file), or an already patched Spanish game. No game data is included.

## Changes in 0.80-beta

- The *Brightness/Gamma* bar in the game's Options > Graphics page works, in a window too; it was greyed out before. The game's own default of 1.20 takes effect now, so the picture is a little brighter than in 0.70-beta: set the bar to 1.00 for the old look.
- With anti-aliasing on, there is no thin dark line along the top and left edges of the picture any more.
- With anti-aliasing on, there are no light marks after the letters in the menus any more.
- A sound that starts right after loading a game keeps its beginning.
- The label of the *Max Fog Distance* bar shows the right percent, 40% to 200%, instead of 39% to 199%.
- New players start with *Texture Quality* on High; it was on the lowest setting. Settings you have already saved stay as they are.
- The game's own error messages are in the log (`drakan-rust.log`), which helps with bug reports.
- Disc images made by Alcohol 120% with subchannel data can be read.

The full history is in `CHANGELOG.md`.

## Downloads

- `drakan-rust-0.80-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `drakan-rust-0.80-beta-linux-x64.AppImage`: make it executable and start it.
- `openal-soft-1.25.2.tar.bz2`: the unchanged source of the OpenAL Soft library that both programs come with (LGPL). You don't need it to play.
- `drakan-rust-0.80-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

No multiplayer. If something doesn't work, please open an issue and attach `drakan-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/drakan-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
