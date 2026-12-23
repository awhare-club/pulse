# awhare pulse

Measures how fast the second PC reads the gaming PC's memory over the DMA card. Read only: pulse never writes to the target. One native exe (Rust, eframe/egui), no installer, no web view.

- `src/` — the app, one folder per domain
- `.spec/` — behavioural source of truth

| domain | owns |
| --- | --- |
| `app` | the window, the header, wiring the domains each frame, data folder, screen previews and flow tests |
| `link` | finding MemProcFS, opening the device on a thread, readable RAM, the connect card and header badge |
| `benchmark` | plans and presets, random RAM addresses, timed reads on a worker thread, the plan panel, live meter and Test tab |
| `results` | number formats, change vs last run, chart, table, copy, CSV/JSON export |
| `history` | `runs.json` (25 newest), the History tab |
| `ui` | the forum palette, Segoe UI theme, buttons, cards, tiles, the off-screen preview renderer |

## Constitution (inviolable)

1. Pulse never writes to the target's memory. Every read is physical RAM from the target's own memory map.
2. Observable behaviour is `.spec/<capability>/spec.md`. Code implements the spec.
3. New behaviour: specify → plan → implement → archive (`.spec/changes/<id>/`, then `.spec/archive/YYYY-MM-DD-<id>/`).
4. Domain-first folders. A screen lives in the domain whose data it shows (`*_view.rs`). No `utils`, `common`, `helpers` or `misc`.
5. A folder holds files or folders, not both; `src/` holds only `main.rs` and domains. Domains use `mod.rs`.
6. Small files with one job. Split a file before it passes about 150 lines.
7. Slow work (opening the device, the test) runs on its own thread and talks to the window over a channel; the UI thread never blocks on the device.
8. The look is the awhare forum theme in `src/ui/palette.rs`: dark only, Segoe UI, wisteria used sparingly, no green.
9. MemProcFS DLLs (`vmm.dll`, `leechcore.dll`, `FTD3XX.dll`) are loaded at runtime and never committed.
10. Windows only.

## Commits and releases

Commit messages follow Conventional Commits (`feat:`, `fix:`, `perf:`, `refactor:`, `docs:`, `test:`, `ci:`, `chore:`; `!` or a `BREAKING CHANGE:` footer for breaking changes). Every push to `main` runs `.github/workflows/release.yml`: semantic-release reads the commits since the last tag, and a `feat` (minor) or `fix`/`perf` (patch) builds `pulse.exe` with that version (`scripts/build-release.sh`), tags `vX.Y.Z` and publishes a GitHub release with notes and the exe. Other types release nothing. Never bump the version by hand; `Cargo.toml` keeps `0.0.0` and the tag is the truth.

## Run

```
cargo run                  # the app
cargo build --release      # target/release/pulse.exe, the whole app
cargo test                 # unit tests and click-through flow tests
cargo screens              # renders every screen to target/screens/*.png without opening a window
cargo clippy --all-targets -- -D warnings
```
