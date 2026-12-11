//! # Specialty Clinical Dosing & Hepatic MELD Scores (`specialty`)
//!
//! โมดูลสูตรคำนวณยาเฉพาะทางและประเมินความรุนแรงของโรคตับ (Roadmap v0.2.0 — Item 1C):
//! 1. **Carboplatin Dosing (`calvert`):** สมการ Calvert พร้อม Guardrail จำกัดเพดาน GFR <= 125 mL/min ตามแนวทาง FDA / GOG
//! 2. **IV Iron Deficit (`ganzoni`):** สมการ Ganzoni สำหรับคำนวณปริมาณธาตุเหล็กที่ขาด (รองรับทั้งผู้ใหญ่ >= 35 kg และเด็ก < 35 kg)
//! 3. **Hepatic MELD Suite (`meld`):** คำนวณคะแนน **Original MELD**, **MELD-Na (UNOS 2016)** และ **MELD 3.0 (OPTN 2023)**
//!    พร้อมการจำกัดขอบเขตค่าแล็บและเกณฑ์การฟอกไตตามมาตรฐานสากล

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum SpecialtyError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    InvalidClinicalCondition { reason: &'static str },
}

impl fmt::Display for SpecialtyError {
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
            Self::InvalidClinicalCondition { reason } => {
                write!(f, "เงื่อนไขทางคลินิกไม่ถูกต้อง: {reason}")
            }
        }
    }
}

impl std::error::Error for SpecialtyError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, SpecialtyError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(SpecialtyError::NonPositiveValue { field, value });
    }
    Ok(value)
}

// ============================================================================
// 2. CARBOPLATIN DOSING (CALVERT FORMULA)
// ============================================================================
pub mod calvert {
    use super::{check_positive, SpecialtyError};

    pub const FDA_MAX_GFR_CAP_ML_MIN: f64 = 125.0;

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct CarboplatinDoseResult {
        pub dose_mg: f64,
        pub gfr_used_ml_min: f64,
        pub was_gfr_capped: bool,
        pub target_auc: f64,
    }

    pub fn carboplatin_calvert_dose(
        target_auc: f64,
        gfr_ml_min: f64,
        apply_fda_gfr_cap: bool,
    ) -> Result<CarboplatinDoseResult, SpecialtyError> {
        let auc = check_positive("target_auc", target_auc)?;
        if auc > 10.0 {
            return Err(SpecialtyError::OutOfRange {
                field: "target_auc",
                value: auc,
                min: 0.1,
                max: 10.0,
            });
        }
        let raw_gfr = check_positive("gfr_ml_min", gfr_ml_min)?;

        let was_capped = apply_fda_gfr_cap && raw_gfr > FDA_MAX_GFR_CAP_ML_MIN;
        let gfr_used = if was_capped {
            FDA_MAX_GFR_CAP_ML_MIN
        } else {
            raw_gfr
        };

        let dose_mg = auc * (gfr_used + 25.0);

        Ok(CarboplatinDoseResult {
            dose_mg,
            gfr_used_ml_min: gfr_used,
            was_gfr_capped: was_capped,
            target_auc: auc,
        })
    }
}

// ============================================================================
// 3. IV IRON DEFICIT (GANZONI FORMULA)
// ============================================================================
pub mod ganzoni {
    use super::{check_positive, SpecialtyError};

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct IronDeficitResult {
        pub hemoglobin_iron_deficit_mg: f64,
        pub iron_stores_mg: f64,
        pub total_iron_deficit_mg: f64,
        pub rounded_up_100mg: f64,
    }

    pub fn ganzoni_iron_deficit(
        weight_kg: f64,
        actual_hb_g_dl: f64,
        target_hb_g_dl: f64,
        custom_iron_stores_mg: Option<f64>,
    ) -> Result<IronDeficitResult, SpecialtyError> {
        let w = check_positive("weight_kg", weight_kg)?;
        let actual_hb = check_positive("actual_hb_g_dl", actual_hb_g_dl)?;
        let target_hb = check_positive("target_hb_g_dl", target_hb_g_dl)?;

        if actual_hb >= target_hb {
            return Err(SpecialtyError::InvalidClinicalCondition {
                reason: "ระดับ Hemoglobin เป้าหมายต้องสูงกว่า Hemoglobin ปัจจุบัน",
            });
        }

        let stores = match custom_iron_stores_mg {
            Some(s) => {
                if !s.is_finite() || s < 0.0 {
                    return Err(SpecialtyError::OutOfRange {
                        field: "custom_iron_stores_mg",
                        value: s,
                        min: 0.0,
                        max: 2000.0,
                    });
                }
                s
            }
            None => {
                if w >= 35.0 {
                    500.0
                } else {
                    15.0 * w
                }
            }
        };

        let hb_deficit = w * (target_hb - actual_hb) * 2.4;
        let total = hb_deficit + stores;
        let rounded_100 = (total / 100.0).ceil() * 100.0;

        Ok(IronDeficitResult {
            hemoglobin_iron_deficit_mg: hb_deficit,
            iron_stores_mg: stores,
            total_iron_deficit_mg: total,
            rounded_up_100mg: rounded_100,
        })
    }
}

// ============================================================================
// 4. HEPATIC MELD / MELD-NA / MELD 3.0 SUITE (UNOS / OPTN)
// ============================================================================
pub mod meld {
    use super::{check_positive, SpecialtyError};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum PatientSex {
        Male,
        Female,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct MeldInput {
        pub sex: PatientSex,
        pub bilirubin_mg_dl: f64,
        pub inr: f64,
        pub creatinine_mg_dl: f64,
        pub sodium_meq_l: Option<f64>,
        pub albumin_g_dl: Option<f64>,
        pub dialysis_twice_in_past_week: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct MeldScores {
        pub original_meld: u8,
        pub meld_na: Option<u8>,
        pub meld_3_0: Option<u8>,
        pub estimated_90_day_mortality_band: &'static str,
    }

    fn clamp_meld_score(raw: f64) -> u8 {
        let rounded = raw.round().clamp(6.0, 40.0);
        rounded as u8
    }

    fn mortality_band_for_score(score: u8) -> &'static str {
        match score {
            0..=9 => "~1.9% (Low 90-day mortality)",
            10..=19 => "~6.0% (Moderate 90-day mortality)",
            20..=29 => "~19.6% (High 90-day mortality)",
            30..=39 => "~52.6% (Very high 90-day mortality)",
            _ => "~71.3% (Critical 90-day mortality)",
        }
    }

    pub fn evaluate_meld_scores(input: &MeldInput) -> Result<MeldScores, SpecialtyError> {
        let bili_raw = check_positive("bilirubin_mg_dl", input.bilirubin_mg_dl)?;
        let inr_raw = check_positive("inr", input.inr)?;
        let cr_raw = check_positive("creatinine_mg_dl", input.creatinine_mg_dl)?;

        let bili = bili_raw.max(1.0);
        let inr = inr_raw.max(1.0);

        let cr_orig = if input.dialysis_twice_in_past_week {
            4.0
        } else {
            cr_raw.clamp(1.0, 4.0)
        };
        let orig_raw =
            10.0 * (0.957 * cr_orig.ln() + 0.378 * bili.ln() + 1.120 * inr.ln() + 0.643);
        let original_meld = clamp_meld_score(orig_raw);

        let meld_na = match input.sodium_meq_l {
            Some(na_raw) => {
                let na = check_positive("sodium_meq_l", na_raw)?.clamp(125.0, 137.0);
                if original_meld > 11 {
                    let m = f64::from(original_meld);
                    let na_diff = 137.0 - na;
                    let raw_na = m + 1.32 * na_diff - (0.033 * m * na_diff);
                    Some(clamp_meld_score(raw_na))
                } else {
                    Some(original_meld)
                }
            }
            None => None,
        };

        let meld_3_0 = match (input.sodium_meq_l, input.albumin_g_dl) {
            (Some(na_raw), Some(alb_raw)) => {
                let na = check_positive("sodium_meq_l", na_raw)?.clamp(125.0, 137.0);
                let alb = check_positive("albumin_g_dl", alb_raw)?.clamp(1.5, 3.5);
                let cr_3 = if input.dialysis_twice_in_past_week {
                    3.0
                } else {
                    cr_raw.clamp(1.0, 3.0)
                };

                let female_term = match input.sex {
                    PatientSex::Female => 1.33,
                    PatientSex::Male => 0.0,
                };
                let na_diff = 137.0 - na;
                let alb_diff = 3.5 - alb;
                let ln_bili = bili.ln();
                let ln_cr = cr_3.ln();
                let ln_inr = inr.ln();

                let raw_3 = female_term
                    + (4.56 * ln_bili)
                    + (0.82 * na_diff)
                    - (0.24 * na_diff * ln_bili)
                    + (9.09 * ln_inr)
                    + (11.14 * ln_cr)
                    + (1.85 * alb_diff)
                    - (1.83 * alb_diff * ln_cr)
                    + 6.0;

                Some(clamp_meld_score(raw_3))
            }
            _ => None,
        };

        let reference_score = meld_3_0.or(meld_na).unwrap_or(original_meld);

        Ok(MeldScores {
            original_meld,
            meld_na,
            meld_3_0,
            estimated_90_day_mortality_band: mortality_band_for_score(reference_score),
        })
    }
}

// ============================================================================
// 5. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use calvert::{carboplatin_calvert_dose, CarboplatinDoseResult, FDA_MAX_GFR_CAP_ML_MIN};
pub use ganzoni::{ganzoni_iron_deficit, IronDeficitResult};
pub use meld::{evaluate_meld_scores, MeldInput, MeldScores, PatientSex};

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
    fn test_carboplatin_calvert_with_and_without_cap() {
        let normal = carboplatin_calvert_dose(5.0, 80.0, true).unwrap();
        assert_approx(normal.dose_mg, 525.0, 1e-6);
        assert!(!normal.was_gfr_capped);
        assert_approx(normal.gfr_used_ml_min, 80.0, 1e-6);

        let capped = carboplatin_calvert_dose(6.0, 140.0, true).unwrap();
        assert_approx(capped.dose_mg, 900.0, 1e-6);
        assert!(capped.was_gfr_capped);
        assert_approx(capped.gfr_used_ml_min, 125.0, 1e-6);

        let uncapped = carboplatin_calvert_dose(6.0, 140.0, false).unwrap();
        assert_approx(uncapped.dose_mg, 990.0, 1e-6);
        assert!(!uncapped.was_gfr_capped);

        assert!(carboplatin_calvert_dose(0.0, 80.0, true).is_err());
    }

    #[test]
    fn test_ganzoni_iron_deficit() {
        let adult = ganzoni_iron_deficit(60.0, 8.5, 12.0, None).unwrap();
        assert_approx(adult.hemoglobin_iron_deficit_mg, 504.0, 1e-6);
        assert_approx(adult.iron_stores_mg, 500.0, 1e-6);
        assert_approx(adult.total_iron_deficit_mg, 1004.0, 1e-6);
        assert_approx(adult.rounded_up_100mg, 1100.0, 1e-6);

        let child = ganzoni_iron_deficit(20.0, 9.0, 12.0, None).unwrap();
        assert_approx(child.iron_stores_mg, 300.0, 1e-6);
        assert_approx(child.total_iron_deficit_mg, 444.0, 1e-6);
        assert_approx(child.rounded_up_100mg, 500.0, 1e-6);

        assert!(ganzoni_iron_deficit(60.0, 13.0, 12.0, None).is_err());
    }

    #[test]
    fn test_meld_original_na_and_3_0() {
        let input = MeldInput {
            sex: PatientSex::Male,
            bilirubin_mg_dl: 2.0,
            inr: 1.5,
            creatinine_mg_dl: 1.5,
            sodium_meq_l: Some(130.0),
            albumin_g_dl: Some(3.0),
            dialysis_twice_in_past_week: false,
        };
        let res = evaluate_meld_scores(&input).unwrap();
        assert_eq!(res.original_meld, 17);
        assert_eq!(res.meld_na, Some(22));
        assert_eq!(res.meld_3_0, Some(22));

        let female_input = MeldInput {
            sex: PatientSex::Female,
            ..input
        };
        let res_f = evaluate_meld_scores(&female_input).unwrap();
        assert_eq!(res_f.original_meld, 17);
        assert_eq!(res_f.meld_na, Some(22));
        assert_eq!(res_f.meld_3_0, Some(24));

        let dialysis_input = MeldInput {
            sex: PatientSex::Male,
            bilirubin_mg_dl: 1.0,
            inr: 1.0,
            creatinine_mg_dl: 1.2,
            sodium_meq_l: Some(137.0),
            albumin_g_dl: Some(3.5),
            dialysis_twice_in_past_week: true,
        };
        let res_d = evaluate_meld_scores(&dialysis_input).unwrap();
        assert_eq!(res_d.original_meld, 20);
        assert_eq!(res_d.meld_3_0, Some(18));
    }
}
