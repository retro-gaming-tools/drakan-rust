# Changelog

## 0.80-beta (2026-12-25)

- The *Brightness/Gamma* bar in the game's Options > Graphics page works, in a window too; it was greyed out before. The game's own default of 1.20 takes effect now, so the picture is a little brighter than in 0.70-beta: set the bar to 1.00 for the old look.
- With anti-aliasing on, there is no thin dark line along the top and left edges of the picture any more.
- With anti-aliasing on, there are no light marks after the letters in the menus any more.
- A sound that starts right after loading a game keeps its beginning.
- The label of the *Max Fog Distance* bar shows the right percent, 40% to 200%, instead of 39% to 199%.
- New players start with *Texture Quality* on High; it was on the lowest setting. Settings you have already saved stay as they are.
- The game's own error messages are in the log (`drakan-rust.log`), which helps with bug reports.
- Disc images made by Alcohol 120% with subchannel data can be read.

## 0.70-beta (2026-12-20)

- Game folders with UCyborg's unofficial AiO patch (2.174) or the Community Patch (155.07), and repacks that contain them, start now. The port uses such a folder as it is and never changes the patch's program files; it runs its own translation of patch 445 with the patch's data, so the patches' changes to the program itself aren't active, apart from the crash fixes below.
- Player-made levels: a new row, *Player-made levels (developer mode)*, on the launcher's *Main* tab (*Off* by default) turns on the game's own developer mode, so New Game lists every level in the game folder, such as the Community Patch's added levels, and starts the one you pick.
- Copy saves from the AiO patch: a new row on the *Main* tab copies the saves from the AiO patch's `Documents\My Games\Drakan\Saves` (on Linux also from a Wine prefix or a Steam Proton prefix) into the game's `Saves` folder. It never replaces a save and leaves the AiO folder as it was.
- The *Max Fog Distance* bar in the game's Options > Graphics page now ranges from 39% to 199% (the game's label runs one percent low: that is about 40% to 200%, twice the original's top of 100%), as in the AiO and Community Patches. Up to the original's top nothing changes.
- Lens flares work: the game's check of what hides a flare read an empty depth buffer, so every flare counted as hidden.
- Crashes of the original fixed, written from scratch after UCyborg's AiO patch showed where to look: with bump mapping on, the ice on a frozen Arokh shows and the game no longer crashes when he shatters; leaving the difficulty screen, and something aiming at Rynn when she's gone, no longer crash it either.
- The water no longer turns purple with bump mapping on.
- Bump mapping is on by default now (it was off). The launcher's Graphics tab and `--bump-mapping=off` turn it off.
- The speaker test's text no longer overlaps or gets cut off.

## 0.60-beta (2026-12-13)

The first public release.

- Drakan: Order of the Flame (patch 445) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. English, German, French and Italian, and an already patched Spanish game.
- Any resolution from 640 x 480 to 3840 x 2160, 4:3, 16:10, 16:9 and 21:9, with Hor+ widescreen: a wide screen shows more at the sides instead of cutting the top and bottom.
- The HUD, the menus and the inventory grow with the resolution (F8 steps the HUD size), and the map keeps its shape.
- The whole game: menus, every level, cut-scenes, music, saving and loading, quick save and quick load, and saves made with the original.
- 3D sound, EAX and A3D, made with OpenAL Soft, with stereo, headphones (HRTF) or 5.1 surround, and a speaker test.
- A controller without set-up: a twin-stick layout with quick save and quick load, the controller as the mouse in menus, the inventory and the map, and every button, LT and RT included, can be changed in Options > Commands.
- Keyboard and mouse as in the original; the middle button, a side button and the wheel can be bound too.
- Anti-aliasing (F6 steps it in the game) and bump mapping, as the original had on cards that could do it.
- VSync on or off (F7), fullscreen or a window (F11), a frame counter (F10); the port's hotkeys can be moved on the launcher's *Hotkeys* tab.
- Installing the game from the retail CD, a disc image or an unpatched folder, with the official patch 445 file added.
- A launcher in the look of the game, with tabs for the game files, graphics, sound, hotkeys and advanced settings, and a *Violence* row.
