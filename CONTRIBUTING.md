# Contributing to Ferry

Thanks for being here this early. Ferry is pre-alpha, so almost every
contribution changes its direction.

## The most useful things right now

1. **Test reports.** Run the scanner on your Steam library and
   [file a Game report](https://github.com/MohammadA98/ferry/issues/new?template=game-report.yml).
   Reports where the detected engine is **wrong** are the most valuable.
2. **Milestone 1 (Balatro on iPhone).** If you have a Mac, an iPhone and some iOS
   or C++ experience, see [`player-ios/`](player-ios/) and the
   [roadmap](ROADMAP.md).
3. **Engine knowledge.** If you know how Ren'Py, Godot, FNA or RPG Maker games are
   laid out on disk or run on iOS, open an
   [Engine backend issue](https://github.com/MohammadA98/ferry/issues/new?template=engine-backend.yml).

## Developing the companion

You need [Rust](https://rustup.rs) (stable).

```bash
cd companion
cargo test
cargo run -- scan --all
cargo fmt && cargo clippy
```

To add or fix engine detection, edit `companion/src/engine.rs`. Every rule should
come with a test in the same file using a tiny fake game folder; see
`detects_common_engines`. Detection must only **read** files, and only names and a
few bytes at that. Ferry never modifies a user's game install.

## Ground rules

- **Never commit game files**, extracted game data or saves, not even in tests.
  Test fixtures are synthetic.
- No Steam login, password handling or DRM circumvention. Ferry works with files
  the user already has.
- Keep pull requests focused, and explain the *why* in the description.
- Be kind. Many first-time contributors start with gaming projects.

By contributing you agree that your contributions are licensed under the MIT License.
