# Ferry player (iOS)

**Status: not started. Help wanted.** This is the iPhone app that runs games.

## Milestone 1: Balatro boots on an iPhone

Goal: a Balatro install, copied by hand from a PC, is playable on a real iPhone.
See [ROADMAP.md](../ROADMAP.md#-milestone-1-balatro-boots-on-an-iphone) for the
checklist.

### Plan

1. **Start from LÖVE's iOS build.** LÖVE's source includes an Xcode project
   (`platform/xcode`); the iOS dependencies come with each release's iOS source
   package. Build it unmodified with a sample game first.
2. **Game library.** On launch, list folders under `Documents/Games/`. Enable
   `UIFileSharingEnabled` and `LSSupportsOpeningDocumentsInPlace` so the folder
   shows up in the Files app and in Finder file sharing.
3. **Find the game data.** Balatro's Lua code is a zip appended to `Balatro.exe`.
   LÖVE can mount it directly from an offset, or the app can extract it to
   `game.love` once. The companion's `zip_contains` in
   `companion/src/engine.rs` already shows how to locate it.
4. **Stub Steam.** Balatro `require`s `luasteam`. Provide a pure-Lua module with
   the same functions that do nothing, so the game boots without Steam.
5. **Input and saves.** Taps become mouse clicks. Point LÖVE's save directory at
   `Documents/Saves/<appid>/` so the companion can sync it.

### Layout on the phone

```
Documents/
├── Games/<appid>/     game files copied from the PC (read-only to the app)
└── Saves/<appid>/     save data (synced with the PC by the companion)
```

### Requirements

- A Mac with Xcode
- An iPhone (a free Apple ID is enough for development)
- A copy of a LÖVE game you own (Balatro, or any `.love` file for testing)
