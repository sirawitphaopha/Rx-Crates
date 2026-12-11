//! # Parenteral Nutrition (TPN) & Burn Fluid Resuscitation Module (`nutrition_burn`)
//!
//! โมดูลคำนวณโภชนาการทางหลอดเลือดดำ (TPN) และสารน้ำกู้ชีพผู้ป่วยแผลไฟไหม้ (Audit หมวด C):
//! 1. **Total Parenteral Nutrition (`tpn`):**
//!    - คำนวณพลังงานจากสารอาหารหลักตามมาตรฐาน ASPEN: Hydrous Dextrose (`3.4 kcal/g`),
//!      Amino Acids (`4.0 kcal/g`) และ IV Lipid Emulsion (`10.0 kcal/g`)
//!    - คำนวณ **GIR (Glucose Infusion Rate: mg/kg/min)** พร้อม Guardrail แยกผู้ใหญ่ (`<= 5 mg/kg/min`)
//!      และเด็ก/ทารก (`<= 14 mg/kg/min`) รวมถึงฟังก์ชันคำนวณ GIR ด่วนจากสารน้ำ Dextrose ข้างเตียง (เช่น D10W)
//!    - คำนวณ **Estimated Osmolarity (`mOsm/L`)** เพื่อแยกเกณฑ์ **Peripheral Line (`<= 900 mOsm/L`)**
//!      กับ **Central Line (`> 900 mOsm/L`)** และอัตราส่วน **NPC:N (Non-Protein Calorie to Nitrogen Ratio)**
//! 2. **Burn Fluid Resuscitation (`burn`):**
//!    - คำนวณสารน้ำ LRS 24 ชั่วโมงแรกด้วย **Parkland Formula (`4 mL/kg/%TBSA`)**,
//!      **Modified Brooke (`2 mL/kg/%TBSA` — ABA Consensus)** และ **Pediatric (`3 mL/kg/%TBSA`)**
//!    - รองรับการหักลบ **เวลาที่ผ่านไปตั้งแต่เกิดแผลไฟไหม้** และ **สารน้ำที่ได้รับมาก่อนถึง รพ.** เพื่อคำนวณ
//!      Catch-up Rate (`mL/hr`) ในช่วง 8 ชั่วโมงแรกได้อย่างแม่นยำ พร้อมเป้าหมาย Urine Output

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum NutritionBurnError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    InvalidClinicalCondition { reason: &'static str },
}

impl fmt::Display for NutritionBurnError {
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

impl std::error::Error for NutritionBurnError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, NutritionBurnError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(NutritionBurnError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, NutritionBurnError> {
    if !value.is_finite() || value < 0.0 {
        return Err(NutritionBurnError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

// ============================================================================
// 2. TOTAL PARENTERAL NUTRITION (TPN: GIR, CALORIES, NPC:N & OSMOLARITY)
// ============================================================================
pub mod tpn {
    use super::{check_non_negative, check_positive, NutritionBurnError};

    pub const ASPEN_PERIPHERAL_MAX_OSMOLARITY: f64 = 900.0;
    pub const ADULT_MAX_GIR_MG_KG_MIN: f64 = 5.0;
    pub const PEDIATRIC_MAX_GIR_MG_KG_MIN: f64 = 14.0;
    pub const MAX_LIPID_G_KG_DAY: f64 = 2.5;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum TpnAgeGroup {
        Adult,
        PediatricOrNeonate,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum TpnAccessRoute {
        PeripheralAllowed,
        CentralLineRequired,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct TpnOrderInput {
        pub weight_kg: f64,
        pub age_group: TpnAgeGroup,
        pub dextrose_grams: f64,
        pub amino_acids_grams: f64,
        pub lipid_grams: f64,
        pub monovalent_cations_meq: f64,
        pub total_volume_ml: f64,
        pub infusion_hours: f64,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct TpnEvaluationResult {
        pub pump_rate_ml_per_hr: f64,
        pub dextrose_kcal: f64,
        pub protein_kcal: f64,
        pub lipid_kcal: f64,
        pub total_kcal: f64,
        pub kcal_per_kg: f64,
        pub dextrose_kcal_percent: f64,
        pub protein_kcal_percent: f64,
        pub lipid_kcal_percent: f64,
        pub protein_g_per_kg: f64,
        pub lipid_g_per_kg: f64,
        pub npc_to_nitrogen_ratio: Option<f64>,
        pub gir_mg_per_kg_min: f64,
        pub gir_exceeds_limit: bool,
        pub lipid_exceeds_limit: bool,
        pub estimated_osmolarity_mosm_l: f64,
        pub recommended_route: TpnAccessRoute,
        pub clinical_guidance: &'static str,
    }

    pub fn evaluate_tpn_regimen(
        input: &TpnOrderInput,
    ) -> Result<TpnEvaluationResult, NutritionBurnError> {
        let w = check_positive("weight_kg", input.weight_kg)?;
        let dex_g = check_non_negative("dextrose_grams", input.dextrose_grams)?;
        let aa_g = check_non_negative("amino_acids_grams", input.amino_acids_grams)?;
        let lip_g = check_non_negative("lipid_grams", input.lipid_grams)?;
        let elec_meq = check_non_negative("monovalent_cations_meq", input.monovalent_cations_meq)?;
        let vol_ml = check_positive("total_volume_ml", input.total_volume_ml)?;
        let hrs = check_positive("infusion_hours", input.infusion_hours)?;

        let pump_rate = vol_ml / hrs;
        let vol_l = vol_ml / 1000.0;

        let dex_kcal = dex_g * 3.4;
        let pro_kcal = aa_g * 4.0;
        let lip_kcal = lip_g * 10.0;
        let total_kcal = dex_kcal + pro_kcal + lip_kcal;

        let (dex_pct, pro_pct, lip_pct) = if total_kcal > 0.0 {
            (
                (dex_kcal / total_kcal) * 100.0,
                (pro_kcal / total_kcal) * 100.0,
                (lip_kcal / total_kcal) * 100.0,
            )
        } else {
            (0.0, 0.0, 0.0)
        };

        let npc_n = if aa_g > 0.0 {
            let nitrogen_g = aa_g / 6.25;
            Some((dex_kcal + lip_kcal) / nitrogen_g)
        } else {
            None
        };

        let gir = (dex_g * 1000.0) / (w * hrs * 60.0);
        let max_gir = match input.age_group {
            TpnAgeGroup::Adult => ADULT_MAX_GIR_MG_KG_MIN,
            TpnAgeGroup::PediatricOrNeonate => PEDIATRIC_MAX_GIR_MG_KG_MIN,
        };
        let gir_warn = gir > max_gir + 1e-6;

        let lipid_g_kg = lip_g / w;
        let lipid_warn = lipid_g_kg > MAX_LIPID_G_KG_DAY + 1e-6 || lip_pct > 60.0 + 1e-6;

        let total_mosm = (dex_g * 5.0) + (aa_g * 10.0) + (lip_g * 1.5) + (elec_meq * 2.0);
        let osmolarity = total_mosm / vol_l;
        let route = if osmolarity <= ASPEN_PERIPHERAL_MAX_OSMOLARITY + 1e-6 {
            TpnAccessRoute::PeripheralAllowed
        } else {
            TpnAccessRoute::CentralLineRequired
        };

        let guidance = if gir_warn && route == TpnAccessRoute::CentralLineRequired {
            "เตือนคู่! 1) GIR เกินเพดานแนะนำ (เสี่ยง Hyperglycemia/ตับคั่งไขมัน/CO₂ คั่ง) 2) Osmolarity > 900 mOsm/L ต้องบริหารผ่าน Central Line เท่านั้น — ติดตาม DTX, Electrolyte (K, P, Mg กัน Refeeding Syndrome) และ Triglycerides"
        } else if gir_warn {
            "เตือน GIR เกินเพดานแนะนำ! พิจารณาลดปริมาณ Dextrose หรือยืดเวลาหยด เพื่อป้องกันภาวะน้ำตาลสูงและตับคั่งไขมัน"
        } else if lipid_warn {
            "เตือนปริมาณไขมันสูงเกินเกณฑ์ (> 2.5 g/kg/day หรือ > 60% kcal)! เสี่ยง Hypertriglyceridemia และ Fat Overload Syndrome — แนะนำติดตามระดับ Serum Triglycerides (< 400 mg/dL)"
        } else if route == TpnAccessRoute::CentralLineRequired {
            "Osmolarity > 900 mOsm/L: ต้องบริหารผ่าน Central Line (CPN) เท่านั้น! เฝ้าระวัง Refeeding Syndrome (ติดตาม K⁺, PO₄³⁻, Mg²⁺) และเจาะ DTX ทุก 6 ชม. ในช่วงเริ่มต้น"
        } else {
            "Osmolarity <= 900 mOsm/L และ GIR อยู่ในเกณฑ์ปลอดภัย: สามารถบริหารผ่าน Peripheral Line (PPN) หรือ Central Line ได้ ควรติดตามอาการ Phlebitis, DTX และเกลือแร่"
        };

        Ok(TpnEvaluationResult {
            pump_rate_ml_per_hr: pump_rate,
            dextrose_kcal: dex_kcal,
            protein_kcal: pro_kcal,
            lipid_kcal: lip_kcal,
            total_kcal,
            kcal_per_kg: total_kcal / w,
            dextrose_kcal_percent: dex_pct,
            protein_kcal_percent: pro_pct,
            lipid_kcal_percent: lip_pct,
            protein_g_per_kg: aa_g / w,
            lipid_g_per_kg: lipid_g_kg,
            npc_to_nitrogen_ratio: npc_n,
            gir_mg_per_kg_min: gir,
            gir_exceeds_limit: gir_warn,
            lipid_exceeds_limit: lipid_warn,
            estimated_osmolarity_mosm_l: osmolarity,
            recommended_route: route,
            clinical_guidance: guidance,
        })
    }

    pub fn gir_from_dextrose_infusion(
        dextrose_percent_wv: f64,
        rate_ml_per_hr: f64,
        weight_kg: f64,
    ) -> Result<f64, NutritionBurnError> {
        let pct = check_positive("dextrose_percent_wv", dextrose_percent_wv)?;
        let rate = check_positive("rate_ml_per_hr", rate_ml_per_hr)?;
        let w = check_positive("weight_kg", weight_kg)?;

        Ok((pct * 10.0 * rate) / (w * 60.0))
    }
}

// ============================================================================
// 3. BURN FLUID RESUSCITATION (PARKLAND & MODIFIED BROOKE)
// ============================================================================
pub mod burn {
    use super::{check_non_negative, check_positive, NutritionBurnError};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum BurnResuscitationFormula {
        Parkland4Ml,
        ModifiedBrooke2Ml,
        Pediatric3Ml,
    }

    impl BurnResuscitationFormula {
        #[must_use]
        pub fn ml_per_kg_per_tbsa(self) -> f64 {
            match self {
                Self::Parkland4Ml => 4.0,
                Self::ModifiedBrooke2Ml => 2.0,
                Self::Pediatric3Ml => 3.0,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct BurnResuscitationPlan {
        pub formula: BurnResuscitationFormula,
        pub total_24h_volume_ml: f64,
        pub first_8h_target_volume_ml: f64,
        pub first_8h_remaining_volume_ml: f64,
        pub first_8h_remaining_hours: f64,
        pub first_8h_pump_rate_ml_per_hr: f64,
        pub next_16h_volume_ml: f64,
        pub next_16h_pump_rate_ml_per_hr: f64,
        pub target_urine_output_ml_per_hr: f64,
        pub clinical_guidance: &'static str,
    }

    pub fn plan_burn_resuscitation(
        weight_kg: f64,
        tbsa_percent: f64,
        hours_since_burn: f64,
        prehospital_fluid_given_ml: f64,
        formula: BurnResuscitationFormula,
    ) -> Result<BurnResuscitationPlan, NutritionBurnError> {
        let w = check_positive("weight_kg", weight_kg)?;
        let tbsa = check_positive("tbsa_percent", tbsa_percent)?;
        if tbsa > 100.0 {
            return Err(NutritionBurnError::OutOfRange {
                field: "tbsa_percent",
                value: tbsa,
                min: 1.0,
                max: 100.0,
            });
        }
        let elapsed = check_non_negative("hours_since_burn", hours_since_burn)?;
        if elapsed >= 8.0 {
            return Err(NutritionBurnError::OutOfRange {
                field: "hours_since_burn (must be < 8.0 hr for first 8-hour phase)",
                value: elapsed,
                min: 0.0,
                max: 7.99,
            });
        }
        let pre_fluid =
            check_non_negative("prehospital_fluid_given_ml", prehospital_fluid_given_ml)?;

        let total_24h = formula.ml_per_kg_per_tbsa() * w * tbsa;
        let first_8h_target = total_24h / 2.0;
        let next_16h_vol = total_24h / 2.0;

        let rem_8h_vol = (first_8h_target - pre_fluid).max(0.0);
        let rem_8h_hrs = 8.0 - elapsed;
        let first_8h_rate = rem_8h_vol / rem_8h_hrs;
        let next_16h_rate = next_16h_vol / 16.0;

        let uo_target = if w < 30.0 || formula == BurnResuscitationFormula::Pediatric3Ml {
            1.0 * w
        } else {
            0.5 * w
        };

        let guidance = if pre_fluid >= first_8h_target {
            "ได้รับสารน้ำก่อนถึง รพ. ครบตามเป้า 8 ชม. แรกแล้ว: ประเมินปัสสาวะ (Urine Output) และสัญญาณชีพอย่างใกล้ชิดเพื่อป้องกัน Fluid Overload ก่อนเข้าช่วง 16 ชม. ถัดมา"
        } else if tbsa < 15.0 && w >= 30.0 {
            "หมายเหตุ: แผลไฟไหม้ < 15–20% TBSA ในผู้ใหญ่อาจไม่จำเป็นต้องทำ Formal IV Burn Resuscitation (พิจารณาให้สารน้ำตามอาการ/ดื่มน้ำ)"
        } else {
            "ใช้ Lactated Ringer's (LRS) เป็นสารน้ำหลัก และปรับอัตราหยดทุกชั่วโมงตาม Urine Output เป็นสำคัญ (ผู้ใหญ่เป้า 0.5 mL/kg/hr, เด็ก 1 mL/kg/hr, แผลไฟช็อต 1–1.5 mL/kg/hr)"
        };

        Ok(BurnResuscitationPlan {
            formula,
            total_24h_volume_ml: total_24h,
            first_8h_target_volume_ml: first_8h_target,
            first_8h_remaining_volume_ml: rem_8h_vol,
            first_8h_remaining_hours: rem_8h_hrs,
            first_8h_pump_rate_ml_per_hr: first_8h_rate,
            next_16h_volume_ml: next_16h_vol,
            next_16h_pump_rate_ml_per_hr: next_16h_rate,
            target_urine_output_ml_per_hr: uo_target,
            clinical_guidance: guidance,
        })
    }
}

// ============================================================================
// 4. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use burn::{plan_burn_resuscitation, BurnResuscitationFormula, BurnResuscitationPlan};
pub use tpn::{
    evaluate_tpn_regimen, gir_from_dextrose_infusion, TpnAccessRoute, TpnAgeGroup,
    TpnEvaluationResult, TpnOrderInput, ASPEN_PERIPHERAL_MAX_OSMOLARITY,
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
    fn test_tpn_central_line_and_gir_evaluation() {
        let input = TpnOrderInput {
            weight_kg: 70.0,
            age_group: TpnAgeGroup::Adult,
            dextrose_grams: 300.0,
            amino_acids_grams: 100.0,
            lipid_grams: 60.0,
            monovalent_cations_meq: 150.0,
            total_volume_ml: 2000.0,
            infusion_hours: 24.0,
        };
        let res = evaluate_tpn_regimen(&input).unwrap();
        assert_approx(res.total_kcal, 2020.0, 1e-6);
        assert_approx(res.npc_to_nitrogen_ratio.unwrap(), 101.25, 1e-6);
        assert_approx(res.gir_mg_per_kg_min, 2.9762, 0.01);
        assert!(!res.gir_exceeds_limit);
        assert!(!res.lipid_exceeds_limit);
        assert_approx(res.estimated_osmolarity_mosm_l, 1445.0, 1e-6);
        assert_eq!(res.recommended_route, TpnAccessRoute::CentralLineRequired);
    }

    #[test]
    fn test_tpn_peripheral_allowed_and_high_gir_warning() {
        let ppn = TpnOrderInput {
            weight_kg: 60.0,
            age_group: TpnAgeGroup::Adult,
            dextrose_grams: 150.0,
            amino_acids_grams: 70.0,
            lipid_grams: 50.0,
            monovalent_cations_meq: 100.0,
            total_volume_ml: 2500.0,
            infusion_hours: 24.0,
        };
        let res_ppn = evaluate_tpn_regimen(&ppn).unwrap();
        assert_approx(res_ppn.estimated_osmolarity_mosm_l, 690.0, 1e-6);
        assert_eq!(res_ppn.recommended_route, TpnAccessRoute::PeripheralAllowed);

        let high_gir = TpnOrderInput {
            weight_kg: 50.0,
            dextrose_grams: 450.0,
            ..ppn
        };
        let res_high = evaluate_tpn_regimen(&high_gir).unwrap();
        assert!(res_high.gir_exceeds_limit);

        let quick_gir = gir_from_dextrose_infusion(10.0, 100.0, 50.0).unwrap();
        assert_approx(quick_gir, 3.3333, 0.01);
    }

    #[test]
    fn test_parkland_and_modified_brooke_burn_resuscitation() {
        let park0 =
            plan_burn_resuscitation(70.0, 40.0, 0.0, 0.0, BurnResuscitationFormula::Parkland4Ml)
                .unwrap();
        assert_approx(park0.total_24h_volume_ml, 11_200.0, 1e-6);
        assert_approx(park0.first_8h_pump_rate_ml_per_hr, 700.0, 1e-6);
        assert_approx(park0.next_16h_pump_rate_ml_per_hr, 350.0, 1e-6);
        assert_approx(park0.target_urine_output_ml_per_hr, 35.0, 1e-6);

        let park_delay = plan_burn_resuscitation(
            70.0,
            40.0,
            2.0,
            1_000.0,
            BurnResuscitationFormula::Parkland4Ml,
        )
        .unwrap();
        assert_approx(park_delay.first_8h_remaining_volume_ml, 4_600.0, 1e-6);
        assert_approx(park_delay.first_8h_remaining_hours, 6.0, 1e-6);
        assert_approx(park_delay.first_8h_pump_rate_ml_per_hr, 766.6667, 0.01);

        let brooke = plan_burn_resuscitation(
            70.0,
            40.0,
            0.0,
            0.0,
            BurnResuscitationFormula::ModifiedBrooke2Ml,
        )
        .unwrap();
        assert_approx(brooke.total_24h_volume_ml, 5_600.0, 1e-6);

        assert!(
            plan_burn_resuscitation(70.0, 110.0, 0.0, 0.0, BurnResuscitationFormula::Parkland4Ml)
                .is_err()
        );
        assert!(
            plan_burn_resuscitation(70.0, 40.0, 8.0, 0.0, BurnResuscitationFormula::Parkland4Ml)
                .is_err()
        );
    }
}
