//! # Clinical Scores, Cardiovascular Risk (ASCVD & PREVENT), Glycemic & Lipid Suite (`scores`)
//!
//! โมดูลคะแนนประเมินทางคลินิกและสมการโรคเรื้อรังสำหรับเภสัชกร (Audit หมวด D + Cardiometabolic Expansion):
//! 1. **Naranjo ADR Probability Scale (`naranjo`):** ประเมินความสัมพันธ์ของอาการไม่พึงประสงค์จากยา (10 ข้อ)
//! 2. **Atrial Fibrillation Risk (`afib`):** คะแนน **CHA₂DS₂-VASc** และ **HAS-BLED**
//! 3. **Cardiovascular 10-Year Risk (`cv_risk`):**
//!    - **2013 ACC/AHA Pooled Cohort Equations (ASCVD 10-Year)**
//!    - **AHA PREVENT Equations (Khan et al., *Circulation* 2024 — Race-free Base Model):**
//!      คำนวณทั้ง **10-Year Total CVD Risk** และ **10-Year ASCVD Risk** พร้อมเกณฑ์แปลผล 2026 ACC/AHA
//! 4. **Glycemic Bidirectional Converters (`glycemic`):**
//!    - **HbA1c (NGSP % ↔ IFCC mmol/mol) ↔ eAG (mg/dL & mmol/L)** (ADAG Equation)
//!    - **Fructosamine (µmol/L) ↔ HbA1c (%) ↔ Average Glucose (mg/dL & mmol/L)** (Cohen et al., 2003)
//! 5. **LDL-C Calculation Suite (`lipid`):**
//!    - **สูตรที่ใช้ Triglyceride (TG-Dependent):** Friedewald (1972), **Sampson-NIH (2020)** (รองรับ TG สูงถึง 800 mg/dL),
//!      Hattori (1998) และ Chen (2010)
//!    - **สูตรที่ไม่ใช้ Triglyceride (TG-Independent):** **De Cordova (2013)** (`0.7516 × (TC - HDL)`)
//!    - พร้อมคำนวณ **Non-HDL-C**, **TC/HDL Ratio** และ **TG/HDL Ratio**

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum ScoreError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    InvalidClinicalInput { reason: &'static str },
}

impl fmt::Display for ScoreError {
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
                    "ค่าของ '{field}' ({value}) อยู่นอกช่วงที่สมการรองรับ [{min}..={max}]"
                )
            }
            Self::InvalidClinicalInput { reason } => {
                write!(f, "ข้อมูลทางคลินิกไม่ถูกต้อง: {reason}")
            }
        }
    }
}

impl std::error::Error for ScoreError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, ScoreError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ScoreError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_range(field: &'static str, value: f64, min: f64, max: f64) -> Result<f64, ScoreError> {
    if !value.is_finite() || value < min || value > max {
        return Err(ScoreError::OutOfRange {
            field,
            value,
            min,
            max,
        });
    }
    Ok(value)
}

// ============================================================================
// 2. NARANJO ADR PROBABILITY ALGORITHM (10 QUESTIONS)
// ============================================================================
pub mod naranjo;

// ============================================================================
// 3. ATRIAL FIBRILLATION SCORES (CHA2DS2-VASc & HAS-BLED)
// ============================================================================
pub mod afib;

// ============================================================================
// 4. CARDIOVASCULAR 10-YEAR RISK: 2013 ASCVD (PCE) & AHA PREVENT (2024/2026)
// ============================================================================
pub mod cv_risk;

// ============================================================================
// 5. GLYCEMIC BIDIRECTIONAL CONVERTERS (HbA1c <-> eAG <-> FRUCTOSAMINE)
// ============================================================================
pub mod glycemic;

// ============================================================================
// 6. LDL-C CALCULATION SUITE (TG-DEPENDENT & TG-INDEPENDENT FORMULAS)
// ============================================================================
pub mod lipid;

// ============================================================================
// 7. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use afib::{
    evaluate_cha2ds2_vasc, evaluate_has_bled, Cha2ds2VascInput, Cha2ds2VascResult, HasBledInput,
    HasBledResult,
};
pub use cv_risk::{
    ascvd_pce_2013, prevent_10yr_base, AscvdPceInput, AscvdPceResult, CvRiskCategory, CvSex,
    PceRace, Prevent10YearResult, PreventInput,
};
pub use glycemic::{
    from_average_glucose_mg_dl, from_average_glucose_mmol_l, from_fructosamine_umol_l,
    from_hba1c_ifcc_mmol_mol, from_hba1c_percent, GlycemicEquivalence,
};
pub use lipid::{evaluate_ldl_panel, ldl_de_cordova, LdlCalculationReport, LdlCategory};
pub use naranjo::{evaluate_naranjo_adr, NaranjoAnswer, NaranjoCategory, NaranjoInput, NaranjoResult};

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
    fn test_naranjo_adr_algorithm() {
        let prob = NaranjoInput {
            q1_previous_conclusive_reports: NaranjoAnswer::Yes,
            q2_appeared_after_drug: NaranjoAnswer::Yes,
            q3_improved_on_discontinuation: NaranjoAnswer::Yes,
            q5_alternative_causes_present: NaranjoAnswer::No,
            q10_confirmed_by_objective_evidence: NaranjoAnswer::Yes,
            ..NaranjoInput::default()
        };
        let res = evaluate_naranjo_adr(&prob);
        assert_eq!(res.total_score, 7);
        assert_eq!(res.category, NaranjoCategory::Probable);

        let def = NaranjoInput {
            q4_reappeared_on_readministration: NaranjoAnswer::Yes,
            ..prob
        };
        let res_def = evaluate_naranjo_adr(&def);
        assert_eq!(res_def.total_score, 9);
        assert_eq!(res_def.category, NaranjoCategory::Definite);
    }

    #[test]
    fn test_cha2ds2_vasc_and_has_bled() {
        let chads = evaluate_cha2ds2_vasc(&Cha2ds2VascInput {
            chf: false,
            hypertension: true,
            age_years: 76,
            diabetes: true,
            prior_stroke_tia_te: false,
            vascular_disease: false,
            is_female: true,
        });
        assert_eq!(chads.score, 5);
        assert!(chads.anticoagulation_recommended);

        let bled = evaluate_has_bled(&HasBledInput {
            uncontrolled_hypertension: true,
            abnormal_renal_function: false,
            abnormal_liver_function: false,
            prior_stroke: false,
            bleeding_history_or_predisposition: false,
            labile_inr: false,
            elderly_over_65: true,
            concomitant_antiplatelet_or_nsaid: true,
            alcohol_excess: false,
        });
        assert_eq!(bled.score, 3);
        assert!(bled.high_bleeding_risk);
    }

    #[test]
    fn test_ascvd_pce_2013_benchmarks() {
        let wm = ascvd_pce_2013(&AscvdPceInput {
            age_years: 55.0,
            sex: CvSex::Male,
            race: PceRace::WhiteOrOther,
            total_cholesterol_mg_dl: 213.0,
            hdl_mg_dl: 50.0,
            systolic_bp_mmhg: 120.0,
            on_hypertension_treatment: false,
            has_diabetes: false,
            is_current_smoker: false,
        })
        .unwrap();
        assert_approx(wm.risk_10_year_percent, 5.38, 0.15);
        assert_eq!(wm.risk_category, CvRiskCategory::Borderline);

        let wf = ascvd_pce_2013(&AscvdPceInput {
            age_years: 55.0,
            sex: CvSex::Female,
            race: PceRace::WhiteOrOther,
            total_cholesterol_mg_dl: 213.0,
            hdl_mg_dl: 50.0,
            systolic_bp_mmhg: 120.0,
            on_hypertension_treatment: false,
            has_diabetes: false,
            is_current_smoker: false,
        })
        .unwrap();
        assert_approx(wf.risk_10_year_percent, 2.05, 0.15);
        assert_eq!(wf.risk_category, CvRiskCategory::Low);
    }

    #[test]
    fn test_aha_prevent_10yr_base_model() {
        let res_m = prevent_10yr_base(&PreventInput {
            age_years: 55.0,
            sex: CvSex::Male,
            total_cholesterol_mg_dl: 200.0,
            hdl_mg_dl: 50.0,
            systolic_bp_mmhg: 130.0,
            egfr_ml_min_173m2: 90.0,
            has_diabetes: false,
            is_current_smoker: false,
            on_antihypertensive: false,
            on_statin: false,
        })
        .unwrap();
        assert_approx(res_m.total_cvd_10yr_percent, 4.74, 0.05);
        assert_approx(res_m.ascvd_10yr_percent, 3.12, 0.05);
        assert_eq!(res_m.ascvd_category_2026, CvRiskCategory::Borderline);
        assert!(!res_m.elevated_total_cvd_for_htn_guideline);

        let res_f_high = prevent_10yr_base(&PreventInput {
            age_years: 65.0,
            sex: CvSex::Female,
            total_cholesterol_mg_dl: 240.0,
            hdl_mg_dl: 40.0,
            systolic_bp_mmhg: 150.0,
            egfr_ml_min_173m2: 50.0,
            has_diabetes: true,
            is_current_smoker: true,
            on_antihypertensive: true,
            on_statin: false,
        })
        .unwrap();
        assert!(res_f_high.ascvd_10yr_percent >= 10.0);
        assert_eq!(res_f_high.ascvd_category_2026, CvRiskCategory::High);
        assert!(res_f_high.elevated_total_cvd_for_htn_guideline);
    }

    #[test]
    fn test_glycemic_bidirectional_a1c_glucose_fructosamine() {
        let from_a1c = from_hba1c_percent(7.0).unwrap();
        assert_approx(from_a1c.eag_mg_dl, 154.2, 0.05);
        assert_approx(from_a1c.eag_mmol_l, 8.558, 0.02);
        assert_approx(from_a1c.hba1c_ifcc_mmol_mol, 53.0, 0.1);
        assert_approx(from_a1c.fructosamine_umol_l, 317.06, 0.1);

        let from_eag = from_average_glucose_mg_dl(154.2).unwrap();
        assert_approx(from_eag.hba1c_ngsp_percent, 7.0, 0.01);

        let from_fructo = from_fructosamine_umol_l(300.0).unwrap();
        assert_approx(from_fructo.hba1c_ngsp_percent, 6.71, 0.01);
        assert_approx(from_fructo.eag_mg_dl, 145.88, 0.05);
    }

    #[test]
    fn test_ldl_tg_dependent_and_tg_independent_formulas() {
        let norm = evaluate_ldl_panel(200.0, 50.0, Some(150.0)).unwrap();
        assert_approx(norm.non_hdl_mg_dl, 150.0, 1e-6);
        assert_approx(norm.ldl_friedewald_mg_dl.unwrap(), 120.0, 1e-6);
        assert_approx(norm.ldl_sampson_nih_2020_mg_dl.unwrap(), 123.40, 0.1);
        assert_approx(norm.ldl_de_cordova_tg_independent_mg_dl, 112.74, 0.05);

        let high_tg = evaluate_ldl_panel(200.0, 50.0, Some(450.0)).unwrap();
        assert!(high_tg.ldl_friedewald_mg_dl.is_none());
        assert!(high_tg.ldl_sampson_nih_2020_mg_dl.is_some());
        assert_approx(high_tg.ldl_de_cordova_tg_independent_mg_dl, 112.74, 0.05);

        let no_tg = evaluate_ldl_panel(220.0, 50.0, None).unwrap();
        assert!(no_tg.ldl_friedewald_mg_dl.is_none());
        assert!(no_tg.ldl_sampson_nih_2020_mg_dl.is_none());
        assert_approx(no_tg.primary_recommended_ldl_mg_dl, 0.7516 * 170.0, 0.01);
    }
}
