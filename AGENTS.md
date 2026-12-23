# awhare pulse

A quick read test of the DMA card for the second PC, in the console. Read only: pulse never writes to the target. One exe (Rust, crossterm), no installer, no window, no settings.

- `src/` — the program, one folder per domain
- `.spec/` — behavioural source of truth

| domain | owns |
| --- | --- |
| `app` | one run from top to bottom |
| `update` | newest GitHub release, Ed25519 signature check, swapping and restarting the exe |
| `device` | MemProcFS beside the exe, opening the FPGA card, readable RAM |
| `speed` | random 4 KiB reads for 5 seconds, latency |
| `throughput` | 150,000 pages in large blocks, MB/s |
| `verdict` | GOOD / OK / BAD lines and PASS / FAIL |
| `console` | header, step lines with progress, the results, the key prompt, forum colours |

## Constitution (inviolable)

1. Pulse never writes to the target's memory. Every read is physical RAM from the target's own memory map.
2. Observable behaviour is `.spec/<capability>/spec.md`. Code implements the spec.
3. Keep it small: one screen, no settings, no saved files. The only network use is the update check. A feature that needs a menu does not belong here.
4. Domain-first folders. No `utils`, `common`, `helpers` or `misc`.
5. A folder holds files or folders, not both; `src/` holds only `main.rs` and domains. Domains use `mod.rs`.
6. Small files with one job. Split a file before it passes about 150 lines.
7. The look is the awhare forum's colours in `src/console/palette.rs`: dark, wisteria used sparingly, no green.
8. MemProcFS DLLs (`vmm.dll`, `leechcore.dll`, `FTD3XX.dll`) are loaded at runtime and never committed.
9. Windows only.

## Commits and releases

Commit messages follow Conventional Commits (`feat:`, `fix:`, `perf:`, `refactor:`, `docs:`, `test:`, `ci:`, `chore:`; `!` or a `BREAKING CHANGE:` footer for breaking changes). Every push to `main` runs `.github/workflows/release.yml`: semantic-release reads the commits since the last tag, and a `feat` (minor) or `fix`/`perf` (patch) builds `pulse.exe` with that version (`scripts/build-release.sh`), tags `vX.Y.Z` and publishes a GitHub release with notes and the exe. Other types release nothing. Every release is signed with the Ed25519 key in the `PULSE_SIGNING_KEY` secret; `src/update/signature.rs` holds its public half. To replace the key: generate one (`openssl genpkey -algorithm ed25519`), set the secret, put the new public key in `signature.rs` and its test vector, and release; copies older than that release must be updated by hand once. Never bump the version by hand; `Cargo.toml` keeps `0.0.0` and the tag is the truth.

## Run

```
cargo run                  # the test (needs the DMA card and MemProcFS next to the exe)
cargo build --release      # target/release/pulse.exe
cargo test                 # unit tests
cargo preview              # a finished run with made-up numbers in target/preview.ansi, no card needed
cargo clippy --all-targets -- -D warnings
```
