# Surfaces — every face of the ITHMB project

Last verified: 2026-12-28.

`ithmb-core` is the only decoder implementation. Every surface below is a
consumer of it or a build target inside this workspace. If something is not on
this page, it is not a product surface (test tooling is listed separately at the
end).

## The faces

Eight faces in total: five ways to use the project, three lower-level or frozen.

### Ways to use it

| # | Surface | What it is | Where | State |
| --- | --- | --- | --- | --- |
| 1 | **ITHMB Decoder** (web) | Browser app: drag `.ithmb` / `.ipm`, view, export JPEG/PNG/BMP/WebP, batch and ZIP. Runs locally via WASM. | <https://ithmb-codec.dev/ithmb-decoder/> · mirror `B67687/ithmb-codec-web` | Live; web 2.0.1. WASM built from `ithmb-core`. |
| 2 | **Rust crate** `ithmb-core` | The codec: 53 profiles, 8 decoders, 7 encoders, PhotoDB/ArtworkDB, SIMD. | <https://crates.io/crates/ithmb-core> · `crates/ithmb-core` | Release v1.9.13 (2026-12-28). crates.io publish pending — latest there: 1.9.10. |
| 3 | **CLI** `ithmb` | Decode, inspect, extract frames; `--open` for database containers. | <https://crates.io/crates/ithmb-cli> · `crates/ithmb-cli` | v1.9.6 with v1.9.13. crates.io publish pending — latest there: 1.9.5. |
| 4 | **Python package** `ithmb-core` | PyO3 bindings; `import ithmb_core`. | <https://pypi.org/project/ithmb-core/> · `pymod/` | 1.9.13 on PyPI (2026-12-28). |
| 5 | **ImageGlass plugin** | Native `.ithmb` support inside ImageGlass, via the crate from crates.io. | <https://github.com/B67687/imageglass-ithmb-plugin> | v1.1.4, published. |

### Lower-level or frozen

| # | Surface | What it is | Where | State |
| --- | --- | --- | --- | --- |
| 6 | **WASM module** `ithmb-wasm` | The browser build of the core; hand-adapted glue, drift-gated. | `crates/ithmb-wasm` → web repo | Build target of the web. |
| 7 | **C ABI** | Shared library for other languages (`--features c`). | `crates/ithmb-core/src/c_api.rs` | Feature-gated. |
| 8 | **C# reference** | Original reverse-engineered implementation; the Rust port is verified byte-for-byte against it. | <https://github.com/B67687/Ithmb-Codec-CSharp> | Archived, frozen. |

## Not product faces

- `ithmb-gen` — sample generator for tests and fixtures (workspace bin).
- `fuzz/` (6 libFuzzer targets) and the divan benchmarks — QA only.
- `samples/reuhno-reference/` — CC0 reference vectors (test material).
- The docs themselves: `FORMAT.md`, `SPECIFICATION.md`, `docs/PROFILES.md`.

## Where this page lives

This file is the canonical family map. It sits in the codec repo because
`ithmb-core` is the dependency root: the web consumes it as WASM, the plugin as
a crate, the CLI and Python package are workspace members, and the C ABI is a
feature of the core. Other repos' READMEs link here.

A separate "unified docs" repo is not worth it at this size: one table in one
place beats a second site to keep in sync. Revisit if the family grows beyond
this list (more than a handful of consumer repos) or if a published docs site
spanning repos is needed.

When a surface is added or retired, change this table in the same commit.
