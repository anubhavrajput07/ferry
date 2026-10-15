<div align="center">

# ⛴️ Ferry

**Play the PC games you already own on your iPhone. Natively, offline, no streaming.**

`pre-alpha` · open source (MIT) · **looking for testers and contributors**

</div>

---

> [!WARNING]
> Ferry is an idea with a working first piece, not a finished app. The desktop
> scanner runs today; **no game is playable on iPhone yet.** This README describes
> where it's going and how you can help get it there.

## The idea

You own Balatro on Steam. You have an iPhone. You shouldn't need a second copy,
a streaming subscription, or a PC left running at home to play it on the bus.

Ferry carries the games you own from your computer to your phone and runs them
**natively**, using an iOS build of the game's own engine. No emulator and no
cloud: the game runs on the phone's own CPU, the same way the official mobile
ports do.

## How it will work

Everything is guided. No terminals, no file paths.

```mermaid
flowchart LR
    A["1. Install Ferry<br/>on your PC or Mac"] --> B["2. Ferry scans your<br/>Steam library"]
    B --> C["3. Tick the games<br/>you want on your phone"]
    C --> D["4. Plug in your iPhone.<br/>Ferry builds and installs<br/>the Ferry app with your games"]
    D --> E["5. Play natively,<br/>offline"]
    E --> F["6. Plug back in.<br/>Saves sync to your PC<br/>(and from there to Steam Cloud)"]
    F --> E
```

1. **Install the Ferry desktop app** on Windows, macOS or Linux.
2. **It finds your Steam games** by reading the library folders Steam already
   keeps on disk. No Steam login is needed.
3. **Pick the games you want.** Ferry shows which ones can run on iPhone and
   explains why the others can't.
4. **Plug in your iPhone.** Ferry installs the Ferry player app and copies the
   chosen games into it.
5. **Play.** Games run offline at native speed.
6. **Plug back in to sync saves.** Your phone and PC saves are merged, with
   backups kept. Once the save is back on your PC, Steam Cloud picks it up as usual.

## Which games can work?

Ferry supports **engines, not individual games**. A game can run on iPhone if its
engine is open source or has an iOS build, so Ferry can ship that engine and load
the game's own data files.

| Engine | Ferry support | Why |
|---|---|---|
| **LÖVE** (Lua) | 🎯 First target | Official iOS runtime. Game data is a zip of Lua scripts and assets. |
| **Ren'Py** | 🗺️ Planned | Open source, already has iOS support |
| **RPG Maker MV / MZ** | 🗺️ Planned | Games are HTML5/JavaScript, so they run in a web view |
| **Godot** | 🗺️ Planned | Open source, exports to iOS; needs the game's engine version to match |
| **FNA / XNA / MonoGame** | 🗺️ Planned | .NET games. Needs the JIT available to sideloaded apps, or AOT compilation. |
| **RPG Maker XP / VX / Ace** | 🔬 Needs research | mkxp-z could run these; no iOS port yet |
| **GameMaker** | 🔬 Needs research | Bytecode runner reimplementations exist; very uncertain |
| Unity, Unreal, Source, in-house engines | ❌ Not possible | Compiled x86 PC code. iOS blocks the JIT needed to translate it at playable speed. |

## Supported games: 🧪 testers wanted

**Every game below is untested on iPhone.** This list comes from each game's
known engine. Nobody has played these through Ferry yet, so it's a starting
point rather than a promise. Run the scanner on your library and tell us what
you find.

**Legend:** 🎯 being worked on now · 🧪 untested, engine planned · 🔬 engine
needs research · ✅ playable · ⚠️ playable with issues · ❌ broken

| Game | Engine | Status | Notes |
|---|---|---|---|
| Balatro | LÖVE 11 | 🎯 Untested | Reference game for the first milestone. Ships `luasteam.dll`, which needs a stub on iOS. An official iOS version already exists; we use Balatro to prove the pipeline works. |
| Doki Doki Literature Club! | Ren'Py | 🧪 Untested | |
| Slay the Princess | Ren'Py | 🧪 Untested | |
| Long Live the Queen | Ren'Py | 🧪 Untested | |
| OMORI | RPG Maker MV | 🧪 Untested | Heavily customized MV; may need extra work |
| Fear & Hunger | RPG Maker MV | 🧪 Untested | |
| Brotato | Godot 3 | 🧪 Untested | |
| Dome Keeper | Godot 3 | 🧪 Untested | |
| Cassette Beasts | Godot 3 | 🧪 Untested | |
| Buckshot Roulette | Godot 4 | 🧪 Untested | |
| Celeste | FNA / XNA | 🧪 Untested | |
| FEZ | FNA | 🧪 Untested | |
| Terraria | FNA / XNA | 🧪 Untested | Large game; memory use on iPhone unknown |
| Stardew Valley | MonoGame | 🧪 Untested | |
| To the Moon | RPG Maker XP | 🔬 Untested | |
| Undertale | GameMaker | 🔬 Untested | |

**Your game isn't listed?** That's the most useful thing you can report.

### How to test (5 minutes)

```bash
git clone https://github.com/MohammadA98/ferry && cd ferry/companion
cargo run --release -- scan --all --markdown
```

Then [open a Game report](../../issues/new?template=game-report.yml) and paste the
output. Example from a real library:

```
GAME     ENGINE  FERRY            SIZE MB
Balatro  LÖVE    first target          66

13 games scanned.
12 use engines Ferry can't run on iPhone (Unity, Unreal, in-house). Show them with --all.
```

Reports where the scanner **gets the engine wrong** are especially valuable: each
one becomes a detection fix.

## Help build it

| You are… | You could… |
|---|---|
| **A gamer** with a Steam library | Run the scanner and [report your games](../../issues/new?template=game-report.yml). No coding required. |
| **An iOS / Swift / C++ developer** | Build the [player app](player-ios/). Milestone 1 is Balatro booting from copied files. |
| **A Rust or desktop developer** | Build the [companion](companion/): iPhone file transfer, save sync, the guided GUI. |
| **Someone who knows an engine** | Port a backend (Ren'Py, Godot, FNA…). Start with an [Engine backend issue](../../issues/new?template=engine-backend.yml). |
| **Good at docs or design** | Design the guided setup flow, which is what makes Ferry usable by non-developers. |

Read [CONTRIBUTING.md](CONTRIBUTING.md), the [roadmap](ROADMAP.md) and the
[architecture notes](docs/architecture.md). Issues labeled
[`good first issue`](../../labels/good%20first%20issue) are scoped for newcomers.

## FAQ

**Why not just stream the game?** Streaming needs a PC switched on, a good
connection and tolerance for latency. Ferry runs the game on the phone itself, so it
works on a plane.

**Why not run any Steam game, like Winlator does on Android?** Android lets apps
use a JIT, which makes translating x86 PC code fast enough to play. iOS doesn't
allow it for normal apps. Running the game's own engine natively avoids
translation entirely, at the cost of supporting fewer games.

**Is it on the App Store?** No. Apple's rules don't allow apps that load downloaded
game code. Ferry is installed by sideloading: the desktop app installs it with your
Apple ID, like AltStore and SideStore do.

**Do I log in to Steam in Ferry?** No. Ferry reads games already installed on your
computer and never asks for your Steam password. Saves sync through your PC, and
Steam Cloud handles them from there.

**Does Ferry download or share games?** No. Ferry never distributes game files.
It only copies games **you already own and have installed** to **your own device**.

## Legal

Ferry is an independent open-source project. It is not affiliated with, endorsed
by or sponsored by Valve Corporation, Apple Inc. or any game developer. "Steam" is a
trademark of Valve Corporation. Ferry contains no game content; you are responsible
for complying with the licenses of the games you own.

Ferry is released under the [MIT License](LICENSE). Engine runtimes bundled in the
player app keep their own licenses (for example, LÖVE is zlib-licensed).
