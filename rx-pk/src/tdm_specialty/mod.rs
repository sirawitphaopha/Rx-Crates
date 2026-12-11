//! # Specialty Therapeutic Drug Monitoring Module (`tdm_specialty` — `v0.4.2`)
//!
//! โมดูล TDM เฉพาะทางที่เติมเต็มคลังยาที่ต้องเจาะวัดระดับยาในเลือดหน้างานโรงพยาบาล:
//! 1. **Transplant Immunosuppressants (`immunosuppressants`):**
//!    - **Tacrolimus (FK506):** ขนาดเริ่มต้นตามยีน *CYP3A5* (`*1/*1`, `*1/*3`, `*3/*3`),
//!      เป้าหมายระดับ $C_0$ ตามระยะหลังปลูกถ่ายอวัยวะ และการปรับขนาดยาแบบสัดส่วน
//!    - **Cyclosporine (CsA):** เป้าหมาย $C_0$ (Trough) และ $C_2$ (2-hr post-dose) พร้อมการปรับขนาดยา
//! 2. **Classic Antiepileptics (`antiepileptics`):**
//!    - **Carbamazepine:** ช่วงการรักษา `4–12 mg/L`, คำเตือน **CYP3A4 Auto-Induction** (ยังไม่ถึง Steady State
//!      หากกินยังไม่ครบ 21 วัน) และการปรับขนาดยาปัดตามเม็ด `200 mg` (หักครึ่งได้ `100 mg`)
//!    - **Phenobarbital:** คำนวณ Loading Dose (`Vd = 0.7 L/kg`, เพดานอัตราฉีด `60 mg/min`),
//!      ช่วงการรักษา `15–40 mg/L` และคำเตือนค่าครึ่งชีวิตยาว (`>= 14 วัน` กว่าจะถึง Steady State)
//! 3. **Triazole Antifungals (`antifungals`):**
//!    - **Voriconazole:** ปรับขนาดยาแบบ **Non-Linear PK Step Adjustment** (ห้ามใช้สัดส่วนเส้นตรง!),
//!      ดักเตือน **IV SBECD Vehicle Accumulation** เมื่อ `CrCl < 50 mL/min` และคัดกรองพิษต่อระบบประสาท/ตับ
//!    - **Posaconazole:** ประเมินระดับ Trough แยกเกณฑ์ป้องกัน (`>= 0.7 mg/L`) และรักษา (`>= 1.0 mg/L`)
//! 4. **High-Dose Methotrexate TDM (`mtx_rescue`):**
//!    - ประเมินระดับ MTX (`µmol/L`) ที่ 24, 42–48 และ 72 ชม. คำนวณขนาด **Leucovorin Rescue** (`mg/m²` & `mg`)
//!      และคัดกรองข้อบ่งชี้ **Glucarpidase (`50 units/kg IV`)** เมื่อมีภาวะ Delayed Elimination ร่วมกับไตวายเฉียบพลัน

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบข้อมูลนำเข้าในโมดูล TDM เฉพาะทาง
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum SpecialtyTdmError {
    /// ค่าตัวเลขต้องมากกว่า 0 และเป็นจำนวนจริง
    NonPositiveValue { field: &'static str, value: f64 },
    /// ค่าอยู่นอกช่วงที่ยอมรับได้
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    /// เงื่อนไขทางคลินิกไม่สมเหตุสมผล (เช่น ระดับเป้าหมายต่ำกว่าหรือเท่ากับระดับปัจจุบันใน Loading Dose)
    InvalidClinicalCondition { reason: &'static str },
}

impl fmt::Display for SpecialtyTdmError {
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

impl std::error::Error for SpecialtyTdmError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, SpecialtyTdmError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(SpecialtyTdmError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, SpecialtyTdmError> {
    if !value.is_finite() || value < 0.0 {
        return Err(SpecialtyTdmError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

// ============================================================================
// 2. TRANSPLANT IMMUNOSUPPRESSANTS (TACROLIMUS & CYCLOSPORINE)
// ============================================================================
pub mod immunosuppressants;

// ============================================================================
// 3. CLASSIC ANTIEPILEPTICS (CARBAMAZEPINE & PHENOBARBITAL)
// ============================================================================
pub mod antiepileptics;

// ============================================================================
// 4. TRIAZOLE ANTIFUNGALS (VORICONAZOLE & POSACONAZOLE)
// ============================================================================
pub mod antifungals;

// ============================================================================
// 5. HIGH-DOSE METHOTREXATE (HD-MTX) TDM & LEUCOVORIN RESCUE
// ============================================================================
pub mod mtx_rescue;

// ============================================================================
// 6. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use antiepileptics::{
    adjust_carbamazepine, phenobarbital_loading_dose, CarbamazepineTdmPlan,
    PhenobarbitalLoadingPlan,
};
pub use antifungals::{
    evaluate_posaconazole_tdm, evaluate_voriconazole_tdm, PosaconazoleIndication,
    PosaconazoleTdmResult, VoriconazoleAction, VoriconazoleRoute, VoriconazoleTdmPlan,
};
pub use immunosuppressants::{
    adjust_cyclosporine, adjust_tacrolimus_c0, tacrolimus_initial_dosing, Cyp3a5Status,
    CyclosporineAdjustmentPlan, CyclosporineSampleType, TacrolimusAdjustmentPlan,
    TacrolimusInitialPlan, TransplantPhase,
};
pub use mtx_rescue::{evaluate_hd_mtx_level, MtxEliminationStatus, MtxRescuePlan};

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
    fn test_tacrolimus_and_cyclosporine_tdm() {
        let init = tacrolimus_initial_dosing(60.0, Cyp3a5Status::ExpressorStar1Star3).unwrap();
        assert_approx(init.practical_daily_dose_mg, 9.0, 1e-6);
        assert_approx(init.practical_bid_dose_mg, 4.5, 1e-6);

        let adj = adjust_tacrolimus_c0(4.0, 5.0, 7.5, TransplantPhase::Intermediate3To12Months)
            .unwrap();
        assert_approx(adj.practical_daily_dose_mg, 6.0, 1e-6);
        assert!(!adj.toxicity_alert);

        let tox = adjust_tacrolimus_c0(6.0, 18.0, 8.0, TransplantPhase::Early0To3Months).unwrap();
        assert!(tox.toxicity_alert);
        assert_approx(tox.practical_daily_dose_mg, 3.0, 1e-6);

        let csa = adjust_cyclosporine(
            200.0,
            700.0,
            1_000.0,
            CyclosporineSampleType::C2TwoHourPostDose,
            TransplantPhase::Intermediate3To12Months,
        )
        .unwrap();
        assert_approx(csa.practical_daily_dose_mg, 275.0, 1e-6);
    }

    #[test]
    fn test_carbamazepine_and_phenobarbital_tdm() {
        let cbz_early = adjust_carbamazepine(400.0, 6.0, 8.0, 10).unwrap();
        assert!(cbz_early.auto_induction_not_steady_warning);
        assert!(!cbz_early.toxicity_alert);

        let cbz_tox = adjust_carbamazepine(800.0, 14.5, 8.0, 30).unwrap();
        assert!(!cbz_tox.auto_induction_not_steady_warning);
        assert!(cbz_tox.toxicity_alert);

        let pb = phenobarbital_loading_dose(70.0, 20.0, 0.0).unwrap();
        assert_approx(pb.estimated_vd_l, 49.0, 1e-6);
        assert_approx(pb.exact_loading_dose_mg, 980.0, 1e-6);
        assert_approx(pb.practical_loading_dose_mg, 1_000.0, 1e-6);
        assert_approx(pb.min_safe_infusion_minutes, 16.6667, 0.01);
    }

    #[test]
    fn test_voriconazole_and_posaconazole_tdm() {
        let vori_low =
            evaluate_voriconazole_tdm(200.0, 0.6, VoriconazoleRoute::Oral, Some(80.0)).unwrap();
        assert_eq!(vori_low.action, VoriconazoleAction::IncreaseDoseBy50Percent);
        assert_approx(vori_low.recommended_dose_per_bid_mg, 300.0, 1e-6);
        assert!(!vori_low.iv_sbecd_renal_warning);

        let vori_iv_ckd =
            evaluate_voriconazole_tdm(200.0, 3.0, VoriconazoleRoute::Intravenous, Some(35.0))
                .unwrap();
        assert_eq!(vori_iv_ckd.action, VoriconazoleAction::MaintainCurrentDose);
        assert!(vori_iv_ckd.iv_sbecd_renal_warning);

        let vori_tox =
            evaluate_voriconazole_tdm(200.0, 11.5, VoriconazoleRoute::Oral, None).unwrap();
        assert_eq!(
            vori_tox.action,
            VoriconazoleAction::HoldDrugAndResumeAt50Percent
        );
        assert_approx(vori_tox.recommended_dose_per_bid_mg, 100.0, 1e-6);

        let posa_tx = evaluate_posaconazole_tdm(0.8, PosaconazoleIndication::Treatment).unwrap();
        assert!(!posa_tx.is_therapeutic);
        let posa_ppx =
            evaluate_posaconazole_tdm(0.8, PosaconazoleIndication::Prophylaxis).unwrap();
        assert!(posa_ppx.is_therapeutic);
    }

    #[test]
    fn test_hd_mtx_leucovorin_rescue_and_glucarpidase() {
        let cleared = evaluate_hd_mtx_level(48.0, 0.04, 1.8, false).unwrap();
        assert_eq!(
            cleared.elimination_status,
            MtxEliminationStatus::ClearedStopLeucovorin
        );
        assert_approx(cleared.leucovorin_mg_per_dose, 0.0, 1e-6);
        assert!(!cleared.glucarpidase_indicated);

        let delayed_aki = evaluate_hd_mtx_level(48.0, 2.5, 1.8, true).unwrap();
        assert_approx(delayed_aki.leucovorin_mg_per_m2_per_dose, 50.0, 1e-6);
        assert_approx(delayed_aki.leucovorin_mg_per_dose, 90.0, 1e-6);
        assert_eq!(delayed_aki.leucovorin_interval_hours, 6);
        assert!(delayed_aki.glucarpidase_indicated);

        let critical = evaluate_hd_mtx_level(48.0, 8.0, 1.8, false).unwrap();
        assert_eq!(
            critical.elimination_status,
            MtxEliminationStatus::DelayedSevereCritical
        );
        assert_approx(critical.leucovorin_mg_per_dose, 180.0, 1e-6);
        assert_eq!(critical.leucovorin_interval_hours, 3);
        assert!(critical.glucarpidase_indicated);
    }
}
