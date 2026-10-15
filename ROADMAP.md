# Roadmap

Each milestone produces something usable by itself. Order matters: Milestone 1
decides whether the rest is worth building, so it comes first.

## ✅ Milestone 0: Scanner

- [x] Find Steam libraries on Linux (including Flatpak), macOS and Windows
- [x] Read installed games from `appmanifest_*.acf`
- [x] Detect the engine from files and magic bytes (LÖVE fused executables,
      Godot `GDPC` packs, Unreal 3/4/5, Unity, Source, Ren'Py, RPG Maker, FNA, GameMaker)
- [x] `ferry scan` with table, `--markdown` (for reports) and `--json` output
- [ ] Verify default Steam paths on real Windows and macOS machines
- [ ] Detect LÖVE game data in macOS `.app` bundles and Linux AppImages

## 🎯 Milestone 1: Balatro boots on an iPhone

The proof that the whole approach works. Done when Balatro, copied by hand from a
Steam install, is playable on a real iPhone.

- [ ] Fork LÖVE's iOS project and build it unchanged
- [ ] Library screen listing folders in `Documents/Games/`, visible in the Files app
- [ ] Extract fused game data from a Windows `.exe` (the scanner's zip reader
      already locates it)
- [ ] Stub `luasteam` so Steam calls succeed as no-ops
- [ ] Touch controls: map taps to mouse input; check Balatro's own touch support
- [ ] Write saves to the app's container in a known location

## Milestone 2: Companion copies games to the iPhone

- [ ] `ferry push <appid>`: copy a game into the player app over USB
      (house_arrest/AFC via the Rust `idevice` crate or libimobiledevice)
- [ ] Only copy what the engine needs (for example, skip Windows DLLs)
- [ ] Wi-Fi transfer as a fallback

## Milestone 3: Save sync

- [ ] Per-game save location map (for example, Balatro: `%AppData%\Balatro`,
      `~/Library/Application Support/Balatro`, or inside the Proton prefix)
- [ ] `ferry sync`: two-way sync, newest wins, timestamped backups of every
      overwritten save
- [ ] Confirm save files are compatible between platforms, game by game

## Milestone 4: Guided desktop app

- [ ] Desktop GUI (Tauri) on top of the companion: scan → pick → install → sync
- [ ] Install and refresh the player app with the user's Apple ID (integrate an
      existing open-source sideloader; don't write signing from scratch)
- [ ] Handle the 7-day re-sign for free Apple IDs automatically when the phone is
      plugged in
- [ ] Release builds for Windows, macOS and Linux

## Milestone 5: More engines

Rough order, based on how much work each one needs:

1. Ren'Py
2. RPG Maker MV/MZ (web view)
3. Godot 3 and 4 (needs runtime versions matching the games)
4. FNA/MonoGame (.NET; needs JIT or AOT)
5. Research: RPG Maker XP/VX/Ace via mkxp-z, GameMaker

## Later / ideas

- Per-game home-screen icons (for paid Apple developer accounts, which have no
  limit on sideloaded apps)
- Controller support (MFi / Xbox / PlayStation pads)
- Community compatibility database fed by scanner reports
