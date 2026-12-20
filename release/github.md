Drakan Recompiled: Drakan: Order of the Flame (Surreal Software, 1999) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Drakan: Order of the Flame** with the official patch 445: English, German, French or Italian (the launcher can install the patch from your retail CD or a disc image and the patch file), or an already patched Spanish game. No game data is included.

## Changes in 0.70-beta

- Game folders with UCyborg's unofficial AiO patch (2.174) or the Community Patch (155.07), and repacks that contain them, start now. The port uses such a folder as it is and never changes the patch's program files; it runs its own translation of patch 445 with the patch's data, so the patches' changes to the program itself aren't active, apart from the crash fixes below.
- Player-made levels: a new row, *Player-made levels (developer mode)*, on the launcher's *Main* tab (*Off* by default) turns on the game's own developer mode, so New Game lists every level in the game folder, such as the Community Patch's added levels, and starts the one you pick.
- Copy saves from the AiO patch: a new row on the *Main* tab copies the saves from the AiO patch's `Documents\My Games\Drakan\Saves` (on Linux also from a Wine prefix or a Steam Proton prefix) into the game's `Saves` folder. It never replaces a save and leaves the AiO folder as it was.
- The *Max Fog Distance* bar in the game's Options > Graphics page now ranges from 39% to 199% (the game's label runs one percent low: that is about 40% to 200%, twice the original's top of 100%), as in the AiO and Community Patches. Up to the original's top nothing changes.
- Lens flares work: the game's check of what hides a flare read an empty depth buffer, so every flare counted as hidden.
- Crashes of the original fixed, written from scratch after UCyborg's AiO patch showed where to look: with bump mapping on, the ice on a frozen Arokh shows and the game no longer crashes when he shatters; leaving the difficulty screen, and something aiming at Rynn when she's gone, no longer crash it either.
- The water no longer turns purple with bump mapping on.
- Bump mapping is on by default now (it was off). The launcher's Graphics tab and `--bump-mapping=off` turn it off.
- The speaker test's text no longer overlaps or gets cut off.

The full history is in `CHANGELOG.md`.

## Downloads

- `drakan-rust-0.70-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `drakan-rust-0.70-beta-linux-x64.AppImage`: make it executable and start it.
- `openal-soft-1.25.2.tar.bz2`: the unchanged source of the OpenAL Soft library that both programs come with (LGPL). You don't need it to play.
- `drakan-rust-0.70-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

No multiplayer. If something doesn't work, please open an issue and attach `drakan-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/drakan-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
