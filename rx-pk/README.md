# rx-pk

> **Language:** **English** | [ภาษาไทย](README.th.md)

[![Crates.io](https://img.shields.io/crates/v/rx-pk.svg)](https://crates.io/crates/rx-pk)
[![Docs.rs](https://docs.rs/rx-pk/badge.svg)](https://docs.rs/rx-pk)
[![License](https://img.shields.io/crates/l/rx-pk.svg)](#license)

A **zero-dependency, type-safe Rust library** for clinical pharmacy, pharmacokinetics (PK/TDM), renal & hepatic dosing, IV admixture preparation & high-alert guardrails, cytotoxic oncology, pharmacogenomics (PGx), emergency toxicology, parenteral nutrition, and cardiometabolic risk assessment.

Designed as modular clinical building blocks (`#[cfg(feature = "...")]`) for HealthTech backends, Hospital Information Systems (HIS), desktop applications (Tauri), and WebAssembly (WASM) clinical calculators.

> **Clinical Disclaimer:** This library is intended for educational purposes, research, and as a software component for clinical decision support tools. It is **not** a certified medical device. All dosing recommendations, admixture calculations, chemotherapy preparations, and infusion rates must be independently verified by a licensed healthcare professional before patient administration.

---

## Complete Clinical Module Map (`v0.4.4`)

The crate is organized into **66 modular files** with 100% backwards-compatible `pub use` re-exports:

| Domain | Modules | Highlights |
| --- | --- | --- |
| **Core & Organ** | `units`, `patient`, `organ::{renal, hepatic}`, `labs` | Strong-typed units, IBW/AdjBW/LBW/BSA, Cockcroft-Gault (auto weight selection), CKD-EPI 2021 (Cr / Cr-CysC), De-indexed eGFR, Child-Pugh, Payne Ca, Katz/Hillier Na, Anion Gap (Figge), Winter's, Osmolality |
| **PK & TDM** | `pk::{vancomycin, aminoglycosides, phenytoin, digoxin}`, `pk_extended`, `tdm_specialty` | Vancomycin 2-point Sawchuk-Zaske & AUC₂₄/MIC simulator, Hartford aminoglycosides, Winter-Tozer phenytoin, Digoxin, Colistin, Valproate, Theophylline, Lithium, Tacrolimus/Cyclosporine, Voriconazole, HD-MTX Leucovorin rescue |
| **IV Prep & HAD** | `infusion`, `iv_prep::{admixture, recipes, guardrails, co_amoxiclav}`, `had_ext` | 35+ Thai hospital ICU/ER IV recipes (Withdraw & Replace / Add-on-Top), Furosemide ototoxicity & Heparin/Amiodarone/MgSO₄/Streptokinase guardrails, Enoxaparin/DOACs, concentrated electrolytes, Basal-Bolus insulin |
| **Oncology** | `oncology::{core, supportive, agents}` | BSA chemo dosing with capping & rounding, ANC safety gate, Carboplatin Calvert, Anthracycline/Bleomycin cumulative trackers, Mesna uroprotection, extravasation & emetogenic protocols |
| **Warfarin & Dosing** | `pill_regimen::{optimizer, warfarin}`, `dosing`, `specialty`, `pgx`, `tb` | Combinatorial 7-day Thai Warfarin pill optimizer (2/3/5 mg), INR auto-decision & dispensing calculator, pediatric paracetamol/liquid dosing, PGx (Warfarin/Clopidogrel/NAT2), Adult TB FDC |
| **Scores & Emergency** | `scores::{afib, cv_risk, naranjo, glycemic, lipid}`, `emergency`, `nutrition_burn`, `clinical_ext`, `bio_units`, `equivalency` | CHA₂DS₂-VASc, HAS-BLED, AHA PREVENT, ASCVD PCE, Naranjo ADR, DKA/HHS potassium gate, Hyperkalemia, NAC (Prescott/SNAP), Parkland/Brooke burn, TPN/GIR, FIB-4, BODE, Opioid MME, Steroid equivalency |

---

## Installation

Add `rx-pk` to your `Cargo.toml`:

```toml
[dependencies]
rx-pk = "0.4"
```

Enable optional `serde` support (all **303 public types** derive `Serialize`, and input/owned types derive `Deserialize`) for REST APIs, Tauri, or WASM:

```toml
[dependencies]
rx-pk = { version = "0.4", features = ["serde"] }
```

Or enable only the clinical modules you need with `default-features = false`:

```toml
[dependencies]
rx-pk = { version = "0.4", default-features = false, features = ["renal", "pk", "iv_prep", "pill_regimen", "serde"] }
```

### Feature Flags

- `default`: enables `full` (all 21 clinical module flags, zero external dependencies).
- `serde`: enables `serde/derive` across all public structs and enums.
- Granular module flags: `renal`, `hepatic`, `pk`, `pk_extended`, `tdm_specialty`, `dosing`, `infusion`, `iv_prep`, `had_ext`, `equivalency`, `bio_units`, `labs`, `specialty`, `pill_regimen`, `pgx`, `tb`, `emergency`, `nutrition_burn`, `scores`, `oncology`, `clinical_ext`.

---

## Quick Start

### 1. Renal Function (Cockcroft-Gault & CKD-EPI 2021)

```rust
use rx_pk::organ::renal::{ckd_epi_2021, cockcroft_gault, CockcroftGaultOptions};
use rx_pk::patient::Patient;
use rx_pk::units::{Age, Height, Mass, SerumCreatinine, Sex};

let patient = Patient::new(
    Age::from_years(62.0)?,
    Sex::Male,
    Mass::from_kg(110.0)?,
    Height::from_cm(175.0)?,
);
let scr = SerumCreatinine::from_mg_dl(1.2)?;

let cg = cockcroft_gault(&patient, scr, &CockcroftGaultOptions::default())?;
let egfr = ckd_epi_2021(&patient, scr)?;

println!("CrCl: {:.1} mL/min (weight: {:?})", cg.crcl_ml_min, cg.weight_used);
println!("eGFR (CKD-EPI 2021): {:.1} mL/min/1.73m²", egfr);
```

### 2. Vancomycin Two-Point Sawchuk-Zaske & AUC₂₄/MIC Simulation

```rust
use rx_pk::patient::Patient;
use rx_pk::pk::vancomycin::{
    analyze_steady_state_two_point, simulate_steady_state_regimen,
    SteadyStateTwoPointLevels, VancomycinRegimen,
};
use rx_pk::units::{Age, Concentration, Dose, Height, Hours, Mass, Sex};

let patient = Patient::new(
    Age::from_years(55.0)?,
    Sex::Male,
    Mass::from_kg(70.0)?,
    Height::from_cm(170.0)?,
);
let regimen = VancomycinRegimen::new(
    Dose::from_mg(1000.0)?,
    Hours::from_hours(1.0)?,
    Hours::from_hours(12.0)?,
)?;
let levels = SteadyStateTwoPointLevels {
    peak_conc: Concentration::from_mg_l(32.0)?,
    time_to_peak_from_start: Hours::from_hours(2.0)?,
    trough_conc: Concentration::from_mg_l(12.0)?,
    time_to_trough_from_start: Hours::from_hours(11.5)?,
};

let profile = analyze_steady_state_two_point(&patient, &regimen, &levels)?;
let sim = simulate_steady_state_regimen(&profile, &regimen, 1.0)?;

println!("t1/2 = {:.2} hr, Vd = {:.1} L, AUC24/MIC = {:.1}", profile.half_life_hr, profile.vd_l, sim.auc24_to_mic_ratio);
```

### 3. Thai Warfarin Weekly Pill Optimizer

```rust
use rx_pk::pill_regimen::{optimize_thai_warfarin_weekly, RegimenConstraints};

let plans = optimize_thai_warfarin_weekly(18.0, &RegimenConstraints::default())?;
let best = &plans[0];
println!(
    "Best plan: {:.1} mg/week using {} mg tablets ({} tabs/wk)",
    best.achieved_weekly_mg, best.tablet_strength_mg, best.total_tablets_per_week
);
```

---

## Development & Verification

```bash
# Minimal build (no default features)
cargo check --no-default-features

# Run all 100 unit tests with serde enabled
cargo test --all-features

# Strict lint check (0 warnings)
cargo clippy --all-features --all-targets -- -D warnings
```

For an interactive browser-based verification workbench backed directly by this crate, see `../rx-pk-studio`.

---

## License

Dual-licensed under either:

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
* MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
