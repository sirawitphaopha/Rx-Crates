//! # Multi-Unit Clinical Calculators Extension (`clinical_ext` — `v0.4.1`)
//!
//! โมดูลต่อยอดสูตรคำนวณทางคลินิกแบบรองรับ **ทุกหน่วยวัด (Conventional & SI Units)**
//! อ้างอิงมาตรฐาน UpToDate / KDIGO / AASLD / GOLD:
//!
//! 1. **Measured Creatinine Clearance (`measured_crcl`):**
//!    - คำนวณจากปัสสาวะ 24 ชม. หรือแบบกำหนดเวลาเก็บ (Timed Collection)
//!    - รองรับทุกหน่วย: Urine/Serum Cr (`mg/dL`, `µmol/L`, `mmol/L`, `mg/L`, `g/L`), ปริมาตร (`mL`, `L`, `fl oz`)
//!    - แสดงผลทั้ง `mL/min`, `mL/s` และแบบปรับตาม BSA `1.73 m²` พร้อมเช็กความสมบูรณ์ของการเก็บปัสสาวะ (`mg/kg/day`)
//! 2. **FIB-4 Index (`fib4`):**
//!    - ประเมินพังผืดตับ (Liver Fibrosis) รองรับครบทั้ง **Conventional Units** (`U/L`, `count/µL`, `×10³/µL`)
//!      และ **SI Units** (`µkat/L`, `nkat/L`, `×10⁹/L`)
//!    - แยกเกณฑ์แปลผล **MASLD** (อายุ `< 65` ปี: `1.30 / 2.67`, อายุ `>= 65` ปี: `2.00 / 2.67`)
//!      และ **Non-MASLD** (`1.45 / 3.25`)
//! 3. **BODE Index (`bode`):**
//!    - ประเมินอัตราการรอดชีวิต 4 ปีในผู้ป่วย COPD (BMI, FEV₁ % pred, mMRC, 6-Minute Walk Distance)
//!    - รองรับหน่วยความยาว/ระยะทาง (`m`, `cm`, `ft`, `in`, `yd`) และน้ำหนัก (`kg`, `lb`, `stone UK`, `g`, `oz`)
//! 4. **Multi-Unit eGFRcys 2012 & UpToDate IBW/AdjBW (`multi_unit_body_renal`):**
//!    - CKD-EPI Cystatin C 2012 รองรับทั้ง `mg/L` และ `nmol/L` แสดงผลทั้ง `mL/min/1.73 m²`, `mL/s/1.73 m²`
//!      และ **De-indexed (`mL/min`, `mL/s`)** เมื่อระบุส่วนสูง/น้ำหนัก
//!    - IBW & AdjBW แบบ UpToDate ที่คืนค่า `AdjBW = None (N/A)` เมื่อน้ำหนักอยู่ในช่วง `< 120% IBW`
//!    - BMI-Based IBW (`หญิง 21.5`, `ชาย 23.0`) พร้อมแปลงหน่วยน้ำหนักข้าม `kg / lb / stone (UK)`
//! 5. **Transferrin Saturation (`iron_studies`):**
//!    - คำนวณ `TSAT (%)` รองรับทั้ง Conventional (`mcg/dL`) และ SI (`µmol/L`) พร้อมเกณฑ์แยกเพศ

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & MULTI-UNIT CONVERTERS
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum ClinicalExtError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    HeightBelowStandard { height_cm: f64, min_cm: f64 },
}

impl fmt::Display for ClinicalExtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
            Self::OutOfRange {
                field,
                value,
                min,
                max,
            } => {
                write!(
                    f,
                    "ค่าของ '{field}' ({value}) อยู่นอกช่วงที่ยอมรับได้ [{min}..={max}]"
                )
            }
            Self::HeightBelowStandard { height_cm, min_cm } => {
                write!(
                    f,
                    "ส่วนสูง {height_cm:.1} cm ต่ำกว่าเกณฑ์มาตรฐานของสูตร ({min_cm:.1} cm)"
                )
            }
        }
    }
}

impl std::error::Error for ClinicalExtError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, ClinicalExtError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ClinicalExtError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, ClinicalExtError> {
    if !value.is_finite() || value < 0.0 {
        return Err(ClinicalExtError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CreatinineUnit {
    MgPerDl,
    UmolPerL,
    MmolPerL,
    MgPerL,
    GPerL,
}

impl CreatinineUnit {
    pub fn to_mg_dl(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("creatinine", value)?;
        Ok(match self {
            Self::MgPerDl => v,
            Self::UmolPerL => v / 88.4,
            Self::MmolPerL => v / 0.0884,
            Self::MgPerL => v / 10.0,
            Self::GPerL => v * 100.0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UrineVolumeUnit {
    Milliliters,
    Liters,
    FluidOuncesUs,
}

impl UrineVolumeUnit {
    pub fn to_ml(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("urine_volume", value)?;
        Ok(match self {
            Self::Milliliters => v,
            Self::Liters => v * 1_000.0,
            Self::FluidOuncesUs => v * 29.573_53,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EnzymeActivityUnit {
    UnitsPerL,
    MicrokatalPerL,
    NanokatalPerL,
}

impl EnzymeActivityUnit {
    pub fn to_u_per_l(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("enzyme_activity", value)?;
        Ok(match self {
            Self::UnitsPerL => v,
            Self::MicrokatalPerL => v * 60.0,
            Self::NanokatalPerL => v * 0.06,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlateletUnit {
    CellsPerMicroL,
    ThousandsPerMicroL,
    BillionPerL,
}

impl PlateletUnit {
    pub fn to_billion_per_l(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("platelets", value)?;
        Ok(match self {
            Self::CellsPerMicroL => v / 1_000.0,
            Self::ThousandsPerMicroL | Self::BillionPerL => v,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LengthUnit {
    Meters,
    Centimeters,
    Inches,
    Feet,
    Yards,
}

impl LengthUnit {
    pub fn to_meters(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("length", value)?;
        Ok(match self {
            Self::Meters => v,
            Self::Centimeters => v / 100.0,
            Self::Inches => v * 0.0254,
            Self::Feet => v * 0.3048,
            Self::Yards => v * 0.9144,
        })
    }

    pub fn to_cm(self, value: f64) -> Result<f64, ClinicalExtError> {
        Ok(self.to_meters(value)? * 100.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WeightUnit {
    Kilograms,
    Pounds,
    StonesUk,
    Grams,
    Ounces,
}

impl WeightUnit {
    const KG_PER_LB: f64 = 0.453_592_37;
    const KG_PER_STONE_UK: f64 = 6.350_293_18;
    const KG_PER_OZ: f64 = 0.028_349_523_125;

    pub fn to_kg(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("weight", value)?;
        Ok(match self {
            Self::Kilograms => v,
            Self::Pounds => v * Self::KG_PER_LB,
            Self::StonesUk => v * Self::KG_PER_STONE_UK,
            Self::Grams => v / 1_000.0,
            Self::Ounces => v * Self::KG_PER_OZ,
        })
    }

    #[must_use]
    pub fn from_kg(self, kg: f64) -> f64 {
        match self {
            Self::Kilograms => kg,
            Self::Pounds => kg / Self::KG_PER_LB,
            Self::StonesUk => kg / Self::KG_PER_STONE_UK,
            Self::Grams => kg * 1_000.0,
            Self::Ounces => kg / Self::KG_PER_OZ,
        }
    }
}

pub fn convert_weight(
    value: f64,
    from: WeightUnit,
    to: WeightUnit,
) -> Result<f64, ClinicalExtError> {
    let kg = from.to_kg(value)?;
    Ok(to.from_kg(kg))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IronUnit {
    McgPerDl,
    UmolPerL,
    McgPerL,
    MgPerL,
}

impl IronUnit {
    pub fn to_mcg_dl(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("iron_or_tibc", value)?;
        Ok(match self {
            Self::McgPerDl => v,
            Self::UmolPerL => v * 5.5845,
            Self::McgPerL => v / 10.0,
            Self::MgPerL => v * 100.0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CystatinCUnit {
    MgPerL,
    NmolPerL,
}

impl CystatinCUnit {
    pub fn to_mg_l(self, value: f64) -> Result<f64, ClinicalExtError> {
        let v = check_positive("cystatin_c", value)?;
        Ok(match self {
            Self::MgPerL => v,
            Self::NmolPerL => v / 74.9457,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ExtSex {
    Male,
    Female,
}

// ============================================================================
// 2. MEASURED CREATININE CLEARANCE (24-HR / TIMED URINE — ALL UNITS)
// ============================================================================
pub mod measured_crcl;

// ============================================================================
// 3. FIB-4 INDEX FOR LIVER FIBROSIS (CONVENTIONAL & SI UNITS)
// ============================================================================
pub mod fib4;

// ============================================================================
// 4. BODE INDEX FOR COPD SURVIVAL PREDICTION (MULTI-UNIT)
// ============================================================================
pub mod bode;

// ============================================================================
// 5. MULTI-UNIT eGFRcys (2012) & UPTODATE-STYLE IBW / AdjBW / BMI-IBW
// ============================================================================
pub mod multi_unit_body_renal;

// ============================================================================
// 5B. TRANSFERRIN SATURATION (TSAT — CONVENTIONAL & SI UNITS)
// ============================================================================
pub mod iron_studies;

// ============================================================================
// 6. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use bode::{calculate_bode_index, BodeInput, BodeResult};
pub use fib4::{calculate_fib4, Fib4Input, Fib4Result, Fib4RiskCategory, LiverDiseaseType};
pub use iron_studies::{calculate_tsat, TsatCategory, TsatResult};
pub use measured_crcl::{
    calculate_measured_crcl, MeasuredCrClInput, MeasuredCrClResult, UrineCollectionAdequacy,
};
pub use multi_unit_body_renal::{
    calculate_ibw_adjbw_uptodate, calculate_ibw_bmi_based, ckd_epi_cys_2012_multi_unit,
    BmiBasedIbwResult, MultiUnitEgfrCysResult, UpToDateIbwAdjBwResult,
};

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
    fn test_measured_crcl_conventional_and_si_units() {
        let conv = calculate_measured_crcl(&MeasuredCrClInput {
            urine_creatinine: 100.0,
            urine_cr_unit: CreatinineUnit::MgPerDl,
            serum_creatinine: 1.0,
            serum_cr_unit: CreatinineUnit::MgPerDl,
            urine_volume: 1_440.0,
            urine_volume_unit: UrineVolumeUnit::Milliliters,
            collection_hours: 24.0,
            bsa_m2: Some(1.73),
            weight_kg_and_sex: Some((70.0, ExtSex::Male)),
        })
        .unwrap();
        assert_approx(conv.crcl_ml_per_min, 100.0, 1e-6);
        assert_approx(conv.crcl_ml_per_sec, 1.6667, 0.001);
        assert_approx(conv.bsa_indexed_ml_per_min_173m2.unwrap(), 100.0, 1e-6);
        assert_approx(conv.urine_creatinine_mg_per_24h, 1_440.0, 1e-6);
        assert_eq!(
            conv.collection_adequacy,
            Some(UrineCollectionAdequacy::Adequate)
        );

        let si = calculate_measured_crcl(&MeasuredCrClInput {
            urine_creatinine: 8.84,
            urine_cr_unit: CreatinineUnit::MmolPerL,
            serum_creatinine: 88.4,
            serum_cr_unit: CreatinineUnit::UmolPerL,
            urine_volume: 1.44,
            urine_volume_unit: UrineVolumeUnit::Liters,
            collection_hours: 24.0,
            bsa_m2: None,
            weight_kg_and_sex: None,
        })
        .unwrap();
        assert_approx(si.crcl_ml_per_min, 100.0, 0.01);
    }

    #[test]
    fn test_fib4_conventional_si_and_masld_vs_non_masld() {
        let conv = calculate_fib4(&Fib4Input {
            disease_type: LiverDiseaseType::Masld,
            age_years: 50.0,
            platelets: 200_000.0,
            platelet_unit: PlateletUnit::CellsPerMicroL,
            ast: 40.0,
            alt: 36.0,
            enzyme_unit: EnzymeActivityUnit::UnitsPerL,
        })
        .unwrap();
        assert_approx(conv.fib4_score, 1.6667, 0.001);
        assert_eq!(conv.risk_category, Fib4RiskCategory::Indeterminate);

        let si = calculate_fib4(&Fib4Input {
            disease_type: LiverDiseaseType::Masld,
            age_years: 50.0,
            platelets: 200.0,
            platelet_unit: PlateletUnit::BillionPerL,
            ast: 40.0 / 60.0,
            alt: 36.0 / 60.0,
            enzyme_unit: EnzymeActivityUnit::MicrokatalPerL,
        })
        .unwrap();
        assert_approx(si.fib4_score, conv.fib4_score, 1e-6);

        let elderly_masld = calculate_fib4(&Fib4Input {
            disease_type: LiverDiseaseType::Masld,
            age_years: 70.0,
            platelets: 280.0,
            platelet_unit: PlateletUnit::BillionPerL,
            ast: 40.0,
            alt: 36.0,
            enzyme_unit: EnzymeActivityUnit::UnitsPerL,
        })
        .unwrap();
        assert_approx(elderly_masld.fib4_score, 1.6667, 0.001);
        assert_eq!(elderly_masld.cutoffs_used, (2.00, 2.67));
        assert_eq!(elderly_masld.risk_category, Fib4RiskCategory::LowRisk);

        let viral_high = calculate_fib4(&Fib4Input {
            disease_type: LiverDiseaseType::NonMasld,
            age_years: 60.0,
            platelets: 100.0,
            platelet_unit: PlateletUnit::BillionPerL,
            ast: 60.0,
            alt: 64.0,
            enzyme_unit: EnzymeActivityUnit::UnitsPerL,
        })
        .unwrap();
        assert_approx(viral_high.fib4_score, 4.5, 1e-6);
        assert_eq!(viral_high.risk_category, Fib4RiskCategory::HighRisk);
    }

    #[test]
    fn test_bode_index_metric_and_imperial_units() {
        let res_m = calculate_bode_index(&BodeInput {
            weight: 57.8,
            weight_unit: WeightUnit::Kilograms,
            height: 170.0,
            height_unit: LengthUnit::Centimeters,
            fev1_percent_predicted: 45.0,
            mmrc_dyspnea_grade: 3,
            walk_distance_6min: 200.0,
            walk_distance_unit: LengthUnit::Meters,
        })
        .unwrap();
        assert_eq!(res_m.component_points, (1, 2, 2, 2));
        assert_eq!(res_m.total_score, 7);
        assert_eq!(res_m.approximate_4yr_survival_percent, 18);

        let res_imp = calculate_bode_index(&BodeInput {
            weight: 180.0,
            weight_unit: WeightUnit::Pounds,
            height: 70.0,
            height_unit: LengthUnit::Inches,
            fev1_percent_predicted: 70.0,
            mmrc_dyspnea_grade: 1,
            walk_distance_6min: 1_200.0,
            walk_distance_unit: LengthUnit::Feet,
        })
        .unwrap();
        assert_eq!(res_imp.total_score, 0);
        assert_eq!(res_imp.approximate_4yr_survival_percent, 80);
    }

    #[test]
    fn test_multi_unit_egfr_cys_and_uptodate_ibw_adjbw() {
        let cys_mg = ckd_epi_cys_2012_multi_unit(
            60.0,
            ExtSex::Female,
            1.1,
            CystatinCUnit::MgPerL,
            Some((160.0, LengthUnit::Centimeters, 60.0, WeightUnit::Kilograms)),
        )
        .unwrap();
        let cys_nmol = ckd_epi_cys_2012_multi_unit(
            60.0,
            ExtSex::Female,
            1.1 * 74.9457,
            CystatinCUnit::NmolPerL,
            None,
        )
        .unwrap();
        assert_approx(cys_mg.egfr_indexed_ml_per_min_173m2, 63.85, 0.1);
        assert_approx(
            cys_mg.egfr_indexed_ml_per_min_173m2,
            cys_nmol.egfr_indexed_ml_per_min_173m2,
            1e-4,
        );
        assert!(cys_mg.egfr_deindexed_ml_per_min.is_some());

        let non_obese = calculate_ibw_adjbw_uptodate(
            ExtSex::Male,
            70.0,
            LengthUnit::Inches,
            80.0,
            WeightUnit::Kilograms,
        )
        .unwrap();
        assert_approx(non_obese.ibw_kg, 73.0, 1e-6);
        assert!(non_obese.adjbw_kg.is_none());

        let obese = calculate_ibw_adjbw_uptodate(
            ExtSex::Male,
            70.0,
            LengthUnit::Inches,
            100.0,
            WeightUnit::Kilograms,
        )
        .unwrap();
        assert_approx(obese.adjbw_kg.unwrap(), 83.8, 1e-6);
        assert_approx(obese.adjbw_lb.unwrap(), 83.8 * 2.204_622_6, 0.1);
    }

    #[test]
    fn test_weight_unit_conversions_including_uk_stone() {
        let st_to_lb = convert_weight(10.0, WeightUnit::StonesUk, WeightUnit::Pounds).unwrap();
        assert_approx(st_to_lb, 140.0, 1e-4);

        let st_to_kg = convert_weight(10.0, WeightUnit::StonesUk, WeightUnit::Kilograms).unwrap();
        assert_approx(st_to_kg, 63.5029, 0.001);

        let kg_to_st = convert_weight(70.0, WeightUnit::Kilograms, WeightUnit::StonesUk).unwrap();
        assert_approx(kg_to_st, 11.0231, 0.001);
    }

    #[test]
    fn test_bmi_based_ibw_female_and_male() {
        let fem = calculate_ibw_bmi_based(ExtSex::Female, 160.0, LengthUnit::Centimeters).unwrap();
        assert_approx(fem.target_bmi_used, 21.5, 1e-6);
        assert_approx(fem.ibw_kg, 55.04, 1e-4);

        let male = calculate_ibw_bmi_based(ExtSex::Male, 175.0, LengthUnit::Centimeters).unwrap();
        assert_approx(male.target_bmi_used, 23.0, 1e-6);
        assert_approx(male.ibw_kg, 70.4375, 1e-4);
        assert_approx(male.ibw_stones_uk, 70.4375 / 6.350_293_18, 0.001);
    }

    #[test]
    fn test_tsat_conventional_si_and_sex_cutoffs() {
        let low = calculate_tsat(
            50.0,
            IronUnit::McgPerDl,
            350.0,
            IronUnit::McgPerDl,
            Some(ExtSex::Female),
        )
        .unwrap();
        assert_approx(low.tsat_percent, 14.2857, 0.01);
        assert_eq!(low.category, TsatCategory::LowIronDeficiency);

        let high_f = calculate_tsat(
            130.0,
            IronUnit::McgPerDl,
            300.0,
            IronUnit::McgPerDl,
            Some(ExtSex::Female),
        )
        .unwrap();
        assert_approx(high_f.tsat_percent, 43.3333, 0.01);
        assert_eq!(high_f.category, TsatCategory::HighIronOverloadSuspected);

        let norm_m = calculate_tsat(
            130.0,
            IronUnit::McgPerDl,
            300.0,
            IronUnit::McgPerDl,
            Some(ExtSex::Male),
        )
        .unwrap();
        assert_eq!(norm_m.category, TsatCategory::Normal);

        let si = calculate_tsat(
            17.91,
            IronUnit::UmolPerL,
            53.73,
            IronUnit::UmolPerL,
            None,
        )
        .unwrap();
        assert_approx(si.tsat_percent, 33.3333, 0.01);
        assert_eq!(si.category, TsatCategory::Normal);
    }
}
