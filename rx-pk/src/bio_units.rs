//! # Biological Activity & IU Converter (`bio_units`)
//!
//! โมดูลแปลงหน่วยฤทธิ์ทางชีวภาพ (`Units` / `IU` / `Million Units`) เป็นหน่วยมวล (`mg` / `mcg`)
//! และแปลงกลับ สำหรับยาที่กำหนดความแรงด้วย Bio-activity (USP / WHO International Standards):
//!
//! 1. **กลุ่ม Penicillins:** Penicillin G (Sodium, Potassium, Procaine, Benzathine) และ Penicillin V Potassium
//! 2. **กลุ่ม Polymyxins & Antifungals:** Polymyxin B, Nystatin และโมดูลเฉพาะสำหรับ **Colistin**
//!    ที่แยกชัดเจนระหว่าง `IU` ↔ `mg CBA (Colistin Base Activity)` ↔ `mg CMS (Colistimethate Sodium)`
//! 3. **กลุ่มวิตามินที่ละลายในไขมัน:** Vitamin A (Retinol / Beta-carotene), Vitamin D, Vitamin E (Natural / Synthetic)
//! 4. **กลุ่มฮอร์โมน/เปปไทด์:** Human Insulin, Oxytocin, Arginine Vasopressin, Salmon Calcitonin
//!    (พร้อม Clinical Warning ห้ามสั่งจ่ายเป็นมวลในทางคลินิก)
//! 5. **Custom Lot Potency:** สำหรับยาที่ความแรงแปรผันตามล็อตการผลิต (เช่น Heparin, Bacitracin)

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบค่าในโมดูลแปลงหน่วยฤทธิ์ทางชีวภาพ
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum BioUnitError {
    /// ค่าตัวเลขต้องมากกว่า 0 และเป็นจำนวนจริง
    NonPositiveValue { field: &'static str, value: f64 },
}

impl fmt::Display for BioUnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
        }
    }
}

impl std::error::Error for BioUnitError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, BioUnitError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(BioUnitError::NonPositiveValue { field, value });
    }
    Ok(value)
}

// ============================================================================
// 2. BIO-ACTIVITY DRUGS (UNITS / IU <-> MG / MCG)
// ============================================================================

/// รายการยาที่มีหน่วยวัดเป็น Units หรือ IU พร้อมค่าความแรงมาตรฐานอ้างอิง (USP / WHO)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BioActivityDrug {
    PenicillinGSodium,
    PenicillinGPotassium,
    PenicillinGProcaine,
    PenicillinGBenzathine,
    PenicillinVPotassium,
    PolymyxinB,
    Nystatin,
    VitaminARetinol,
    VitaminABetaCarotene,
    VitaminD,
    VitaminENatural,
    VitaminESynthetic,
    HumanInsulin,
    Oxytocin,
    ArginineVasopressin,
    SalmonCalcitonin,
    CustomLotPotency { units_per_mg: f64 },
}

impl BioActivityDrug {
    /// คืนค่าความแรงมาตรฐานในหน่วย `Units (หรือ IU) ต่อ 1 mg`
    pub fn units_per_mg(self) -> Result<f64, BioUnitError> {
        match self {
            Self::PenicillinGSodium => Ok(1_667.0),
            Self::PenicillinGPotassium => Ok(1_595.0),
            Self::PenicillinGProcaine => Ok(1_009.0),
            Self::PenicillinGBenzathine => Ok(1_211.0),
            Self::PenicillinVPotassium => Ok(1_600.0),
            Self::PolymyxinB => Ok(10_000.0),
            Self::Nystatin => Ok(5_000.0),
            Self::VitaminARetinol => Ok(1_000.0 / 0.3),
            Self::VitaminABetaCarotene => Ok(1_000.0 / 0.6),
            Self::VitaminD => Ok(40_000.0),
            Self::VitaminENatural => Ok(1.0 / 0.67),
            Self::VitaminESynthetic => Ok(1.0 / 0.45),
            Self::HumanInsulin => Ok(1.0 / 0.0347),
            Self::Oxytocin => Ok(600.0),
            Self::ArginineVasopressin => Ok(400.0),
            Self::SalmonCalcitonin => Ok(5_000.0),
            Self::CustomLotPotency { units_per_mg } => check_positive("units_per_mg", units_per_mg),
        }
    }

    /// คำเตือนทางคลินิกเฉพาะตัวยา (ถ้ามี)
    #[must_use]
    pub fn clinical_warning(self) -> Option<&'static str> {
        match self {
            Self::HumanInsulin | Self::Oxytocin | Self::ArginineVasopressin => Some(
                "คำเตือนความปลอดภัย: การแปลงเป็น mg/mcg ใช้เพื่ออ้างอิงทางเภสัชวิทยาเท่านั้น ห้ามใช้สั่งจ่ายหรือคำนวณบริหารยาแทนหน่วย Units/IU",
            ),
            Self::PenicillinGBenzathine => Some(
                "หมายเหตุ: ค่ามวลที่คำนวณได้คือน้ำหนักของเกลือ Benzathine Penicillin G (1.2 MU ≈ 991 mg เกลือ หรือ ≈ 900 mg Penicillin G base)",
            ),
            Self::Nystatin => Some(
                "หมายเหตุ: ค่า Potency ของ Nystatin อาจแตกต่างกันเล็กน้อยตามตำรับยา (มาตรฐาน USP >= 4,400–5,000 units/mg)",
            ),
            _ => None,
        }
    }
}

/// ผลลัพธ์การแปลงหน่วยฤทธิ์ทางชีวภาพและมวลแบบครบถ้วน
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BioConversionResult {
    pub drug: BioActivityDrug,
    pub units: f64,
    pub million_units: f64,
    pub mass_mg: f64,
    pub mass_mcg: f64,
    pub potency_units_per_mg: f64,
    pub clinical_warning: Option<&'static str>,
}

/// แปลงจาก **Units (หรือ IU)** เป็นมวล (`mg` และ `mcg`)
pub fn units_to_mass(
    drug: BioActivityDrug,
    units: f64,
) -> Result<BioConversionResult, BioUnitError> {
    let valid_units = check_positive("units", units)?;
    let potency = drug.units_per_mg()?;
    let mass_mg = valid_units / potency;

    Ok(BioConversionResult {
        drug,
        units: valid_units,
        million_units: valid_units / 1_000_000.0,
        mass_mg,
        mass_mcg: mass_mg * 1_000.0,
        potency_units_per_mg: potency,
        clinical_warning: drug.clinical_warning(),
    })
}

/// แปลงจาก **Million Units (MU / MIU)** เป็นมวล (`mg` และ `mcg`)
pub fn million_units_to_mass(
    drug: BioActivityDrug,
    million_units: f64,
) -> Result<BioConversionResult, BioUnitError> {
    let valid_mu = check_positive("million_units", million_units)?;
    units_to_mass(drug, valid_mu * 1_000_000.0)
}

/// แปลงจากมวล **มิลลิกรัม (`mg`)** เป็น **Units (หรือ IU)**
pub fn mg_to_units(
    drug: BioActivityDrug,
    mass_mg: f64,
) -> Result<BioConversionResult, BioUnitError> {
    let valid_mg = check_positive("mass_mg", mass_mg)?;
    let potency = drug.units_per_mg()?;
    let units = valid_mg * potency;

    Ok(BioConversionResult {
        drug,
        units,
        million_units: units / 1_000_000.0,
        mass_mg: valid_mg,
        mass_mcg: valid_mg * 1_000.0,
        potency_units_per_mg: potency,
        clinical_warning: drug.clinical_warning(),
    })
}

/// แปลงจากมวล **ไมโครกรัม (`mcg`)** เป็น **Units (หรือ IU)**
pub fn mcg_to_units(
    drug: BioActivityDrug,
    mass_mcg: f64,
) -> Result<BioConversionResult, BioUnitError> {
    let valid_mcg = check_positive("mass_mcg", mass_mcg)?;
    mg_to_units(drug, valid_mcg / 1_000.0)
}

// ============================================================================
// 3. DEDICATED COLISTIN CONVERTER (IU <-> mg CBA <-> mg CMS)
// ============================================================================
pub mod colistin {
    use super::{check_positive, BioUnitError};

    pub const IU_PER_MG_CBA: f64 = 30_000.0;
    pub const IU_PER_MG_CMS: f64 = 12_500.0;

    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ColistinDose {
        iu: f64,
    }

    impl ColistinDose {
        pub fn from_iu(iu: f64) -> Result<Self, BioUnitError> {
            Ok(Self {
                iu: check_positive("colistin_iu", iu)?,
            })
        }

        pub fn from_million_iu(miu: f64) -> Result<Self, BioUnitError> {
            let valid = check_positive("colistin_miu", miu)?;
            Ok(Self {
                iu: valid * 1_000_000.0,
            })
        }

        pub fn from_cba_mg(cba_mg: f64) -> Result<Self, BioUnitError> {
            let valid = check_positive("colistin_cba_mg", cba_mg)?;
            Ok(Self {
                iu: valid * IU_PER_MG_CBA,
            })
        }

        pub fn from_cms_mg(cms_mg: f64) -> Result<Self, BioUnitError> {
            let valid = check_positive("colistin_cms_mg", cms_mg)?;
            Ok(Self {
                iu: valid * IU_PER_MG_CMS,
            })
        }

        #[must_use]
        pub fn as_iu(self) -> f64 {
            self.iu
        }

        #[must_use]
        pub fn as_million_iu(self) -> f64 {
            self.iu / 1_000_000.0
        }

        #[must_use]
        pub fn as_cba_mg(self) -> f64 {
            self.iu / IU_PER_MG_CBA
        }

        #[must_use]
        pub fn as_cms_mg(self) -> f64 {
            self.iu / IU_PER_MG_CMS
        }
    }
}

// ============================================================================
// 4. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use colistin::ColistinDose;

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_approx(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "Expected {expected:.4} ± {tolerance}, got {actual:.4}"
        );
    }

    #[test]
    fn test_penicillin_conversions() {
        let pgs = million_units_to_mass(BioActivityDrug::PenicillinGSodium, 4.0).unwrap();
        assert_approx(pgs.mass_mg, 2399.52, 1.0);
        assert_approx(pgs.units, 4_000_000.0, 1e-6);

        let pgk = million_units_to_mass(BioActivityDrug::PenicillinGPotassium, 1.0).unwrap();
        assert_approx(pgk.mass_mg, 626.96, 0.1);

        let pen_v = mg_to_units(BioActivityDrug::PenicillinVPotassium, 250.0).unwrap();
        assert_approx(pen_v.units, 400_000.0, 1e-6);

        let pen_v_back = units_to_mass(BioActivityDrug::PenicillinVPotassium, 800_000.0).unwrap();
        assert_approx(pen_v_back.mass_mg, 500.0, 1e-6);

        let benz = million_units_to_mass(BioActivityDrug::PenicillinGBenzathine, 1.2).unwrap();
        assert_approx(benz.mass_mg, 990.92, 0.5);
        assert!(benz.clinical_warning.is_some());
    }

    #[test]
    fn test_colistin_iu_cba_cms_conversions() {
        let loading = ColistinDose::from_cba_mg(300.0).unwrap();
        assert_approx(loading.as_million_iu(), 9.0, 1e-6);
        assert_approx(loading.as_cms_mg(), 720.0, 1e-6);

        let vial = ColistinDose::from_million_iu(4.5).unwrap();
        assert_approx(vial.as_cba_mg(), 150.0, 1e-6);
        assert_approx(vial.as_cms_mg(), 360.0, 1e-6);

        let from_cms = ColistinDose::from_cms_mg(80.0).unwrap();
        assert_approx(from_cms.as_million_iu(), 1.0, 1e-6);
        assert_approx(from_cms.as_cba_mg(), 33.3333, 0.01);
    }

    #[test]
    fn test_polymyxin_b_nystatin_and_vitamins() {
        let pmb = units_to_mass(BioActivityDrug::PolymyxinB, 500_000.0).unwrap();
        assert_approx(pmb.mass_mg, 50.0, 1e-6);

        let nys = units_to_mass(BioActivityDrug::Nystatin, 500_000.0).unwrap();
        assert_approx(nys.mass_mg, 100.0, 1e-6);

        let vit_a = units_to_mass(BioActivityDrug::VitaminARetinol, 10_000.0).unwrap();
        assert_approx(vit_a.mass_mcg, 3_000.0, 1e-6);
        assert_approx(vit_a.mass_mg, 3.0, 1e-6);

        let vit_d = mcg_to_units(BioActivityDrug::VitaminD, 25.0).unwrap();
        assert_approx(vit_d.units, 1_000.0, 1e-6);

        let vit_e_nat = units_to_mass(BioActivityDrug::VitaminENatural, 400.0).unwrap();
        assert_approx(vit_e_nat.mass_mg, 268.0, 1e-6);

        let vit_e_syn = units_to_mass(BioActivityDrug::VitaminESynthetic, 400.0).unwrap();
        assert_approx(vit_e_syn.mass_mg, 180.0, 1e-6);
    }

    #[test]
    fn test_hormones_warnings_and_custom_potency() {
        let ins = units_to_mass(BioActivityDrug::HumanInsulin, 100.0).unwrap();
        assert_approx(ins.mass_mg, 3.47, 1e-6);
        assert!(ins.clinical_warning.is_some());

        let oxy = units_to_mass(BioActivityDrug::Oxytocin, 10.0).unwrap();
        assert_approx(oxy.mass_mcg, 16.6667, 0.01);
        assert!(oxy.clinical_warning.is_some());

        let hep = units_to_mass(
            BioActivityDrug::CustomLotPotency {
                units_per_mg: 180.0,
            },
            5_000.0,
        )
        .unwrap();
        assert_approx(hep.mass_mg, 27.7778, 0.01);

        assert!(units_to_mass(BioActivityDrug::PenicillinGSodium, 0.0).is_err());
        assert!(ColistinDose::from_cba_mg(-10.0).is_err());
    }
}
