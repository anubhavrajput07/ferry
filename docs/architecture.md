# Architecture

```mermaid
flowchart LR
    subgraph PC["Desktop (Windows / macOS / Linux)"]
        S[Steam library on disk] --> SC[Scanner]
        SC --> UI[Guided desktop app]
        UI --> T[Transfer + save sync]
        UI --> I[Installer / signer]
    end
    subgraph Phone["iPhone"]
        P[Ferry player app]
        P --> E1[LÖVE runtime]
        P --> E2[Ren'Py runtime]
        P --> E3[...]
        G[(Documents/Games/&lt;appid&gt;)]
        SV[(Documents/Saves/&lt;appid&gt;)]
    end
    I -- installs --> P
    T -- game data --> G
    T <-- saves --> SV
```

## Components

| Path | What | Language |
|---|---|---|
| `companion/` | Scanner today; later transfer, save sync and the engine of the GUI | Rust |
| `player-ios/` | The iPhone app: game library plus one runtime per engine | Swift + the engines' C/C++ |
| `docs/` | Design notes like this one | |

## Key decisions

### Run the game's engine natively, not an emulator

Steam games are x86 PC programs; iPhones are ARM. Running them as-is would need
x86 translation plus Wine. That's fast enough on Android only because Android apps
may use a JIT. iOS doesn't allow that, and an interpreter is far too slow for
games. So Ferry ships iOS builds of game **engines** and loads each game's own
data (scripts, assets), the way ScummVM does. The cost is that only games on
supported engines work.

### One player app, not one app per game

The user experience is "Ferry puts your games on your phone". Under the hood that
means **one** player app containing all chosen games, rather than building a
separate app per game:

- A free Apple ID can only have 3 sideloaded apps active and register 10 new app
  IDs per week. One app per game would break at the fourth game.
- Each sideloaded app expires after 7 days on a free account. One app means one
  re-sign.
- Adding a game is a file copy (seconds) instead of rebuilding and re-signing an
  IPA.

Per-game home-screen icons stay on the list as an option for paid developer accounts.

### Sideloading, not the App Store

App Store rules forbid apps that download and run code that isn't in the
reviewed binary, which is exactly what a game's scripts are. Sideloading also lets
the app use JIT through existing tools, which the FNA/.NET backend may need.

### Saves sync through the PC, never through a Steam login

Valve offers no public API for Steam Cloud. Logging in on the user's behalf would
mean handling their password and Steam Guard codes, would break Steam's terms,
and would put their account at risk. Instead the companion copies saves between
phone and PC; Steam Cloud then uploads the PC copy as it always does. Every
overwritten save is backed up first.

### No game files are ever distributed

Ferry only moves files the user already has installed onto their own device. The
repository and releases never contain game content.
