# Rx-Crates

> **Language:** **English** | [ภาษาไทย](README.th.md)

A Rust clinical pharmacy & pharmacokinetics ecosystem featuring the zero-dependency `rx-pk` crate and its interactive verification workbench (`rx-pk-studio`).

## Packages in this Repository

| Directory | Description | Docs |
| --- | --- | --- |
| [`rx-pk/`](rx-pk/) | **Zero-dependency, type-safe Rust crate (`v0.4.4`)** — 66 modular files covering Renal/Hepatic, Vancomycin/Aminoglycosides/Phenytoin/Digoxin PK, Thai Warfarin Pill Optimizer & INR Auto-Decision, 35+ Thai ICU/ER IV Prep Recipes & Guardrails, Cytotoxic Oncology, PGx, TB, Emergency Toxicology, TPN/Burn, Clinical Scores, and Labs (`100 unit tests`, `serde` support for 303 public types). | [EN](rx-pk/README.md) · [TH](rx-pk/README.th.md) |
| [`rx-pk-studio/`](rx-pk-studio/) | **Interactive Clinical Verification Workbench** — Rust Axum 0.7 JSON API calling `rx-pk` directly + React 19, TypeScript 5.7, Vite 6, Tailwind CSS v4, and ECharts 5.6 (live 48h Vancomycin PK curve, 7-day Thai Warfarin pill calendar, auto-verify benchmark suite). | [EN](rx-pk-studio/README.md) · [TH](rx-pk-studio/README.th.md) |

## Quick Verification

```bash
# Test the Rust crate (100 tests, 0 warnings)
cd rx-pk
cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings
```

## License

Dual-licensed under [MIT](rx-pk/LICENSE-MIT) or [Apache-2.0](rx-pk/LICENSE-APACHE).
