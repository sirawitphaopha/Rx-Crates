# rx-pk

> **ภาษา:** [English](README.md) | **ภาษาไทย**

[![Crates.io](https://img.shields.io/crates/v/rx-pk.svg)](https://crates.io/crates/rx-pk)
[![Docs.rs](https://docs.rs/rx-pk/badge.svg)](https://docs.rs/rx-pk)
[![License](https://img.shields.io/crates/l/rx-pk.svg)](#สัญญาอนุญาต-license)

ไลบรารีภาษา **Rust แบบ Zero-Dependency และ Type-Safe** สำหรับงานเภสัชกรรมคลินิก, เภสัชจลนศาสตร์ (PK/TDM), การปรับขนาดยาในผู้ป่วยโรคไตและตับ, การเตรียมยาฉีด IV Admixture และระบบเตือนภัยยาความเสี่ยงสูง (High-Alert Drugs), ยาเคมีบำบัด (Oncology), เภสัชพันธุศาสตร์ (PGx), พิษวิทยาฉุกเฉิน, โภชนบำบัด/แผลไฟไหม้ และแบบประเมินความเสี่ยงโรคหัวใจและหลอดเลือด

ออกแบบเป็นโมดูลย่อยที่เลือกเปิด/ปิดได้ผ่าน Feature Flags (`#[cfg(feature = "...")]`) เพื่อนำไปประกอบใน Backend ของระบบ HealthTech, ระบบสารสนเทศโรงพยาบาล (HIS), แอปเดสก์ท็อป (Tauri) และเว็บแอป (WebAssembly / WASM)

> **ข้อจำกัดความรับผิดชอบทางคลินิก (Clinical Disclaimer):** ไลบรารีนี้พัฒนาขึ้นเพื่อการศึกษา การวิจัย และเป็นส่วนประกอบซอฟต์แวร์สำหรับเครื่องมือช่วยตัดสินใจทางคลินิกเท่านั้น **ไม่ใช่อุปกรณ์ทางการแพทย์ที่ได้รับการรับรอง** คำแนะนำขนาดยา สูตรผสมยาฉีด ยาเคมีบำบัด และอัตราการหยดยาทั้งหมดต้องได้รับการตรวจสอบโดยบุคลากรทางการแพทย์ที่มีใบอนุญาตก่อนนำไปใช้กับผู้ป่วยทุกครั้ง

---

## โครงสร้างโมดูลทางคลินิกทั้งหมด (`v0.4.4`)

ตัวไลบรารีแบ่งโครงสร้างย่อยออกเป็น **66 ไฟล์** ตามหมวดหมู่ทางคลินิก โดยคง Public API เดิมไว้ 100% ผ่าน `pub use`:

| หมวดหมู่ | โมดูล | ความสามารถเด่น |
| --- | --- | --- |
| **Core & Organ** | `units`, `patient`, `organ::{renal, hepatic}`, `labs` | หน่วยทางคลินิกแบบ Type-Safe, IBW/AdjBW/LBW/BSA, Cockcroft-Gault (เลือกน้ำหนักอัตโนมัติ), CKD-EPI 2021 (Cr / Cr-CysC), De-indexed eGFR, Child-Pugh, Payne Ca, Katz/Hillier Na, Anion Gap (Figge), Winter's, Serum Osmolality |
| **PK & TDM** | `pk::{vancomycin, aminoglycosides, phenytoin, digoxin}`, `pk_extended`, `tdm_specialty` | Vancomycin 2-Point Sawchuk-Zaske และจำลอง AUC₂₄/MIC, Hartford Aminoglycosides, Winter-Tozer Phenytoin, Digoxin, Colistin, Valproate, Theophylline, Lithium, Tacrolimus/Cyclosporine, Voriconazole, HD-MTX Leucovorin Rescue |
| **IV Prep & HAD** | `infusion`, `iv_prep::{admixture, recipes, guardrails, co_amoxiclav}`, `had_ext` | สูตรผสมยาฉีดมาตรฐาน ICU/ER โรงพยาบาลไทยกว่า 35 สูตร (ดูดทิ้งก่อนผสม / เติมทับ), Guardrail เตือน Ototoxicity ของ Furosemide, Heparin/Amiodarone/MgSO₄/Streptokinase, Enoxaparin/DOACs, อิเล็กโทรไลต์เข้มข้น, Basal-Bolus Insulin |
| **Oncology** | `oncology::{core, supportive, agents}` | คำนวณยาเคมีบำบัดตาม BSA พร้อม Capping & Rounding, ANC Safety Gate, Carboplatin Calvert, ติดตามขนาดยาสะสม Anthracycline/Bleomycin, Mesna, แนวทาง Extravasation และความเสี่ยงอาเจียน |
| **Warfarin & Dosing** | `pill_regimen::{optimizer, warfarin}`, `dosing`, `specialty`, `pgx`, `tb` | จัดตารางเม็ดยาวาร์ฟารินไทย 7 วัน (2/3/5 mg) แบบคณิตศาสตร์เชิงการจัด, ระบบตัดสินใจปรับขนาดยาตาม INR อัตโนมัติพร้อมคำนวณจำนวนเม็ดจ่ายจริง, ยาน้ำเด็ก/Paracetamol, PGx (Warfarin/Clopidogrel/NAT2), Adult TB FDC |
| **Scores & Emergency** | `scores::{afib, cv_risk, naranjo, glycemic, lipid}`, `emergency`, `nutrition_burn`, `clinical_ext`, `bio_units`, `equivalency` | CHA₂DS₂-VASc, HAS-BLED, AHA PREVENT, ASCVD PCE, Naranjo ADR, DKA/HHS Potassium Gate, Hyperkalemia, NAC (Prescott/SNAP), Parkland/Brooke Burn, TPN/GIR, FIB-4, BODE, Opioid MME, Steroid Equivalency |

---

## การติดตั้ง (Installation)

เพิ่ม `rx-pk` ในไฟล์ `Cargo.toml`:

```toml
[dependencies]
rx-pk = "0.4"
```

เปิดใช้งาน `serde` (รองรับการแปลง JSON ครบทั้ง **303 public types** — ทุกชนิดรองรับ `Serialize` และชนิดรับค่า/Owned รองรับ `Deserialize`) สำหรับงาน REST API, Tauri หรือ WASM:

```toml
[dependencies]
rx-pk = { version = "0.4", features = ["serde"] }
```

หรือเลือกเปิดเฉพาะโมดูลที่ต้องใช้เพื่อลดขนาดไบนารี:

```toml
[dependencies]
rx-pk = { version = "0.4", default-features = false, features = ["renal", "pk", "iv_prep", "pill_regimen", "serde"] }
```

### Feature Flags

- `default`: เปิด `full` (ครบทั้ง 21 โมดูลทางคลินิก โดยไม่มี dependency ภายนอก)
- `serde`: เปิด `serde/derive` ให้ struct และ enum สาธารณะทั้งหมด
- โมดูลย่อยที่เลือกเปิดเองได้: `renal`, `hepatic`, `pk`, `pk_extended`, `tdm_specialty`, `dosing`, `infusion`, `iv_prep`, `had_ext`, `equivalency`, `bio_units`, `labs`, `specialty`, `pill_regimen`, `pgx`, `tb`, `emergency`, `nutrition_burn`, `scores`, `oncology`, `clinical_ext`

---

## ตัวอย่างการใช้งานเบื้องต้น (Quick Start)

### 1. ประเมินการทำงานของไต (Cockcroft-Gault & CKD-EPI 2021)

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

println!("CrCl: {:.1} mL/min (น้ำหนักที่ใช้: {:?})", cg.crcl_ml_min, cg.weight_used);
println!("eGFR (CKD-EPI 2021): {:.1} mL/min/1.73m²", egfr);
```

### 2. วิเคราะห์ Vancomycin 2-Point Sawchuk-Zaske และจำลอง AUC₂₄/MIC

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

println!(
    "t1/2 = {:.2} ชม., Vd = {:.1} L, AUC24/MIC = {:.1}",
    profile.half_life_hr, profile.vd_l, sim.auc24_to_mic_ratio
);
```

### 3. จัดตารางเม็ดยาวาร์ฟารินไทยรายสัปดาห์

```rust
use rx_pk::pill_regimen::{optimize_thai_warfarin_weekly, RegimenConstraints};

let plans = optimize_thai_warfarin_weekly(18.0, &RegimenConstraints::default())?;
let best = &plans[0];
println!(
    "แผนแนะนำ: {:.1} mg/สัปดาห์ ใช้เม็ดขนาด {} mg ({} เม็ด/สัปดาห์)",
    best.achieved_weekly_mg, best.tablet_strength_mg, best.total_tablets_per_week
);
```

---

## การพัฒนาและทดสอบ

```bash
# ตรวจสอบการคอมไพล์แบบปิดฟีเจอร์เริ่มต้นทั้งหมด
cargo check --no-default-features

# รัน Unit Tests ทั้งหมด 100 เคสพร้อม serde
cargo test --all-features

# ตรวจ Clippy แบบเข้มงวด (0 warnings)
cargo clippy --all-features --all-targets -- -D warnings
```

หากต้องการหน้าเว็บสำหรับทดสอบและตรวจความถูกต้องของสูตรแบบ Interactive สามารถดูเพิ่มเติมได้ที่ `../rx-pk-studio`

---

## สัญญาอนุญาต (License)

เผยแพร่ภายใต้สัญญาอนุญาตคู่ (Dual-Licensed) สามารถเลือกใช้ได้อย่างใดอย่างหนึ่ง:

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
* MIT License ([LICENSE-MIT](LICENSE-MIT))
