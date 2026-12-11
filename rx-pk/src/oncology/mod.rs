//! # Oncology & Cytotoxic Chemotherapy Module (`oncology`)
//!
//! โมดูลคำนวณขนาดยาเคมีบำบัด, ตรวจสอบความปลอดภัยก่อนบริหารยา (Pre-Chemo Safety Gates),
//! ติดตามขนาดยาสะสมตลอดชีวิต (Cumulative Lifetime Dose) และแนวทางจัดการพิษ/การรั่วซึม (v0.4.0):
//!
//! 1. **Core Chemotherapy Engine (`core`):**
//!    - **Pre-Chemo Hematologic Safety Gate:** คำนวณ ANC (Absolute Neutrophil Count),
//!      จัดระดับ CTCAE Neutropenia Grade 1–4 และคัดกรองเกณฑ์ ANC / Platelets ก่อนเริ่มรอบยา
//!    - **BSA-Based Dosing Engine (ASCO Guidelines):** คำนวณขนาดยาตาม BSA (ไม่ตัดเพดานในคนไข้อ้วนตาม ASCO),
//!      รองรับ Dose Reduction Step (`-20%`, `-25%`, `-50%`), Hard Dose Cap (เช่น Vincristine <= 2 mg)
//!      และ Dose Banding / Practical Rounding พร้อมตรวจสอบกรอบความคลาดเคลื่อน `±5%`
//!    - **Cumulative Lifetime Dose Tracker:** สะสมขนาดยา **Anthracyclines** (แปลงเป็น Doxorubicin-Equivalent
//!      เพื่อคุมเพดาน Cardiotoxicity `450–550 mg/m²` หรือ `400 mg/m²` หากเคยฉายแสงทรวงอก)
//!      และ **Bleomycin** (คุมเพดาน Pulmonary Toxicity `400 units`)
//!    - **Mesna Uroprotection Calculator:** คำนวณขนาดยา Mesna ป้องกัน Hemorrhagic Cystitis
//!      ครบทั้ง 3 โปรโตคอล (IV Bolus `0, 4, 8 ชม.`, IV + Oral และ Continuous IV Infusion)
//! 2. **Supportive Care & Safety Lookup (`supportive`):**
//!    - ตารางประเมินความเสี่ยง **Extravasation** (DNA-binding / Non-DNA-binding Vesicant, Irritant, Non-vesicant),
//!      ชนิดการประคบ (**Cold vs Warm Compress**) และยาแก้พิษเฉพาะทาง (**Dexrazoxane**, **Hyaluronidase**, **Sodium Thiosulfate**)
//!    - ตารางระดับความเสี่ยงคลื่นไส้อาเจียน (**HEC / MEC / LEC / Minimal**) พร้อมคำแนะนำยาต้านอาเจียนมาตรฐาน

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING, SHARED ENUMS & VALIDATION
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบความปลอดภัยและเงื่อนไขการเตรียมยาเคมีบำบัด
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum OncologyError {
    /// ค่าตัวเลขต้องมากกว่า 0 และเป็นจำนวนจริง
    NonPositiveValue { field: &'static str, value: f64 },
    /// ค่าอยู่นอกช่วงที่เป็นไปได้ทางคลินิก (เช่น เปอร์เซ็นต์เกิน 100%)
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    /// สารน้ำไม่เข้ากันกับตัวยาเคมีบำบัด (เช่น Oxaliplatin ใน NSS หรือ Cisplatin ใน D5W)
    IncompatibleDiluent {
        drug_name: &'static str,
        reason: &'static str,
    },
    /// ห้ามใช้ยาตามสภาวะการทำงานของอวัยวะ (เช่น Bilirubin > ULN ใน Docetaxel หรือ CrCl < 30 ใน Capecitabine)
    ContraindicatedByOrganFunction {
        drug_name: &'static str,
        reason: &'static str,
    },
    /// ความเข้มข้นหลังผสมอยู่นอกช่วงคงตัว/เสี่ยงตกตะกอน (เช่น Etoposide > 0.4 mg/mL, Docetaxel > 0.74 mg/mL)
    ConcentrationOutOfRange {
        drug_name: &'static str,
        actual_mg_per_ml: f64,
        min_mg_per_ml: f64,
        max_mg_per_ml: f64,
    },
    /// ละเมิดกฎความปลอดภัยร้ายแรง (เช่น เตรียม Vincristine ใส่ Syringe, หยด Gemcitabine > 60 นาที)
    SafetyViolation {
        drug_name: &'static str,
        reason: &'static str,
    },
}

impl fmt::Display for OncologyError {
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
            Self::IncompatibleDiluent { drug_name, reason } => {
                write!(f, "สารน้ำไม่เข้ากันกับ {drug_name}: {reason}")
            }
            Self::ContraindicatedByOrganFunction { drug_name, reason } => {
                write!(f, "ห้ามใช้ {drug_name} ตามค่าอวัยวะ: {reason}")
            }
            Self::ConcentrationOutOfRange {
                drug_name,
                actual_mg_per_ml,
                min_mg_per_ml,
                max_mg_per_ml,
            } => {
                write!(
                    f,
                    "ความเข้มข้นของ {drug_name} ({actual_mg_per_ml:.3} mg/mL) อยู่นอกช่วงคงตัว [{min_mg_per_ml}..={max_mg_per_ml} mg/mL]"
                )
            }
            Self::SafetyViolation { drug_name, reason } => {
                write!(f, "ละเมิดกฎความปลอดภัยของ {drug_name}: {reason}")
            }
        }
    }
}

impl std::error::Error for OncologyError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, OncologyError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(OncologyError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, OncologyError> {
    if !value.is_finite() || value < 0.0 {
        return Err(OncologyError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

/// ชนิดสารน้ำสำหรับเจือจางยาเคมีบำบัด
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChemoDiluent {
    Nss,
    D5W,
    Lrs,
    SterileWater,
}

/// รายการยาเคมีบำบัดตัวหลักที่รองรับในโมดูล `oncology`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChemoAgent {
    Cisplatin,
    Carboplatin,
    Oxaliplatin,
    Doxorubicin,
    Epirubicin,
    Daunorubicin,
    Idarubicin,
    Paclitaxel,
    Docetaxel,
    Fluorouracil,
    Capecitabine,
    Gemcitabine,
    Methotrexate,
    Cyclophosphamide,
    Ifosfamide,
    Vincristine,
    Vinblastine,
    Vinorelbine,
    Irinotecan,
    Etoposide,
    Bleomycin,
}

// ============================================================================
// 2. SUBMODULE: CORE CHEMOTHERAPY ENGINE (ANC, BSA, CUMULATIVE, MESNA)
// ============================================================================
pub mod core;

// ============================================================================
// 3. SUBMODULE: SUPPORTIVE CARE (EXTRAVASATION & EMETOGENIC RISK)
// ============================================================================
pub mod supportive;

// ============================================================================
// 4. SUBMODULE: CHEMOTHERAPY AGENTS (14 CORE CYTOTOXIC AGENTS)
// ============================================================================
pub mod agents;

// ============================================================================
// 5. RE-EXPORTS & UNIT TESTS (COMPLETE v0.4.0)
// ============================================================================
pub use agents::{
    plan_capecitabine_oral, plan_carboplatin, plan_cisplatin, plan_cyclophosphamide,
    plan_docetaxel, plan_doxorubicin, plan_epirubicin, plan_etoposide, plan_fluorouracil_iv,
    plan_gemcitabine, plan_ifosfamide, plan_irinotecan, plan_methotrexate_iv, plan_oxaliplatin,
    plan_paclitaxel, plan_vincristine, AlkylatorPrepPlan, AnthracyclinePrepPlan,
    CapecitabineOralPlan, ChemoAgentPrepPlan, FluorouracilMode, MethotrexatePrepPlan,
};
pub use core::{
    calculate_anc, calculate_bsa_chemo_dose, calculate_mesna_uroprotection,
    evaluate_anthracycline_cumulative, evaluate_bleomycin_cumulative, evaluate_pre_chemo_gate,
    AncResult, AnthracyclineAgent, AnthracyclineCumulativeResult, BleomycinCumulativeResult,
    BsaChemoDoseResult, CardiotoxicityRiskLevel, MesnaPlan, MesnaProtocol, NeutropeniaGrade,
    PreChemoGateResult,
};
pub use supportive::{
    get_supportive_profile, CompressType, EmetogenicRisk, ExtravasationClass, SupportiveCareProfile,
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
    fn test_anc_and_pre_chemo_safety_gate() {
        let anc_ok = calculate_anc(4_000.0, 40.0, 5.0).unwrap();
        assert_approx(anc_ok.anc_cells_per_ul, 1_800.0, 1e-6);
        assert_eq!(anc_ok.grade, NeutropeniaGrade::Grade1);
        assert!(!anc_ok.is_severe_neutropenia);

        let gate_ok = evaluate_pre_chemo_gate(anc_ok.anc_cells_per_ul, 150_000.0, None, None).unwrap();
        assert!(gate_ok.cleared_for_chemo);

        let anc_bad = calculate_anc(2_000.0, 20.0, 0.0).unwrap();
        assert_approx(anc_bad.anc_cells_per_ul, 400.0, 1e-6);
        assert_eq!(anc_bad.grade, NeutropeniaGrade::Grade4Severe);
        assert!(anc_bad.is_severe_neutropenia);

        let gate_hold =
            evaluate_pre_chemo_gate(anc_bad.anc_cells_per_ul, 120_000.0, None, None).unwrap();
        assert!(!gate_hold.cleared_for_chemo);
        assert!(!gate_hold.anc_passed);
        assert!(gate_hold.platelets_passed);

        assert!(calculate_anc(4_000.0, 80.0, 30.0).is_err());
    }

    #[test]
    fn test_bsa_chemo_dosing_reduction_cap_and_rounding() {
        let pac = calculate_bsa_chemo_dose(1.8, 175.0, 20.0, None, Some(10.0)).unwrap();
        assert_approx(pac.full_raw_dose_mg, 315.0, 1e-6);
        assert_approx(pac.reduced_dose_mg, 252.0, 1e-6);
        assert_approx(pac.practical_rounded_mg, 250.0, 1e-6);
        assert!(!pac.was_capped);
        assert!(pac.within_5_percent_band);

        let vcr = calculate_bsa_chemo_dose(1.8, 1.4, 0.0, Some(2.0), Some(0.1)).unwrap();
        assert_approx(vcr.full_raw_dose_mg, 2.52, 1e-6);
        assert_approx(vcr.capped_dose_mg, 2.0, 1e-6);
        assert_approx(vcr.practical_rounded_mg, 2.0, 1e-6);
        assert!(vcr.was_capped);
    }

    #[test]
    fn test_anthracycline_and_bleomycin_cumulative_trackers() {
        let no_rad = evaluate_anthracycline_cumulative(
            &[(AnthracyclineAgent::Doxorubicin, 360.0)],
            AnthracyclineAgent::Doxorubicin,
            60.0,
            false,
        )
        .unwrap();
        assert_approx(no_rad.total_dox_equiv_mg_m2, 420.0, 1e-6);
        assert_eq!(no_rad.risk_level, CardiotoxicityRiskLevel::ApproachingLimit);

        let with_rad = evaluate_anthracycline_cumulative(
            &[(AnthracyclineAgent::Doxorubicin, 360.0)],
            AnthracyclineAgent::Doxorubicin,
            60.0,
            true,
        )
        .unwrap();
        assert_eq!(
            with_rad.risk_level,
            CardiotoxicityRiskLevel::ExceedsLifetimeLimit
        );

        let cross = evaluate_anthracycline_cumulative(
            &[(AnthracyclineAgent::Epirubicin, 600.0)],
            AnthracyclineAgent::Doxorubicin,
            60.0,
            false,
        )
        .unwrap();
        assert_approx(cross.total_dox_equiv_mg_m2, 462.0, 1e-6);
        assert_eq!(
            cross.risk_level,
            CardiotoxicityRiskLevel::ExceedsLifetimeLimit
        );

        let bleo = evaluate_bleomycin_cumulative(390.0, 30.0).unwrap();
        assert!(bleo.exceeds_pulmonary_cap);
        assert_approx(bleo.remaining_units, 0.0, 1e-6);
    }

    #[test]
    fn test_mesna_uroprotection_protocols() {
        let bolus =
            calculate_mesna_uroprotection(2_000.0, MesnaProtocol::StandardIvBolus0_4_8Hr).unwrap();
        assert_approx(bolus.initial_iv_dose_mg, 400.0, 1e-6);
        assert_approx(bolus.followup_dose_mg.unwrap(), 400.0, 1e-6);
        assert_approx(bolus.total_daily_mesna_mg, 1_200.0, 1e-6);

        let hybrid =
            calculate_mesna_uroprotection(2_000.0, MesnaProtocol::IvPlusOral0_2_6Hr).unwrap();
        assert_approx(hybrid.initial_iv_dose_mg, 400.0, 1e-6);
        assert_approx(hybrid.followup_dose_mg.unwrap(), 800.0, 1e-6);
        assert_approx(hybrid.total_daily_mesna_mg, 2_000.0, 1e-6);
    }

    #[test]
    fn test_supportive_extravasation_and_emetogenic_profiles() {
        let dox = get_supportive_profile(ChemoAgent::Doxorubicin);
        assert_eq!(dox.extravasation_class, ExtravasationClass::VesicantDnaBinding);
        assert_eq!(dox.compress, CompressType::ColdCompress);
        assert!(dox.extravasation_antidote.is_some());
        assert_eq!(dox.emetogenic_risk, EmetogenicRisk::High);

        let vcr = get_supportive_profile(ChemoAgent::Vincristine);
        assert_eq!(
            vcr.extravasation_class,
            ExtravasationClass::VesicantNonDnaBinding
        );
        assert_eq!(vcr.compress, CompressType::WarmCompress);

        let oxali = get_supportive_profile(ChemoAgent::Oxaliplatin);
        assert_eq!(oxali.compress, CompressType::WarmCompress);
    }

    #[test]
    fn test_platinum_agents_guardrails() {
        assert!(plan_cisplatin(1.8, 75.0, 80.0, ChemoDiluent::D5W, 500.0, 120.0).is_err());
        assert!(plan_cisplatin(1.8, 75.0, 40.0, ChemoDiluent::Nss, 500.0, 120.0).is_err());

        let cis_75 = plan_cisplatin(1.8, 100.0, 50.0, ChemoDiluent::Nss, 500.0, 120.0).unwrap();
        assert_approx(cis_75.organ_adjusted_percent, 75.0, 1e-6);
        assert_approx(cis_75.final_dose_mg, 135.0, 1e-6);
        assert_approx(cis_75.pump_rate_ml_per_hr, 250.0, 1e-6);

        let carbo =
            plan_carboplatin(6.0, 140.0, true, ChemoDiluent::D5W, 250.0, 60.0).unwrap();
        assert_approx(carbo.final_dose_mg, 900.0, 1e-6);
        assert_approx(carbo.concentration_mg_per_ml, 3.6, 1e-6);

        assert!(plan_oxaliplatin(1.8, 85.0, 80.0, ChemoDiluent::Nss, 250.0, 120.0).is_err());
        let oxali =
            plan_oxaliplatin(1.8, 85.0, 80.0, ChemoDiluent::D5W, 250.0, 120.0).unwrap();
        assert_approx(oxali.final_dose_mg, 153.0, 1e-6);
        assert_approx(oxali.pump_rate_ml_per_hr, 125.0, 1e-6);
    }

    #[test]
    fn test_anthracycline_hepatic_adjustments_and_cardiotoxicity() {
        let dox_50 =
            plan_doxorubicin(1.8, 60.0, 2.0, 300.0, false, ChemoDiluent::Nss, 50.0, 15.0).unwrap();
        assert_approx(dox_50.prep.organ_adjusted_percent, 50.0, 1e-6);
        assert_approx(dox_50.prep.final_dose_mg, 54.0, 1e-6);
        assert_approx(
            dox_50.cumulative_cardiotoxicity.total_dox_equiv_mg_m2,
            330.0,
            1e-6,
        );

        let dox_25 =
            plan_doxorubicin(1.8, 60.0, 4.0, 0.0, false, ChemoDiluent::Nss, 50.0, 15.0).unwrap();
        assert_approx(dox_25.prep.organ_adjusted_percent, 25.0, 1e-6);
        assert_approx(dox_25.prep.final_dose_mg, 27.0, 1e-6);

        assert!(
            plan_doxorubicin(1.8, 60.0, 5.5, 0.0, false, ChemoDiluent::Nss, 50.0, 15.0).is_err()
        );

        let epi =
            plan_epirubicin(1.6, 90.0, 1.0, 3.0, 100.0, false, ChemoDiluent::Nss, 50.0, 15.0)
                .unwrap();
        assert_approx(epi.prep.organ_adjusted_percent, 50.0, 1e-6);
        assert_approx(epi.prep.final_dose_mg, 72.0, 1e-6);
        assert_approx(
            epi.cumulative_cardiotoxicity.planned_dox_equiv_mg_m2,
            30.15,
            0.05,
        );
    }

    #[test]
    fn test_taxanes_concentration_non_pvc_and_hepatic_guardrails() {
        let pac = plan_paclitaxel(1.8, 175.0, 0.8, 1.0, ChemoDiluent::Nss, 500.0, 180.0).unwrap();
        assert_approx(pac.final_dose_mg, 315.0, 1e-6);
        assert!(pac.requires_non_pvc);
        assert!(pac.requires_inline_filter_022um);

        assert!(plan_paclitaxel(1.8, 175.0, 0.8, 1.0, ChemoDiluent::Nss, 250.0, 180.0).is_err());

        let doc = plan_docetaxel(1.8, 75.0, 0.9, 1.0, 1.0, ChemoDiluent::Nss, 250.0, 60.0).unwrap();
        assert_approx(doc.final_dose_mg, 135.0, 1e-6);
        assert_approx(doc.concentration_mg_per_ml, 0.54, 1e-6);
        assert!(doc.requires_non_pvc);

        assert!(plan_docetaxel(2.0, 100.0, 0.8, 1.0, 1.0, ChemoDiluent::Nss, 250.0, 60.0).is_err());
        assert!(plan_docetaxel(1.8, 75.0, 1.2, 1.0, 1.0, ChemoDiluent::Nss, 250.0, 60.0).is_err());
        assert!(plan_docetaxel(1.8, 75.0, 0.8, 2.0, 3.0, ChemoDiluent::Nss, 250.0, 60.0).is_err());
    }

    #[test]
    fn test_antimetabolites_5fu_capecitabine_gemcitabine_and_mtx() {
        let fu = plan_fluorouracil_iv(
            1.8,
            2_400.0,
            FluorouracilMode::ContinuousInfusion,
            1.0,
            ChemoDiluent::Nss,
            230.0,
            46.0,
        )
        .unwrap();
        assert_approx(fu.final_dose_mg, 4_300.0, 1e-6);
        assert_approx(fu.pump_rate_ml_per_hr, 5.0, 1e-6);

        let cap_ok = plan_capecitabine_oral(1.8, 1_250.0, 80.0).unwrap();
        assert_eq!(cap_ok.tablets_500mg_per_dose, 4);
        assert_eq!(cap_ok.tablets_150mg_per_dose, 2);
        assert_approx(cap_ok.actual_dose_per_administration_mg, 2_300.0, 1e-6);

        let cap_75 = plan_capecitabine_oral(1.8, 1_250.0, 40.0).unwrap();
        assert_approx(cap_75.renal_adjusted_percent, 75.0, 1e-6);
        assert_eq!(cap_75.tablets_500mg_per_dose, 3);
        assert_eq!(cap_75.tablets_150mg_per_dose, 1);
        assert_approx(cap_75.actual_dose_per_administration_mg, 1_650.0, 1e-6);

        assert!(plan_capecitabine_oral(1.8, 1_250.0, 25.0).is_err());

        let gem = plan_gemcitabine(1.8, 1_000.0, ChemoDiluent::Nss, 250.0, 30.0).unwrap();
        assert_approx(gem.final_dose_mg, 1_800.0, 1e-6);
        assert_approx(gem.pump_rate_ml_per_hr, 500.0, 1e-6);
        assert!(plan_gemcitabine(1.8, 1_000.0, ChemoDiluent::Nss, 250.0, 90.0).is_err());

        let hdmtx =
            plan_methotrexate_iv(1.8, 3_000.0, 80.0, false, ChemoDiluent::D5W, 1_000.0, 4.0)
                .unwrap();
        assert!(hdmtx.is_high_dose_mtx);
        assert_eq!(hdmtx.leucovorin_rescue_start_hours, Some(24));
        assert!(hdmtx.requires_urine_alkalinization);

        assert!(
            plan_methotrexate_iv(1.8, 3_000.0, 80.0, true, ChemoDiluent::D5W, 1_000.0, 4.0)
                .is_err()
        );
        assert!(
            plan_methotrexate_iv(1.8, 3_000.0, 40.0, false, ChemoDiluent::D5W, 1_000.0, 4.0)
                .is_err()
        );
    }

    #[test]
    fn test_alkylating_cyclophosphamide_and_ifosfamide_with_mesna() {
        let cy_std = plan_cyclophosphamide(
            1.8,
            600.0,
            80.0,
            MesnaProtocol::StandardIvBolus0_4_8Hr,
            ChemoDiluent::Nss,
            250.0,
            60.0,
        )
        .unwrap();
        assert_approx(cy_std.prep.final_dose_mg, 1_080.0, 1e-6);
        assert!(cy_std.mesna_plan.is_none());

        let cy_hi = plan_cyclophosphamide(
            1.8,
            1_500.0,
            80.0,
            MesnaProtocol::StandardIvBolus0_4_8Hr,
            ChemoDiluent::Nss,
            500.0,
            60.0,
        )
        .unwrap();
        assert!(cy_hi.mesna_plan.is_some());

        let ifos = plan_ifosfamide(
            1.8,
            1_800.0,
            80.0,
            MesnaProtocol::ContinuousIv100Percent,
            ChemoDiluent::Nss,
            500.0,
            120.0,
        )
        .unwrap();
        assert_approx(ifos.prep.final_dose_mg, 3_250.0, 1e-6);
        assert_approx(
            ifos.mesna_plan.unwrap().total_daily_mesna_mg,
            3_250.0,
            1e-6,
        );
    }

    #[test]
    fn test_vincristine_irinotecan_and_etoposide_safety_guardrails() {
        assert!(plan_vincristine(1.8, 1.4, 0.8, ChemoDiluent::Nss, 10.0, false).is_err());
        assert!(plan_vincristine(1.8, 1.4, 0.8, ChemoDiluent::Nss, 10.0, true).is_err());

        let vcr = plan_vincristine(1.8, 1.4, 0.8, ChemoDiluent::Nss, 50.0, true).unwrap();
        assert_approx(vcr.final_dose_mg, 2.0, 1e-6);

        let vcr_50 = plan_vincristine(1.8, 1.4, 2.0, ChemoDiluent::Nss, 50.0, true).unwrap();
        assert_approx(vcr_50.final_dose_mg, 1.0, 1e-6);
        assert!(plan_vincristine(1.8, 1.4, 3.5, ChemoDiluent::Nss, 50.0, true).is_err());

        let iri_pm =
            plan_irinotecan(1.8, 180.0, 1.0, true, ChemoDiluent::D5W, 500.0, 90.0).unwrap();
        assert_approx(iri_pm.organ_adjusted_percent, 70.0, 1e-6);
        assert_approx(iri_pm.final_dose_mg, 227.0, 1e-6);
        assert!(plan_irinotecan(1.8, 180.0, 2.5, false, ChemoDiluent::D5W, 500.0, 90.0).is_err());

        let etop_ok = plan_etoposide(1.8, 100.0, 80.0, ChemoDiluent::Nss, 500.0, 60.0).unwrap();
        assert_approx(etop_ok.final_dose_mg, 180.0, 1e-6);
        assert_approx(etop_ok.concentration_mg_per_ml, 0.36, 1e-6);

        assert!(plan_etoposide(1.8, 100.0, 80.0, ChemoDiluent::Nss, 250.0, 60.0).is_err());
        assert!(plan_etoposide(1.8, 100.0, 80.0, ChemoDiluent::Nss, 500.0, 15.0).is_err());
        let etop_75 = plan_etoposide(1.8, 100.0, 30.0, ChemoDiluent::Nss, 500.0, 60.0).unwrap();
        assert_approx(etop_75.final_dose_mg, 135.0, 1e-6);
    }
}
