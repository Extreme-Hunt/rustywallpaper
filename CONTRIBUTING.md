# Contributing to RustyWallpaper

Thanks for wanting to help. RustyWallpaper is a live wallpaper engine and studio for
Windows. Here is what makes a pull request easy to take.

## Where to start

- **Bugs and requests:** [open an issue](https://github.com/pham-noah/rustywallpaper/issues/new/choose).
  Say what you were doing, what you expected and what the program did instead, with your
  Windows version (Windows 10 or 11) and the RustyWallpaper version from Settings > About.
- **Security problems:** do not open a public issue. Use GitHub's private vulnerability
  report on this repository.
- **Chat:** [Discord](https://discord.gg/wj9ycNgHV6), in the RustyWallpaper channel.
- **AI coding tools:** point your tool at [AGENTS.md](AGENTS.md) first. It carries the same
  rules written for it, and where the two differ AGENTS.md is the stricter one.

## Building

You need [Rust](https://rustup.rs) (stable) and, on Windows, the Visual Studio Build Tools
with the "Desktop development with C++" workload. The studio and the engine are two
packages in one workspace:

```
cargo build --release -p rustywallpaper -p litewall-runtime
```

That produces `target\release\rustywallpaper.exe` (the studio) and
`target\release\rustywallpaper-engine.exe` (the engine). Keep the two together: the studio
starts the engine itself.

The suites CI runs:

```
cargo test -p litewall-core
cargo test --release -p frame-web --lib
```

CI runs the core tests with the `--skip` test argument for
`playback_settings_validation_and_round_trip` (passed after cargo's `--` separator). That test
is a known pre-existing failure: the engine defaults and the Balanced preset disagree on two
fields. Leave it skipped in unrelated changes.

## Trying your change

Please try it on a real desktop before you send it, and show what you saw (a screenshot, or
a short GIF for anything that moves). Use a copy with its own data so your own wallpapers
and settings are not touched:

```
set LOCALAPPDATA=%TEMP%\rw-test
set RW_STUDIO_ALLOW_MULTI=1
target\release\rustywallpaper.exe
```

That copy reads and writes `%TEMP%\rw-test\RustyWallpaper` instead of your real folder.
Close your running studio and engine first: there is one engine per user and the studio
talks to it. `target\release\rustywallpaper-engine.exe --status` prints the engine state and
the baked version and commit.

If you cannot try part of it (no Windows 10 machine, no second monitor, no touchpad), just
say so in the pull request. An honest "not tried" is worth more than a confident summary.

## Pull requests

- **One change per pull request.** Small and focused changes are reviewed and merged fastest.
- **Say what was wrong and how you tried the fix**, with a picture for anything visible, and
  say what you did not try.
- **Commit titles** are short plain English, under 72 characters, and say what changed for
  the person using the program ("The studio starts on the last page used"), not "feat:".
- **Never run `cargo fmt`** and do not reformat lines you did not change: the tree is
  hand-formatted on purpose.
- **No new dependency** without asking in an issue first.
- **New settings are off by default** unless the change fixes something, and each gets a
  control where it belongs.
- **Tests:** add one for logic that can break (parsing, layout math, transitions, file
  formats), and do not loosen an existing test's limit to make it pass. If a test fails on
  your change, run it on clean `main` first and say what you found.
- **Comments** explain why, in plain English, the way the code around them does.
- **Copy** (labels, toasts, descriptions, docs) is plain words: no em-dash asides, no
  slogans. Fixed-width chrome ellipsizes long text and puts the full string in a tooltip.

## How the studio follows rustyfiles' look

RustyWallpaper is listed as a community add-on in rustyfiles. When rustyfiles starts it,
it passes `--theme <system|light|dark|black> --lang <code>` and sets `RUSTYFILES_LOOK` to
its `look.json`. The studio reads that file for the theme and its colours, the accent, the
font and text size, the language and the window material (including the HyperGlass values)
and watches it while running (`src/look_file.rs`). Without a look file it falls back to
`--theme`, Windows' light or dark setting, and its own accent and font settings. Keep that
working when you touch the look.

Windows 10 has no Mica: there `mica` and `mica_alt` fall back to the Solid look, while
Acrylic and HyperGlass still work. Releases are built by CI from a version tag; packaging
and publishing are the maintainer's job.

## License

RustyWallpaper is MIT licensed. By sending a pull request you agree that your contribution
is released under the same license. Third-party code vendored under `vendor/` keeps its own
terms in `THIRD_PARTY_NOTICES.md`.
