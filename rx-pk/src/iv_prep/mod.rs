//! # IV Admixture, Dilution, Preparation & Drip Rate Guardrails (`iv_prep`)
//!
//! โมดูลการผสม เตรียมสารน้ำ ความเข้ากันได้ของสารน้ำ (Compatibility) และตรวจสอบอัตราหยดยาสำคัญหน้างาน ICU/ER/Ward:
//! 1. **Generic Admixture & Ratio Calculator (`admixture`):**
//!    - คำนวณการเตรียมยาจากสูตรอัตราส่วนหน้างาน (เช่น `1:5`, `1:1`, `4:250`, `8:250`) และขนาดขวด/แอมป์ตั้งต้น
//!    - บอกชัดเจนว่าต้อง **ดูดยากี่ mL / ใช้กี่แอมป์**, **ดูดสารน้ำออกกี่ mL** (แบบ Withdraw & Replace) หรือ **เติมสารน้ำกี่ mL** (Syringe Pump)
//!    - คำนวณอัตราปั๊ม (`mL/hr`) พร้อมปริมาณยาและจำนวนถุง/กระบอกที่ต้องใช้ในรอบ 8 ชม. / 24 ชม.
//! 2. **Standard Hospital IV Recipes (`recipes`):**
//!    - รวมสูตรผสมมาตรฐานโรงพยาบาลไทย: Norepinephrine (`4:250`, `4:100`, `8:250`, `8:100`, `16:250`),
//!      Morphine (`1:1`, `1:5`, `1:10`), Dopamine (`1:1`, `2:1`, `400:250`), Epinephrine (`4:250`, `1:100`),
//!      Fentanyl (`10 mcg/mL`), Midazolam (`1:1`), Nicardipine (`1:5`, `1:10`), Nitroglycerin (`50:250`, `25:250`),
//!      Amiodarone (`150:100`, `900:500` — **D5W Only!**), Regular Insulin (`1:1`), Octreotide (`8h` / `10h`),
//!      Omeprazole / Pantoprazole (`80:100`), Magnesium Sulfate (`4g:100`, `10g:250`, `20g:500`),
//!      Heparin (`25,000:250`, `25,000:500`) และ Streptokinase (`1.5 MU:100`)
//!    - ระบุสารน้ำที่เข้ากันได้ (Compatible Diluents) และคำเตือนสารน้ำต้องห้าม/สายให้ยา
//! 3. **High-Alert Intermittent & Continuous Drip Guardrails (`guardrails`):**
//!    - **Furosemide IV (เช่น 250 mg drip):** บังคับตรวจสอบเพดาน **`<= 4 mg/min`** ป้องกันพิษต่อหู (Ototoxicity) + แนะนำระยะเวลาหยดขั้นต่ำ
//!    - **Phenytoin IV:** บังคับ **`NSS Only`** (ห้ามผสม D5W) + เพดาน **`<= 50 mg/min`** ผู้ใหญ่ / **`<= 25 mg/min`** ผู้สูงอายุ/โรคหัวใจ
//!    - **Vancomycin IV:** ตรวจความเข้มข้น **`<= 5 mg/mL`** (Peripheral) และอัตราหยด **`<= 10 mg/min`** (ขั้นต่ำ 60 นาที) ป้องกัน Red Man Syndrome
//!    - **Meropenem Extended Infusion (3 hr):** ตรวจความคงตัวใน **`NSS`** (หลีกเลี่ยง D5W ที่ยาสลายเร็ว)
//!    - **Octreotide IV (`8h` / `10h`):** วางแผนผสมและคำนวณอัตราหยดสำหรับ Variceal Bleeding (`25–50 mcg/hr`)
//!    - **PPI UGIB Drip (Omeprazole / Pantoprazole `8 mg/hr`):** ตรวจความคงตัวแยกตามสารน้ำ (Omeprazole ใน D5W คงตัวเพียง 6 ชม. vs NSS 12 ชม.)
//!    - **Magnesium Sulfate IV:** โปรโตคอล Eclampsia/Pre-eclampsia, Torsades de Pointes และ Severe Asthma พร้อมเตือนไตวายและ Antidote
//!    - **Unfractionated Heparin IV:** โปรโตคอล VTE (`80 U/kg` + `18 U/kg/hr`) และ ACS (`60 U/kg` max 4,000 + `12 U/kg/hr` max 1,000)
//!    - **Streptokinase IV:** โปรโตคอล STEMI (`1.5 MU` ใน 60 นาที), PE และ DVT พร้อมคำเตือนห้ามเขย่าขวดและประวัติเคยได้รับยา

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & DILUENT TYPES
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบข้อมูลการผสมและเตรียมยาฉีด
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum IvPrepError {
    /// ค่าตัวเลขต้องมากกว่า 0 และเป็นจำนวนจริง
    NonPositiveValue { field: &'static str, value: f64 },
    /// ปริมาตรยาที่จะเติมมากกว่าหรือเท่ากับปริมาตรถุงเป้าหมาย
    DrugVolumeExceedsContainer {
        drug_volume_ml: f64,
        container_volume_ml: f64,
    },
    /// สารน้ำที่เลือกไม่เข้ากันกับตัวยานี้ (Incompatible Diluent)
    IncompatibleDiluent {
        drug_name: &'static str,
        reason: &'static str,
    },
    /// ขาดข้อมูลน้ำหนักตัวสำหรับอัตราการให้ยาแบบ Weight-based
    MissingWeightForRate,
}

impl fmt::Display for IvPrepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
            Self::DrugVolumeExceedsContainer {
                drug_volume_ml,
                container_volume_ml,
            } => {
                write!(
                    f,
                    "ปริมาตรยาที่ต้องดูด ({drug_volume_ml:.2} mL) มากกว่าปริมาตรถุง/กระบอกเป้าหมาย ({container_volume_ml:.2} mL)"
                )
            }
            Self::IncompatibleDiluent { drug_name, reason } => {
                write!(f, "สารน้ำไม่เข้ากันกับ {drug_name}: {reason}")
            }
            Self::MissingWeightForRate => {
                write!(f, "ต้องระบุน้ำหนักตัวผู้ป่วย (weight_kg) สำหรับอัตราการให้ยาแบบ Weight-based")
            }
        }
    }
}

impl std::error::Error for IvPrepError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, IvPrepError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(IvPrepError::NonPositiveValue { field, value });
    }
    Ok(value)
}

/// ชนิดสารน้ำมาตรฐานในโรงพยาบาล (IV Diluents)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Diluent {
    /// 0.9% Sodium Chloride (Normal Saline Solution: NSS)
    Nss,
    /// 5% Dextrose in Water (D5W)
    D5W,
    /// 5% Dextrose in 0.9% NaCl (D5S)
    D5S,
    /// 5% Dextrose in 0.45% NaCl (D5N/2)
    D5HalfS,
    /// Lactated Ringer's Solution (LRS)
    Lrs,
    /// Sterile Water for Injection (SWI)
    SterileWater,
}

/// วิธีการผสมยาลงในถุงสารน้ำหรือกระบอกฉีดยา (Syringe Pump)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MixingMethod {
    /// **ดูดสารน้ำทิ้งเท่าปริมาตรยาที่เติม (Withdraw & Replace):**
    /// ใช้กับถุงสำเร็จรูป (เช่น D5W 250 mL) เพื่อให้ปริมาตรสุทธิเท่ากับ 250 mL เป๊ะและความเข้มข้นไม่เพี้ยน
    WithdrawAndReplace,
    /// **เติมยาลงถุงโดยตรงไม่ดูดสารน้ำออก (Direct Add):**
    /// ปริมาตรสุทธิจะเพิ่มขึ้นเป็น `bag_volume + drug_volume` (ระบบจะคำนวณความเข้มข้นจริงให้)
    DirectAddToBag,
    /// **เตรียมใน Syringe Pump ให้ได้ปริมาตรรวมเป้าหมาย (QS to Total Volume):**
    /// เช่น Morphine 1:5 (ยา 1 mL + สารน้ำ 49 mL = ปริมาตรรวม 50 mL)
    SyringeQsToTotal,
}

/// ขนาดบรรจุของยาตั้งต้นในคลัง (Stock Vial / Ampoule)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StockPresentation {
    /// ปริมาณตัวยาต่อ 1 แอมป์/ขวด (mg — หรือ Units / IU สำหรับ Insulin, Heparin, Streptokinase)
    pub amount_per_unit: f64,
    /// ปริมาตรสารละลายต่อ 1 แอมป์/ขวด (mL)
    pub volume_per_unit_ml: f64,
}

impl StockPresentation {
    pub fn new(amount_per_unit: f64, volume_per_unit_ml: f64) -> Result<Self, IvPrepError> {
        Ok(Self {
            amount_per_unit: check_positive("amount_per_unit", amount_per_unit)?,
            volume_per_unit_ml: check_positive("volume_per_unit_ml", volume_per_unit_ml)?,
        })
    }

    #[must_use]
    pub fn conc_per_ml(self) -> f64 {
        self.amount_per_unit / self.volume_per_unit_ml
    }
}

// ============================================================================
// 2. GENERIC ADMIXTURE & RATIO PREPARATION CALCULATOR
// ============================================================================
pub mod admixture;

// ============================================================================
// 3. STANDARD HOSPITAL IV RECIPES & COMPATIBILITY PROFILES
// ============================================================================
pub mod recipes;

// ============================================================================
// 4. HIGH-ALERT INTERMITTENT & CONTINUOUS DRIP GUARDRAILS
// ============================================================================
pub mod guardrails;

// ============================================================================
// 5. MODULE: AMOXICILLIN-CLAVULANATE (ORAL TABLETS, LIQUID SUSPENSIONS & IV)
// ============================================================================
pub mod co_amoxiclav;

// ============================================================================
// 6. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use admixture::{
    calculate_admixture, calculate_by_ratio, calculate_rate_and_supply, AdmixtureCalculation,
    InfusionSupplyPlan, TargetInfusionOrder,
};
pub use co_amoxiclav::{
    evaluate_co_amoxiclav_suspension_volume, evaluate_co_amoxiclav_tablet, plan_co_amoxiclav_iv,
    plan_co_amoxiclav_suspension, CoAmoxiclavIvPlan, CoAmoxiclavIvVial, CoAmoxiclavSuspension,
    CoAmoxiclavSuspensionPlan, CoAmoxiclavTablet, CoAmoxiclavTabletPlan,
};
pub use guardrails::{
    evaluate_furosemide_iv, evaluate_meropenem_iv, evaluate_phenytoin_iv, evaluate_vancomycin_iv,
    plan_amiodarone_iv, plan_heparin_iv_protocol, plan_mgso4_iv_protocol,
    plan_octreotide_iv_infusion, plan_ppi_ugib_infusion, plan_streptokinase_iv_protocol,
    AmiodaroneDoseProtocol, AmiodaroneIvPlan, FurosemideDripEvaluation, HeparinIndication,
    HeparinProtocolPlan, MeropenemInfusionEvaluation, Mgso4Indication, Mgso4ProtocolPlan,
    OctreotideInfusionPlan, PhenytoinDripEvaluation, PpiAgent, PpiInfusionPlan,
    StreptokinaseIndication, StreptokinaseProtocolPlan, VancomycinDripEvaluation,
};
pub use recipes::{prepare_standard_recipe, StandardIvRecipe, StandardPrepSheet};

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
    fn test_norepinephrine_4_in_250_prep_and_24h_supply() {
        let sheet = prepare_standard_recipe(
            StandardIvRecipe::Norepinephrine4In250,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();

        assert_eq!(sheet.preferred_diluent, Diluent::D5W);
        assert_approx(sheet.calculation.drug_volume_to_draw_ml, 4.0, 1e-6);
        assert_approx(sheet.calculation.diluent_to_discard_ml, 4.0, 1e-6);
        assert_approx(sheet.calculation.diluent_volume_used_ml, 246.0, 1e-6);
        assert_approx(sheet.calculation.final_conc_mcg_per_ml, 16.0, 1e-6);
        assert_eq!(sheet.calculation.whole_stock_units_to_open, 1);

        let supply = calculate_rate_and_supply(
            &sheet.calculation,
            TargetInfusionOrder::McgPerKgPerMin(0.1),
            Some(70.0),
            24.0,
        )
        .unwrap();
        assert_approx(supply.pump_rate_ml_per_hr, 26.25, 1e-6);
        assert_approx(supply.total_volume_needed_ml, 630.0, 1e-6);
        assert_approx(supply.total_drug_amount_needed, 10.08, 0.01);
        assert_eq!(supply.bags_or_syringes_needed, 3);
    }

    #[test]
    fn test_morphine_1_to_5_ratio_and_rate() {
        let stock_mo = StockPresentation::new(10.0, 1.0).unwrap();
        let calc =
            calculate_by_ratio(1.0, 5.0, 50.0, stock_mo, MixingMethod::SyringeQsToTotal).unwrap();

        assert_approx(calc.drug_amount_needed, 10.0, 1e-6);
        assert_approx(calc.drug_volume_to_draw_ml, 1.0, 1e-6);
        assert_approx(calc.diluent_volume_used_ml, 49.0, 1e-6);
        assert_approx(calc.final_conc_per_ml, 0.2, 1e-6);

        let supply =
            calculate_rate_and_supply(&calc, TargetInfusionOrder::MgPerHr(2.0), None, 12.0)
                .unwrap();
        assert_approx(supply.pump_rate_ml_per_hr, 10.0, 1e-6);
        assert_approx(supply.hours_per_bag, 5.0, 1e-6);
        assert_eq!(supply.bags_or_syringes_needed, 3);
    }

    #[test]
    fn test_furosemide_250mg_ototoxicity_guardrail() {
        let too_fast = evaluate_furosemide_iv(250.0, 50.0, 60.0, Diluent::Nss).unwrap();
        assert!(!too_fast.is_safe_rate);
        assert_approx(too_fast.min_safe_duration_minutes, 62.5, 1e-6);

        let safe = evaluate_furosemide_iv(250.0, 50.0, 120.0, Diluent::Nss).unwrap();
        assert!(safe.is_safe_rate);
        assert_approx(safe.pump_rate_ml_per_hr, 25.0, 1e-6);
    }

    #[test]
    fn test_phenytoin_vancomycin_and_meropenem_guardrails() {
        assert!(evaluate_phenytoin_iv(1000.0, 100.0, 30.0, Diluent::D5W, false).is_err());

        let pht_adult = evaluate_phenytoin_iv(1000.0, 100.0, 30.0, Diluent::Nss, false).unwrap();
        assert!(pht_adult.is_safe_rate);
        let pht_elderly = evaluate_phenytoin_iv(1000.0, 100.0, 30.0, Diluent::Nss, true).unwrap();
        assert!(!pht_elderly.is_safe_rate);

        let vanco_bad = evaluate_vancomycin_iv(1000.0, 100.0, 60.0, Diluent::Nss, false).unwrap();
        assert!(!vanco_bad.is_safe_concentration);
        assert!(!vanco_bad.is_safe_rate);

        let vanco_ok = evaluate_vancomycin_iv(1000.0, 250.0, 120.0, Diluent::Nss, false).unwrap();
        assert!(vanco_ok.is_safe_concentration);
        assert!(vanco_ok.is_safe_rate);

        let mero_nss = evaluate_meropenem_iv(1000.0, 100.0, 3.0, Diluent::Nss).unwrap();
        assert!(mero_nss.is_stable_for_extended_infusion);
        let mero_d5w = evaluate_meropenem_iv(1000.0, 100.0, 3.0, Diluent::D5W).unwrap();
        assert!(!mero_d5w.is_stable_for_extended_infusion);

        assert!(StandardIvRecipe::AmiodaroneMaint900In500.is_diluent_compatible(Diluent::D5W));
        assert!(!StandardIvRecipe::AmiodaroneMaint900In500.is_diluent_compatible(Diluent::Nss));
    }

    #[test]
    fn test_octreotide_8h_and_10h_drips() {
        let plan_10h_50 = plan_octreotide_iv_infusion(
            50.0,
            10.0,
            50.0,
            Diluent::Nss,
            MixingMethod::SyringeQsToTotal,
        )
        .unwrap();
        assert_approx(plan_10h_50.drug_mcg_per_bag, 500.0, 1e-6);
        assert_eq!(plan_10h_50.admixture.whole_stock_units_to_open, 5);
        assert_approx(plan_10h_50.pump_rate_ml_per_hr, 5.0, 1e-6);
        assert!(plan_10h_50.is_within_standard_ugib_protocol);

        let plan_8h_100 = plan_octreotide_iv_infusion(
            50.0,
            8.0,
            100.0,
            Diluent::Nss,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();
        assert_approx(plan_8h_100.drug_mcg_per_bag, 400.0, 1e-6);
        assert_eq!(plan_8h_100.admixture.whole_stock_units_to_open, 4);
        assert_approx(plan_8h_100.pump_rate_ml_per_hr, 12.5, 1e-6);

        let sheet = prepare_standard_recipe(
            StandardIvRecipe::Octreotide400McgIn50,
            MixingMethod::SyringeQsToTotal,
        )
        .unwrap();
        let supply = calculate_rate_and_supply(
            &sheet.calculation,
            TargetInfusionOrder::McgPerHr(50.0),
            None,
            24.0,
        )
        .unwrap();
        assert_approx(supply.pump_rate_ml_per_hr, 6.25, 1e-6);
        assert_eq!(supply.bags_or_syringes_needed, 3);
    }

    #[test]
    fn test_ppi_ugib_omeprazole_and_pantoprazole() {
        let ome_nss = plan_ppi_ugib_infusion(
            PpiAgent::Omeprazole,
            80.0,
            100.0,
            Diluent::Nss,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();
        assert_approx(ome_nss.pump_rate_ml_per_hr, 10.0, 1e-6);
        assert_approx(ome_nss.hours_per_bag, 10.0, 1e-6);
        assert_eq!(ome_nss.admixture.whole_stock_units_to_open, 2);
        assert_eq!(ome_nss.total_bags_for_72h, 8);
        assert!(ome_nss.is_within_stability);

        let ome_d5w = plan_ppi_ugib_infusion(
            PpiAgent::Omeprazole,
            80.0,
            100.0,
            Diluent::D5W,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();
        assert!(!ome_d5w.is_within_stability);

        let panto_d5w = plan_ppi_ugib_infusion(
            PpiAgent::Pantoprazole,
            80.0,
            100.0,
            Diluent::D5W,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();
        assert!(panto_d5w.is_within_stability);
        assert_approx(panto_d5w.pump_rate_ml_per_hr, 10.0, 1e-6);
    }

    #[test]
    fn test_mgso4_eclampsia_and_renal_warning() {
        let ecl_ok = plan_mgso4_iv_protocol(
            Mgso4Indication::EclampsiaPreeclampsia,
            Some(2.0),
            Diluent::D5W,
            Some(90.0),
        )
        .unwrap();
        assert_approx(ecl_ok.loading_dose_g, 4.0, 1e-6);
        assert_approx(ecl_ok.loading_pump_rate_ml_per_hr, 300.0, 1e-6);
        assert_approx(ecl_ok.maintenance_pump_rate_ml_per_hr.unwrap(), 50.0, 1e-6);
        assert!(!ecl_ok.renal_toxicity_warning);

        let ecl_renal = plan_mgso4_iv_protocol(
            Mgso4Indication::EclampsiaPreeclampsia,
            None,
            Diluent::Nss,
            Some(20.0),
        )
        .unwrap();
        assert!(ecl_renal.renal_toxicity_warning);
        assert_approx(ecl_renal.maintenance_g_per_hr.unwrap(), 1.0, 1e-6);
        assert_approx(ecl_renal.maintenance_pump_rate_ml_per_hr.unwrap(), 25.0, 1e-6);

        let sheet = prepare_standard_recipe(
            StandardIvRecipe::Mgso4Maint10gIn250,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();
        let supply = calculate_rate_and_supply(
            &sheet.calculation,
            TargetInfusionOrder::GramsPerHr(2.0),
            None,
            24.0,
        )
        .unwrap();
        assert_approx(supply.pump_rate_ml_per_hr, 50.0, 1e-6);
        assert_eq!(supply.bags_or_syringes_needed, 5);
    }

    #[test]
    fn test_heparin_vte_and_acs_protocols() {
        let vte = plan_heparin_iv_protocol(HeparinIndication::Vte, 70.0, 100.0).unwrap();
        assert_approx(vte.bolus_units, 5_600.0, 1e-6);
        assert_approx(vte.bolus_draw_volume_from_5000u_ml, 1.12, 1e-6);
        assert_approx(vte.maintenance_units_per_hr, 1_260.0, 1e-6);
        assert_approx(vte.pump_rate_ml_per_hr, 12.6, 1e-6);
        assert!(!vte.bolus_was_capped);

        let acs = plan_heparin_iv_protocol(HeparinIndication::Acs, 100.0, 100.0).unwrap();
        assert_approx(acs.bolus_units, 4_000.0, 1e-6);
        assert!(acs.bolus_was_capped);
        assert_approx(acs.maintenance_units_per_hr, 1_000.0, 1e-6);
        assert!(acs.maintenance_was_capped);
        assert_approx(acs.pump_rate_ml_per_hr, 10.0, 1e-6);
    }

    #[test]
    fn test_streptokinase_stemi_pe_and_prior_exposure_block() {
        let stemi =
            plan_streptokinase_iv_protocol(StreptokinaseIndication::Stemi, Diluent::Nss, false)
                .unwrap();
        assert_approx(stemi.initial_dose_iu, 1_500_000.0, 1e-6);
        assert_approx(stemi.initial_pump_rate_ml_per_hr, 100.0, 1e-6);
        assert_eq!(stemi.vials_1_5mu_needed_first_24h, 1);

        let pe = plan_streptokinase_iv_protocol(
            StreptokinaseIndication::PulmonaryEmbolism,
            Diluent::Nss,
            false,
        )
        .unwrap();
        assert_approx(pe.initial_dose_iu, 250_000.0, 1e-6);
        assert_approx(pe.maintenance_pump_rate_ml_per_hr.unwrap(), 10.0, 1e-6);
        assert_eq!(pe.vials_1_5mu_needed_first_24h, 2);

        assert!(
            plan_streptokinase_iv_protocol(StreptokinaseIndication::Stemi, Diluent::Nss, true)
                .is_err()
        );
    }

    #[test]
    fn test_amiodarone_all_doses_150_300_600_900() {
        assert!(plan_amiodarone_iv(AmiodaroneDoseProtocol::Bolus150Mg, 100.0, Diluent::Nss).is_err());

        let b150 =
            plan_amiodarone_iv(AmiodaroneDoseProtocol::Bolus150Mg, 100.0, Diluent::D5W).unwrap();
        assert_approx(b150.initial_pump_rate_ml_per_hr, 600.0, 1e-6);
        assert_eq!(b150.ampoules_150mg_needed, 1);
        assert!(!b150.requires_central_line);

        let d600 =
            plan_amiodarone_iv(AmiodaroneDoseProtocol::Drip600MgOver24Hr, 500.0, Diluent::D5W)
                .unwrap();
        assert_approx(d600.initial_pump_rate_ml_per_hr, 20.8333, 0.01);
        assert_eq!(d600.ampoules_150mg_needed, 4);
        assert!(!d600.requires_central_line);

        let d900_conc =
            plan_amiodarone_iv(AmiodaroneDoseProtocol::Drip900MgOver24Hr, 250.0, Diluent::D5W)
                .unwrap();
        assert!(d900_conc.requires_central_line);
        assert_eq!(d900_conc.ampoules_150mg_needed, 6);

        let std900 = plan_amiodarone_iv(
            AmiodaroneDoseProtocol::Standard900MgTwoRate24Hr,
            500.0,
            Diluent::D5W,
        )
        .unwrap();
        assert_approx(std900.initial_pump_rate_ml_per_hr, 33.3333, 0.01);
        assert_approx(std900.second_phase_pump_rate_ml_per_hr.unwrap(), 16.6667, 0.01);
        assert!(!std900.requires_central_line);
    }

    #[test]
    fn test_co_amoxiclav_tablet_suspension_and_iv() {
        let bad_tab =
            evaluate_co_amoxiclav_tablet(CoAmoxiclavTablet::Tab625MgRatio4To1, 2.0, 2).unwrap();
        assert_approx(bad_tab.amox_mg_per_day, 2000.0, 1e-6);
        assert_approx(bad_tab.clav_mg_per_day, 500.0, 1e-6);
        assert!(bad_tab.exceeds_clavulanate_limit);

        let ok_tab =
            evaluate_co_amoxiclav_tablet(CoAmoxiclavTablet::Tab1000MgRatio7To1, 1.0, 2).unwrap();
        assert_approx(ok_tab.clav_mg_per_day, 250.0, 1e-6);
        assert!(!ok_tab.exceeds_clavulanate_limit);

        let es_plan = plan_co_amoxiclav_suspension(
            CoAmoxiclavSuspension::Susp642_9EsPer5MlRatio14To1,
            15.0,
            90.0,
            2,
        )
        .unwrap();
        assert_approx(es_plan.practical_volume_ml_per_dose, 5.5, 1e-6);
        assert_approx(es_plan.delivered_clav_mg_per_kg_day, 6.292, 0.01);
        assert!(!es_plan.exceeds_clavulanate_limit);

        let wrong_ratio = plan_co_amoxiclav_suspension(
            CoAmoxiclavSuspension::Susp312_5Per5MlRatio4To1,
            15.0,
            90.0,
            2,
        )
        .unwrap();
        assert!(wrong_ratio.exceeds_clavulanate_limit);
        assert_approx(wrong_ratio.delivered_clav_mg_per_kg_day, 22.5, 0.1);

        let rev_susp = evaluate_co_amoxiclav_suspension_volume(
            CoAmoxiclavSuspension::Susp457Per5MlRatio7To1,
            5.0,
            2,
            20.0,
        )
        .unwrap();
        assert_approx(rev_susp.delivered_amox_mg_per_kg_day, 40.0, 1e-6);
        assert_approx(rev_susp.delivered_clav_mg_per_kg_day, 5.7, 1e-6);
        assert!(!rev_susp.exceeds_clavulanate_limit);

        let iv_adult = plan_co_amoxiclav_iv(
            CoAmoxiclavIvVial::Vial1200MgRatio5To1,
            1000.0,
            3,
            None,
            Diluent::Nss,
        )
        .unwrap();
        assert_approx(iv_adult.clav_mg_per_dose, 200.0, 1e-6);
        assert_approx(iv_adult.clav_mg_per_day, 600.0, 1e-6);
        assert_approx(iv_adult.draw_volume_ml_per_dose, 20.0, 1e-6);
        assert!(!iv_adult.exceeds_clavulanate_limit);

        let iv_ped = plan_co_amoxiclav_iv(
            CoAmoxiclavIvVial::Vial1200MgRatio5To1,
            500.0,
            3,
            Some(20.0),
            Diluent::Nss,
        )
        .unwrap();
        assert_approx(iv_ped.clav_mg_per_dose, 100.0, 1e-6);
        assert_approx(iv_ped.total_co_amoxiclav_mg_per_dose, 600.0, 1e-6);
        assert_approx(iv_ped.draw_volume_ml_per_dose, 10.0, 1e-6);
        assert!(!iv_ped.exceeds_clavulanate_limit);

        assert!(plan_co_amoxiclav_iv(
            CoAmoxiclavIvVial::Vial1200MgRatio5To1,
            1000.0,
            3,
            None,
            Diluent::D5W
        )
        .is_err());
    }
}
