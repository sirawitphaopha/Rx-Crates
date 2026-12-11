//! # Extended TDM & ICU Antimicrobials Module (`pk_extended`)
//!
//! โมดูลต่อยอดเภสัชจลนศาสตร์คลินิก (TDM) และยาต้านจุลชีพวิกฤต (Audit หมวด A):
//! 1. **Colistin Dosing (`colistin`):** อ้างอิง International Consensus Guidelines for Optimal Use
//!    of Polymyxins (Tsuji et al., 2019) — Loading Dose (`300 mg CBA` / `9 MIU`) และ Maintenance Dose
//!    ตามช่วง CrCl (0 ถึง >= 90 mL/min) รวมถึง IHD, CRRT และ SLED แปลงครบทั้ง `mg CBA`, `MIU` และ `mg CMS`
//! 2. **Aminoglycosides Traditional Dosing (`aminoglycosides_traditional`):** การให้ยาแบบหลายมื้อต่อวัน
//!    (Multiple-Daily) สำหรับเคสที่ไม่เหมาะกับ Hartford Nomogram (เช่น CrCl < 20, ตั้งครรภ์, Burn, Endocarditis Synergy)
//! 3. **Valproic Acid (`valproate`):** ประเมิน Free Valproate และ Albumin-Normalized Total Valproate
//!    ด้วยสมการ Parent (1993) & Hermida-Tutor (2005) ในภาวะ Hypoalbuminemia
//! 4. **Theophylline / Aminophylline (`theophylline`):** คำนวณ Loading Dose (แยก Salt Factor 1.0 vs 0.8)
//!    และ Continuous Maintenance Infusion ตามภาวะผู้ป่วย (Smoker, CHF, Cirrhosis, Elderly)
//! 5. **Lithium (`lithium`):** ปรับขนาดยาตามหลัก Linear PK พร้อมคัดกรองภาวะพิษ (Lithium Toxicity)

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum ExtendedPkError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    InvalidClinicalCondition { reason: &'static str },
}

impl fmt::Display for ExtendedPkError {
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

impl std::error::Error for ExtendedPkError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, ExtendedPkError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ExtendedPkError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, ExtendedPkError> {
    if !value.is_finite() || value < 0.0 {
        return Err(ExtendedPkError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

// ============================================================================
// 2. COLISTIN DOSING BY CRCL & RRT (2019 INTERNATIONAL CONSENSUS)
// ============================================================================
pub mod colistin;

// ============================================================================
// 3. AMINOGLYCOSIDES TRADITIONAL (MULTIPLE-DAILY) DOSING
// ============================================================================
pub mod aminoglycosides_traditional;

// ============================================================================
// 4. VALPROIC ACID ALBUMIN CORRECTION (PARENT 1993 / HERMIDA-TUTOR 2005)
// ============================================================================
pub mod valproate;

// ============================================================================
// 5. THEOPHYLLINE & AMINOPHYLLINE (LOADING & CONTINUOUS MAINTENANCE)
// ============================================================================
pub mod theophylline;

// ============================================================================
// 6. LITHIUM LINEAR PK DOSE ADJUSTMENT & TOXICITY SCREENING
// ============================================================================
pub mod lithium;

// ============================================================================
// 7. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use aminoglycosides_traditional::{
    plan_traditional_aminoglycoside, TraditionalAgIndication, TraditionalAgInterval,
    TraditionalAgPlan, TraditionalAminoglycoside,
};
pub use colistin::{
    plan_colistin_iv_dosing, ColistinDosingPlan, ColistinRenalMode, ColistinTripleUnit,
};
pub use lithium::{adjust_lithium_linear_pk, LithiumAdjustmentPlan, LithiumIndication};
pub use theophylline::{
    plan_theophylline_iv, TheophyllineIvPlan, TheophyllinePatientProfile, TheophyllineSalt,
};
pub use valproate::{correct_valproate_for_albumin, CorrectedValproateResult};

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
    fn test_colistin_consensus_dosing_crcl_and_rrt() {
        let normal = plan_colistin_iv_dosing(ColistinRenalMode::CrCl(75.0)).unwrap();
        assert_approx(normal.loading_dose.mg_cba, 300.0, 1e-6);
        assert_approx(normal.loading_dose.million_iu, 9.0, 1e-6);
        assert_approx(normal.loading_dose.mg_cms, 720.0, 1e-6);
        assert_approx(normal.maintenance_daily_dose.mg_cba, 300.0, 1e-6);
        assert_approx(normal.maintenance_q12h_dose.mg_cba, 150.0, 1e-6);
        assert!(!normal.arc_subtherapeutic_warning);

        let arc = plan_colistin_iv_dosing(ColistinRenalMode::CrCl(110.0)).unwrap();
        assert_approx(arc.maintenance_daily_dose.mg_cba, 360.0, 1e-6);
        assert_approx(arc.maintenance_q12h_dose.mg_cba, 180.0, 1e-6);
        assert!(arc.arc_subtherapeutic_warning);

        let ihd = plan_colistin_iv_dosing(ColistinRenalMode::IntermittentHemodialysis {
            session_hours: 4.0,
        })
        .unwrap();
        assert_approx(ihd.maintenance_daily_dose.mg_cba, 130.0, 1e-6);
        assert_approx(ihd.dialysis_supplement_dose.unwrap().mg_cba, 50.0, 1e-6);

        let crrt = plan_colistin_iv_dosing(ColistinRenalMode::Crrt).unwrap();
        assert_approx(crrt.maintenance_daily_dose.mg_cba, 440.0, 1e-6);
        assert_approx(crrt.maintenance_q12h_dose.mg_cba, 220.0, 1e-6);

        let sled = plan_colistin_iv_dosing(ColistinRenalMode::Sled {
            session_hours: 10.0,
        })
        .unwrap();
        assert_approx(sled.dialysis_supplement_dose.unwrap().mg_cba, 130.0, 1e-6);
    }

    #[test]
    fn test_traditional_aminoglycoside_dosing() {
        let gn = plan_traditional_aminoglycoside(
            TraditionalAminoglycoside::Gentamicin,
            TraditionalAgIndication::GramNegativeStandard,
            70.0,
            80.0,
        )
        .unwrap();
        assert_approx(gn.loading_dose_mg, 140.0, 1e-6);
        assert_approx(gn.maintenance_dose_mg, 120.0, 1e-6);
        assert_eq!(gn.interval, TraditionalAgInterval::Every8Hours);

        let syn = plan_traditional_aminoglycoside(
            TraditionalAminoglycoside::Gentamicin,
            TraditionalAgIndication::GramPositiveSynergy,
            70.0,
            70.0,
        )
        .unwrap();
        assert_approx(syn.maintenance_dose_mg, 70.0, 1e-6);
        assert_approx(syn.target_trough_max_mg_l, 1.0, 1e-6);

        let esrd = plan_traditional_aminoglycoside(
            TraditionalAminoglycoside::Gentamicin,
            TraditionalAgIndication::GramNegativeStandard,
            70.0,
            15.0,
        )
        .unwrap();
        assert_eq!(
            esrd.interval,
            TraditionalAgInterval::DoseByLevelsAfterLoading
        );

        assert!(plan_traditional_aminoglycoside(
            TraditionalAminoglycoside::Amikacin,
            TraditionalAgIndication::GramPositiveSynergy,
            70.0,
            80.0
        )
        .is_err());
    }

    #[test]
    fn test_valproate_albumin_correction() {
        let vpa = correct_valproate_for_albumin(45.0, 2.5).unwrap();
        assert_approx(vpa.predicted_free_fraction_percent, 21.665, 0.05);
        assert_approx(vpa.estimated_free_mg_l, 9.75, 0.05);
        assert_approx(vpa.normalized_total_mg_l, 150.0, 0.5);
        assert!(!vpa.binding_saturation_warning);

        let vpa_high = correct_valproate_for_albumin(85.0, 3.0).unwrap();
        assert!(vpa_high.binding_saturation_warning);
    }

    #[test]
    fn test_theophylline_and_aminophylline_dosing() {
        let amino = plan_theophylline_iv(
            TheophyllineSalt::Aminophylline,
            TheophyllinePatientProfile::HealthyNonSmokerAdult,
            70.0,
            12.0,
            0.0,
        )
        .unwrap();
        assert_approx(amino.loading_dose_mg, 525.0, 1e-6);
        assert_approx(amino.maintenance_rate_mg_per_hr, 35.0, 1e-6);

        let cirr = plan_theophylline_iv(
            TheophyllineSalt::Theophylline,
            TheophyllinePatientProfile::LiverCirrhosis,
            70.0,
            10.0,
            4.0,
        )
        .unwrap();
        assert_approx(cirr.loading_dose_mg, 210.0, 1e-6);
        assert_approx(cirr.maintenance_rate_mg_per_hr, 14.0, 1e-6);
    }

    #[test]
    fn test_lithium_linear_pk_and_toxicity() {
        let plan =
            adjust_lithium_linear_pk(900.0, 0.5, 0.8, LithiumIndication::Maintenance).unwrap();
        assert_approx(plan.exact_new_daily_dose_mg, 1440.0, 1e-6);
        assert_approx(plan.practical_new_daily_dose_mg, 1500.0, 1e-6);
        assert_approx(plan.predicted_trough_meq_l, 0.8333, 0.01);
        assert!(!plan.toxicity_alert);

        let tox =
            adjust_lithium_linear_pk(1200.0, 1.8, 0.8, LithiumIndication::Maintenance).unwrap();
        assert!(tox.toxicity_alert);
    }
}
