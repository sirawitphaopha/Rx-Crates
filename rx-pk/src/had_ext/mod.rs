//! # High-Alert Drugs (HAD) Extension Module (`had_ext` — `v0.4.3`)
//!
//! โมดูลปิดช่องว่างยาความเสี่ยงสูง (ISMP / สรพ. ประเทศไทย) ครบทั้ง 5 หมวดหลัก:
//! 1. **Anticoagulants (`anticoagulants`):**
//!    - **Enoxaparin (LMWH):** VTE Treatment, ACS, Prophylaxis พร้อมปรับเป็น `1 mg/kg q24h` เมื่อ `CrCl < 30`
//!    - **Fondaparinux:** Weight-banded VTE Treatment / Prophylaxis และ **บล็อกทันทีเมื่อ `CrCl < 30 mL/min`**
//!    - **DOACs (NVAF):** Apixaban (2-of-3 criteria), Rivaroxaban, Dabigatran และ Edoxaban (บล็อกเมื่อ `CrCl > 95`)
//! 2. **Concentrated Electrolytes (`electrolytes`):**
//!    - **10% $\text{CaCl}_2$ vs 10% Calcium Gluconate:** เทียบ Elemental Calcium (ต่างกัน ~3 เท่า) + บังคับ Central Line สำหรับ $\text{CaCl}_2$
//!    - **$\text{NaHCO}_3$ Deficit:** คำนวณปริมาณ Bicarbonate ที่ขาด (`0.5 × kg × ΔHCO₃`) พร้อมปริมาตร `7.5%` และ `8.4% NaHCO₃`
//!    - **IV Phosphate Replacement:** เลือกเกลืออัตโนมัติ (KPhos เมื่อ `K⁺ < 4.0`, NaPhos เมื่อ `K⁺ >= 4.0`) + เพดาน `<= 7.5 mmol/hr`
//! 3. **ICU Infusions & NMBAs (`icu_had`):**
//!    - **Vasopressin** (`0.01–0.04 units/min`), **Dexmedetomidine** (`4 mcg/mL`), **Lidocaine IV** (ลด 50% ใน CHF/Cirrhosis),
//!      **Sodium Nitroprusside** (เตือน Cyanide Toxicity) และ **NMBAs** (Succinylcholine, Rocuronium, Cisatracurium)
//! 4. **Obstetrics & Status Epilepticus (`ob_neuro_had`):**
//!    - **Oxytocin (Syntocinon):** Induction (`mU/min → mL/hr`) และ Postpartum Hemorrhage (PPH)
//!    - **Status Epilepticus 2nd-Line Loading:** Sodium Valproate (`40 mg/kg` max `3,000 mg`) และ Levetiracetam (`60 mg/kg` max `4,500 mg`)
//! 5. **Basal-Bolus Insulin Therapy (`basal_bolus_insulin`):**
//!    - คำนวณ TDD เริ่มต้น, สัดส่วน Basal:Bolus, แปลง IV Insulin Drip สู่ Basal-Bolus SC และ Correction Dose (ISF 1800 Rule)

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum HadExtError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    ContraindicatedByOrganFunction {
        drug_name: &'static str,
        reason: &'static str,
    },
    SafetyViolation {
        drug_name: &'static str,
        reason: &'static str,
    },
}

impl fmt::Display for HadExtError {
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
            Self::ContraindicatedByOrganFunction { drug_name, reason } => {
                write!(f, "ห้ามใช้ {drug_name} ตามสภาวะอวัยวะ: {reason}")
            }
            Self::SafetyViolation { drug_name, reason } => {
                write!(f, "ละเมิดกฎความปลอดภัยของ {drug_name}: {reason}")
            }
        }
    }
}

impl std::error::Error for HadExtError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, HadExtError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(HadExtError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, HadExtError> {
    if !value.is_finite() || value < 0.0 {
        return Err(HadExtError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

// ============================================================================
// 2. ANTICOAGULANTS (ENOXAPARIN, FONDAPARINUX & DOACs FOR NVAF)
// ============================================================================
pub mod anticoagulants;

// ============================================================================
// 3. CONCENTRATED ELECTROLYTES (CaCl2 vs Ca-GLUCONATE, NaHCO3, PHOSPHATE)
// ============================================================================
pub mod electrolytes;

// ============================================================================
// 4. ICU HIGH-ALERT INFUSIONS & NMBAs
// ============================================================================
pub mod icu_had;

// ============================================================================
// 5. OBSTETRICS (OXYTOCIN) & STATUS EPILEPTICUS (VALPROATE / LEVETIRACETAM)
// ============================================================================
pub mod ob_neuro_had;

// ============================================================================
// 6. BASAL-BOLUS INSULIN THERAPY & IV-TO-SC CONVERSION
// ============================================================================
pub mod basal_bolus_insulin;

// ============================================================================
// 7. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use anticoagulants::{
    plan_doac_nvaf, plan_enoxaparin, plan_fondaparinux, DoacAgent, DoacNvafInput, DoacNvafPlan,
    EnoxaparinIndication, EnoxaparinPlan, FondaparinuxIndication, FondaparinuxPlan,
};
pub use basal_bolus_insulin::{
    calculate_correction_dose, convert_iv_drip_to_basal_bolus, plan_initial_basal_bolus,
    BasalBolusPlan, BasalBolusSplitRatio, BasalInsulinType, CorrectionDoseResult,
    InsulinPatientRiskProfile,
};
pub use electrolytes::{
    calculate_bicarbonate_deficit, convert_iv_calcium_salt, plan_iv_phosphate_replacement,
    BicarbonateDeficitResult, CalciumSaltEquivalence, IvCalciumSalt, IvPhosphatePlan,
    IvPhosphateSalt,
};
pub use icu_had::{
    plan_dexmedetomidine_iv, plan_lidocaine_iv, plan_nitroprusside_iv, plan_nmba_dosing,
    plan_vasopressin_iv, DexmedetomidinePlan, LidocaineIvPlan, NitroprussidePlan, NmbaAgent,
    NmbaPlan, VasopressinPlan,
};
pub use ob_neuro_had::{
    plan_oxytocin_induction, plan_status_epilepticus_loading, OxytocinInductionPlan,
    StatusEpilepticusLoadPlan, StatusEpilepticusSecondLine,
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
    fn test_enoxaparin_fondaparinux_and_doacs() {
        let enox_ok =
            plan_enoxaparin(EnoxaparinIndication::VteTreatment, 70.0, 80.0, None).unwrap();
        assert_approx(enox_ok.practical_dose_mg, 70.0, 1e-6);
        assert_eq!(enox_ok.interval_hours, 12);
        assert!(!enox_ok.renal_adjusted);

        let enox_ckd =
            plan_enoxaparin(EnoxaparinIndication::VteTreatment, 70.0, 25.0, None).unwrap();
        assert_eq!(enox_ckd.interval_hours, 24);
        assert!(enox_ckd.renal_adjusted);
        assert!(enox_ckd.anti_xa_monitoring_recommended);

        let fonda =
            plan_fondaparinux(FondaparinuxIndication::VteTreatment, 65.0, 60.0).unwrap();
        assert_approx(fonda.dose_mg_once_daily, 7.5, 1e-6);
        assert!(
            plan_fondaparinux(FondaparinuxIndication::VteTreatment, 65.0, 25.0).is_err()
        );

        let apix = plan_doac_nvaf(&DoacNvafInput {
            agent: DoacAgent::Apixaban,
            age_years: 82.0,
            weight_kg: 55.0,
            scr_mg_dl: 1.1,
            crcl_ml_min: 48.0,
            concomitant_strong_pgp_inhibitor: false,
        })
        .unwrap();
        assert_approx(apix.dose_mg_per_administration, 2.5, 1e-6);
        assert!(apix.is_reduced_dose);

        assert!(plan_doac_nvaf(&DoacNvafInput {
            agent: DoacAgent::Edoxaban,
            age_years: 55.0,
            weight_kg: 75.0,
            scr_mg_dl: 0.7,
            crcl_ml_min: 105.0,
            concomitant_strong_pgp_inhibitor: false,
        })
        .is_err());
    }

    #[test]
    fn test_concentrated_electrolytes_ca_bicarb_phosphate() {
        assert!(convert_iv_calcium_salt(IvCalciumSalt::CalciumChloride10Pct, 10.0, false).is_err());

        let ca = convert_iv_calcium_salt(IvCalciumSalt::CalciumChloride10Pct, 10.0, true).unwrap();
        assert_approx(ca.elemental_calcium_mg, 272.0, 1e-6);
        assert_approx(ca.cagluconate_10pct_ml, 29.247, 0.05);

        let bicarb = calculate_bicarbonate_deficit(70.0, 10.0, 20.0).unwrap();
        assert_approx(bicarb.total_deficit_meq, 350.0, 1e-6);
        assert_approx(bicarb.initial_half_dose_meq, 175.0, 1e-6);
        assert_approx(bicarb.initial_half_volume_8_4pct_ml, 175.0, 1e-6);

        let phos_k = plan_iv_phosphate_replacement(70.0, 1.4, 3.5, 80.0).unwrap();
        assert_eq!(phos_k.recommended_salt, IvPhosphateSalt::PotassiumPhosphate);
        assert_approx(phos_k.recommended_dose_mmol, 21.0, 1e-6);
        assert!(phos_k.infusion_rate_mmol_per_hr <= 7.5 + 1e-6);

        let phos_na = plan_iv_phosphate_replacement(70.0, 1.4, 4.5, 80.0).unwrap();
        assert_eq!(phos_na.recommended_salt, IvPhosphateSalt::SodiumPhosphate);
    }

    #[test]
    fn test_icu_had_infusions_and_nmbas() {
        let vaso = plan_vasopressin_iv(0.03, 0.2).unwrap();
        assert_approx(vaso.pump_rate_ml_per_hr, 9.0, 1e-6);
        assert!(!vaso.exceeds_standard_ceiling);

        let dex = plan_dexmedetomidine_iv(70.0, 0.5).unwrap();
        assert_approx(dex.maintenance_pump_rate_ml_per_hr, 8.75, 1e-6);

        let lido = plan_lidocaine_iv(70.0, 2.0, 8.0, true).unwrap();
        assert_approx(lido.recommended_rate_mg_per_min, 1.0, 1e-6);
        assert_approx(lido.pump_rate_ml_per_hr, 7.5, 1e-6);
        assert!(lido.reduced_50pct_for_chf_or_liver);

        let ntp = plan_nitroprusside_iv(70.0, 3.0, 200.0, 12.0).unwrap();
        assert!(ntp.cyanide_toxicity_warning);
        assert!(plan_nitroprusside_iv(70.0, 12.0, 200.0, 1.0).is_err());

        let roc = plan_nmba_dosing(NmbaAgent::Rocuronium, 100.0, 70.0, true).unwrap();
        assert_approx(roc.intubation_bolus_mg, 84.0, 1e-6);
        let succ = plan_nmba_dosing(NmbaAgent::Succinylcholine, 100.0, 70.0, true).unwrap();
        assert_approx(succ.intubation_bolus_mg, 150.0, 1e-6);
    }

    #[test]
    fn test_oxytocin_and_status_epilepticus_loading() {
        let oxy = plan_oxytocin_induction(4.0, 10.0, 1_000.0).unwrap();
        assert_approx(oxy.pump_rate_ml_per_hr, 24.0, 1e-6);
        assert!(!oxy.high_dose_tachysystole_warning);
        assert!(plan_oxytocin_induction(50.0, 10.0, 1_000.0).is_err());

        let vpa =
            plan_status_epilepticus_loading(StatusEpilepticusSecondLine::SodiumValproate, 80.0)
                .unwrap();
        assert_approx(vpa.final_capped_dose_mg, 3_000.0, 1e-6);
        assert!(vpa.was_capped);

        let lev =
            plan_status_epilepticus_loading(StatusEpilepticusSecondLine::Levetiracetam, 80.0)
                .unwrap();
        assert_approx(lev.final_capped_dose_mg, 4_500.0, 1e-6);
        assert!(lev.was_capped);
    }

    #[test]
    fn test_basal_bolus_insulin_iv_transition_and_correction() {
        let bb = plan_initial_basal_bolus(
            70.0,
            InsulinPatientRiskProfile::Standard0_5UnitsKg,
            BasalBolusSplitRatio::FiftyFifty,
            BasalInsulinType::OnceDailyLongActing,
            3,
        )
        .unwrap();
        assert_approx(bb.total_daily_dose_units, 35.0, 1e-6);
        assert_approx(bb.basal_daily_units, 17.5, 1e-6);
        assert_approx(bb.basal_per_injection_units, 17.5, 1e-6);
        assert_approx(bb.bolus_per_meal_units, 6.0, 1e-6);
        assert_approx(bb.isf_mg_dl_per_unit, 1800.0 / 35.0, 0.01);

        let trans = convert_iv_drip_to_basal_bolus(
            50.0,
            0.80,
            BasalBolusSplitRatio::FiftyFifty,
            BasalInsulinType::OnceDailyLongActing,
            3,
        )
        .unwrap();
        assert_approx(trans.total_daily_dose_units, 40.0, 1e-6);
        assert_approx(trans.basal_daily_units, 20.0, 1e-6);
        assert_approx(trans.bolus_daily_units, 20.0, 1e-6);

        let corr = calculate_correction_dose(250.0, 150.0, 50.0).unwrap();
        assert_approx(corr.recommended_correction_units, 2.0, 1e-6);
    }
}
