# awhare pulse

Measures how fast the second PC reads the gaming PC's memory over the DMA card. Read only: pulse never writes to the target.

- `src-tauri/` — Rust core: opens the device through MemProcFS and runs the benchmark
- `src/` — React interface, one folder per domain (`app`, `link`, `benchmark`, `results`, `history`, `ui`)
- `.spec/` — behavioural source of truth

## Constitution (inviolable)

1. Pulse never writes to the target's memory. Every read is physical RAM from the target's own memory map.
2. Observable behaviour is `.spec/<capability>/spec.md`. Code implements the spec.
3. New behaviour: specify → plan → implement → archive (`.spec/changes/<id>/`, then `.spec/archive/YYYY-MM-DD-<id>/`).
4. Domain-first folders, the same domains on both sides: `link`, `benchmark`, `results`, `history`, plus `report` (Rust) and `app`, `ui` (React). No `utils`, `common`, `helpers` or `misc`.
5. A folder holds files or folders, not both. Rust domains use `mod.rs`; `src-tauri/src` holds only `main.rs`, `lib.rs` and domains.
6. Small files with one job. Split a file before it passes about 150 lines.
7. Tauri commands live in their domain's `commands.rs` and are named `<domain>_<verb>`. React reaches them only through that domain's `api.ts`.
8. The look follows the awhare forum theme tokens in `src/app/tokens.css`: dark only, Segoe UI, wisteria accent used sparingly, no green.
9. MemProcFS DLLs (`vmm.dll`, `leechcore.dll`, `FTD3XX.dll`) are loaded at runtime and never committed.
10. Windows only.

## Run

```
bun install
bun run app      # tauri dev: the app with hot reload
bun run release  # tauri build: src-tauri/target/release/pulse.exe and an installer
bun run check    # tsc, clippy, cargo test
```
