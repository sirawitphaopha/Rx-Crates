//! # Emergency Medicine & Clinical Toxicology Module (`emergency`)
//!
//! โมดูลคำนวณโปรโตคอลยาฉุกเฉินและพิษวิทยาหน้างาน ER / ICU (Audit หมวด B):
//! 1. **Paracetamol Overdose & N-Acetylcysteine (`nac`):**
//!    - ประเมินความเสี่ยงพิษต่อตับด้วยสมการ **Rumack-Matthew Nomogram** (4–24 ชม. หลังกินยาแบบครั้งเดียว)
//!    - คำนวณแผนผสมและอัตราปั๊มครบทั้ง **3-Bag Prescott Protocol (21 ชม.)** และ **2-Bag SNAP Protocol (20 ชม.)**
//!    - จำกัดเพดานน้ำหนักที่ `100 kg` และปรับปริมาตรสารน้ำ D5W อัตโนมัติสำหรับผู้ป่วยเด็ก (`< 20 kg`, `20–40 kg`)
//!      เพื่อป้องกันภาวะ Hyponatremia / Fluid Overload พร้อมคำนวณปริมาตรดูดจากยาตั้งต้น `20% NAC (200 mg/mL)`
//! 2. **Acute Hyperkalemia Management (`hyperkalemia`):**
//!    - ประเมินความเร่งด่วนตามระดับ Serum K⁺ และการเปลี่ยนแปลงของ EKG (10% Calcium Gluconate)
//!    - คำนวณสูตร **Regular Insulin + 50% Dextrose** โดยปรับลด RI เหลือ `5 units` ในภาวะไตเสื่อมรุนแรง (`CrCl < 30`)
//!      เพื่อลดความเสี่ยง Delayed Hypoglycemia และดักเงื่อนไขงด Dextrose เมื่อ `DTX >= 250 mg/dL`
//! 3. **DKA / HHS Insulin & Electrolyte Protocol (`dka`):**
//!    - **Potassium Safety Gate:** บล็อกและสั่ง **HOLD INSULIN ทันที** หาก `Serum K⁺ < 3.3 mEq/L`
//!    - คำนวณอัตรา Regular Insulin IV (`0.1 units/kg/hr` หรือ `0.14 units/kg/hr` ไม่มี Bolus)
//!    - ตรวจสอบเกณฑ์เติม Dextrose (`BG <= 250 mg/dL` ใน DKA / `<= 300 mg/dL` ใน HHS) และปรับลด Rate Insulin อัตโนมัติ

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบข้อมูลนำเข้าในโมดูลยาฉุกเฉินและพิษวิทยา
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum EmergencyError {
    /// ค่าตัวเลขต้องมากกว่า 0 และเป็นจำนวนจริง
    NonPositiveValue { field: &'static str, value: f64 },
    /// ค่าอยู่นอกช่วงที่ยอมรับได้ของโปรโตคอล (เช่น เวลาเจาะเลือด Rumack-Matthew ต้องอยู่ระหว่าง 4–24 ชม.)
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
}

impl fmt::Display for EmergencyError {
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
        }
    }
}

impl std::error::Error for EmergencyError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, EmergencyError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(EmergencyError::NonPositiveValue { field, value });
    }
    Ok(value)
}

// ============================================================================
// 2. PARACETAMOL OVERDOSE & N-ACETYLCYSTEINE (NAC) PROTOCOL
// ============================================================================
pub mod nac {
    use super::{check_positive, EmergencyError};

    /// เพดานน้ำหนักสูงสุดสำหรับการคำนวณขนาดยา NAC (มาตรฐาน US/UK/ศูนย์พิษวิทยารามาธิบดี = 100 kg)
    pub const NAC_MAX_WEIGHT_CAP_KG: f64 = 100.0;
    /// ความเข้มข้นมาตรฐานของยาฉีด NAC ตั้งต้น (`20% w/v = 200 mg/mL`)
    pub const NAC_STOCK_CONC_MG_PER_ML: f64 = 200.0;

    /// ผลการประเมินความเสี่ยงพิษต่อตับจากเส้นกราฟ **Rumack-Matthew Nomogram**
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct RumackMatthewResult {
        pub hours_post_ingestion: f64,
        pub measured_conc_mcg_ml: f64,
        pub treatment_threshold_mcg_ml: f64,
        pub probable_toxicity_line_mcg_ml: f64,
        pub nac_indicated: bool,
        pub clinical_guidance: &'static str,
    }

    /// ประเมิน **Rumack-Matthew Nomogram** สำหรับการกิน Paracetamol เกินขนาดแบบครั้งเดียว
    pub fn evaluate_rumack_matthew(
        hours_post_ingestion: f64,
        measured_paracetamol_mcg_ml: f64,
    ) -> Result<RumackMatthewResult, EmergencyError> {
        let t = check_positive("hours_post_ingestion", hours_post_ingestion)?;
        if !(4.0..=24.0).contains(&t) {
            return Err(EmergencyError::OutOfRange {
                field: "hours_post_ingestion (Rumack-Matthew valid only 4–24 hr post-ingestion)",
                value: t,
                min: 4.0,
                max: 24.0,
            });
        }
        let conc = check_positive("measured_paracetamol_mcg_ml", measured_paracetamol_mcg_ml)?;

        let decay = 2.0_f64.powf(-(t - 4.0) / 4.0);
        let treatment_line = 150.0 * decay;
        let probable_line = 200.0 * decay;
        let indicated = conc >= treatment_line;

        let guidance = if conc >= probable_line {
            "ความเสี่ยงพิษต่อตับสูง (Probable Hepatotoxicity): ต้องเริ่มให้ IV NAC ทันที! ตรวจติดตาม AST/ALT, INR, Cr และระดับ Paracetamol ก่อนจบคอร์ส"
        } else if indicated {
            "ระดับยาอยู่เหนือเส้น Treatment Line (150-line): มีข้อบ่งชี้ต้องเริ่มให้ IV NAC ทันที (ให้ผลดีที่สุดเมื่อเริ่มภายใน 8 ชม. หลังกินยา)"
        } else {
            "ระดับยาอยู่ใต้เส้น Treatment Line: ความเสี่ยงพิษต่อตับต่ำมาก (หากมั่นใจเวลาที่กินยาแน่นอนและไม่ใช่การกินซ้ำหลายมื้อ/Extended-Release)"
        };

        Ok(RumackMatthewResult {
            hours_post_ingestion: t,
            measured_conc_mcg_ml: conc,
            treatment_threshold_mcg_ml: treatment_line,
            probable_toxicity_line_mcg_ml: probable_line,
            nac_indicated: indicated,
            clinical_guidance: guidance,
        })
    }

    /// รูปแบบโปรโตคอลการให้ IV N-Acetylcysteine
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum NacProtocolType {
        ThreeBagPrescott,
        TwoBagSnap,
    }

    /// รายละเอียดการผสมและอัตราปั๊มของ NAC แต่ละถุง
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct NacBagPlan {
        pub bag_number: u8,
        pub phase_label: &'static str,
        pub dose_mg: f64,
        pub nac_20pct_volume_ml: f64,
        pub diluent_volume_ml: f64,
        pub total_volume_ml: f64,
        pub duration_hours: f64,
        pub pump_rate_ml_per_hr: f64,
    }

    /// แผนการให้ยา IV N-Acetylcysteine ครบทั้งคอร์ส
    #[derive(Debug, Clone, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct NacRegimenPlan {
        pub protocol: NacProtocolType,
        pub actual_weight_kg: f64,
        pub dosing_weight_kg: f64,
        pub was_weight_capped: bool,
        pub total_course_dose_mg: f64,
        pub total_duration_hours: f64,
        pub bags: Vec<NacBagPlan>,
        pub clinical_guidance: &'static str,
    }

    fn build_bag(
        bag_number: u8,
        phase_label: &'static str,
        dose_mg: f64,
        diluent_volume_ml: f64,
        duration_hours: f64,
    ) -> NacBagPlan {
        let nac_vol = dose_mg / NAC_STOCK_CONC_MG_PER_ML;
        let total_vol = diluent_volume_ml + nac_vol;
        let pump_rate = total_vol / duration_hours;
        NacBagPlan {
            bag_number,
            phase_label,
            dose_mg,
            nac_20pct_volume_ml: nac_vol,
            diluent_volume_ml,
            total_volume_ml: total_vol,
            duration_hours,
            pump_rate_ml_per_hr: pump_rate,
        }
    }

    /// คำนวณแผนการผสมและอัตราหยด **IV N-Acetylcysteine (NAC)** (รองรับทั้ง **3-Bag Prescott** และ **2-Bag SNAP**)
    pub fn plan_nac_iv_protocol(
        actual_weight_kg: f64,
        protocol: NacProtocolType,
    ) -> Result<NacRegimenPlan, EmergencyError> {
        let w = check_positive("actual_weight_kg", actual_weight_kg)?;
        let was_capped = w > NAC_MAX_WEIGHT_CAP_KG;
        let dosing_w = w.min(NAC_MAX_WEIGHT_CAP_KG);

        let (v1, v2, v3) = if w < 20.0 {
            (3.0 * w, 7.0 * w, 14.0 * w)
        } else if w <= 40.0 {
            (100.0, 250.0, 500.0)
        } else {
            (200.0, 500.0, 1000.0)
        };

        let (bags, total_hr, guidance) = match protocol {
            NacProtocolType::ThreeBagPrescott => {
                let b1 = build_bag(1, "Bag 1 (150 mg/kg over 1 hr)", 150.0 * dosing_w, v1, 1.0);
                let b2 = build_bag(2, "Bag 2 (50 mg/kg over 4 hr)", 50.0 * dosing_w, v2, 4.0);
                let b3 = build_bag(3, "Bag 3 (100 mg/kg over 16 hr)", 100.0 * dosing_w, v3, 16.0);
                (
                    vec![b1, b2, b3],
                    21.0,
                    "3-Bag Prescott (21 ชม.): ผสมใน D5W (หรือ D5N/2, NSS) เฝ้าระวังปฏิกิริยา Anaphylactoid (ผื่น/คัน/หลอดลมตีบ) ในช่วง Bag 1 และตรวจ AST/ALT, INR, Paracetamol ซ้ำก่อนจบ Bag 3",
                )
            }
            NacProtocolType::TwoBagSnap => {
                let b1 = build_bag(1, "Bag 1 (200 mg/kg over 4 hr)", 200.0 * dosing_w, v2, 4.0);
                let b2 = build_bag(2, "Bag 2 (100 mg/kg over 16 hr)", 100.0 * dosing_w, v3, 16.0);
                (
                    vec![b1, b2],
                    20.0,
                    "2-Bag SNAP (20 ชม.): ผสมใน D5W (หรือ NSS) ลดอัตราเกิด Anaphylactoid และความผิดพลาดจากการผสมยา ตรวจ AST/ALT, INR, Paracetamol ซ้ำก่อนจบ Bag 2 (ต่อ Bag 2 ซ้ำได้หากตับยังอักเสบหรือยังมีระดับยา)",
                )
            }
        };

        Ok(NacRegimenPlan {
            protocol,
            actual_weight_kg: w,
            dosing_weight_kg: dosing_w,
            was_weight_capped: was_capped,
            total_course_dose_mg: 300.0 * dosing_w,
            total_duration_hours: total_hr,
            bags,
            clinical_guidance: guidance,
        })
    }
}

// ============================================================================
// 3. ACUTE HYPERKALEMIA EMERGENCY PROTOCOL (CALCIUM + RI/D50W)
// ============================================================================
pub mod hyperkalemia {
    use super::{check_positive, EmergencyError};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum HyperkalemiaSeverity {
        Mild,
        Moderate,
        SevereEmergency,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct HyperkalemiaPlan {
        pub severity: HyperkalemiaSeverity,
        pub calcium_gluconate_indicated: bool,
        pub calcium_gluconate_10pct_ml: f64,
        pub regular_insulin_units: f64,
        pub reduced_insulin_for_renal_risk: bool,
        pub dextrose_50pct_volume_ml: f64,
        pub dextrose_grams: f64,
        pub clinical_guidance: &'static str,
    }

    pub fn plan_hyperkalemia_emergency(
        serum_k_meq_l: f64,
        blood_glucose_mg_dl: f64,
        has_ekg_changes: bool,
        crcl_ml_min: Option<f64>,
    ) -> Result<HyperkalemiaPlan, EmergencyError> {
        let k = check_positive("serum_k_meq_l", serum_k_meq_l)?;
        let bg = check_positive("blood_glucose_mg_dl", blood_glucose_mg_dl)?;

        let severity = if has_ekg_changes || k >= 6.5 {
            HyperkalemiaSeverity::SevereEmergency
        } else if k >= 6.0 {
            HyperkalemiaSeverity::Moderate
        } else {
            HyperkalemiaSeverity::Mild
        };

        let needs_ca = has_ekg_changes || k >= 6.5;
        let ca_ml = if needs_ca { 10.0 } else { 0.0 };

        let renal_hypo_risk = crcl_ml_min.is_some_and(|c| c < 30.0);
        let ri_units = if renal_hypo_risk { 5.0 } else { 10.0 };

        let (d50_ml, d_grams) = if bg >= 250.0 {
            (0.0, 0.0)
        } else if bg < 100.0 {
            (100.0, 50.0)
        } else {
            (50.0, 25.0)
        };

        let guidance = if needs_ca && renal_hypo_risk {
            "ภาวะฉุกเฉิน! 1) ให้ 10% Calcium Gluconate 10 mL (1 g) IV ช้าๆ 2–5 นาทีใต้ EKG Monitor 2) ลด RI เหลือ 5 units IV (ไตเสื่อมเสี่ยงน้ำตาลตกช้า) + D50W ตาม DTX 3) พิจารณา Salbutamol 10–20 mg NB, ขับ K (Kalimate/Furosemide) และเตรียม Hemodialysis ด่วน 4) เจาะ DTX ทุก 30–60 นาที นาน 4–6 ชม."
        } else if needs_ca {
            "ภาวะฉุกเฉิน! 1) ให้ 10% Calcium Gluconate 10 mL (1 g) IV ช้าๆ 2–5 นาทีใต้ EKG Monitor 2) ให้ RI + D50W (ออกฤทธิ์ใน 15–30 นาที ลด K ได้ 0.5–1.2 mEq/L) 3) พิจารณา Salbutamol 10–20 mg NB และยากำจัดโพแทสเซียมออกจากร่างกาย 4) เจาะ DTX ทุก 30–60 นาที นาน 4–6 ชม."
        } else if bg >= 250.0 {
            "DTX >= 250 mg/dL: สามารถให้ Regular Insulin โดยไม่ต้องเติม D50W ได้ แต่ต้องเจาะติดตาม DTX ทุก 1 ชม. นาน 4–6 ชม. และพิจารณา Salbutamol NB / K-binder ร่วม"
        } else {
            "ให้ Regular Insulin + D50W เพื่อดึง K⁺ เข้าเซลล์ ร่วมกับยากำจัด K⁺ (เช่น Kalimate, Furosemide) และเจาะติดตาม DTX ทุก 30–60 นาที นาน 4–6 ชม. รวมถึงเจาะ Serum K⁺ ซ้ำใน 1–2 ชม."
        };

        Ok(HyperkalemiaPlan {
            severity,
            calcium_gluconate_indicated: needs_ca,
            calcium_gluconate_10pct_ml: ca_ml,
            regular_insulin_units: ri_units,
            reduced_insulin_for_renal_risk: renal_hypo_risk,
            dextrose_50pct_volume_ml: d50_ml,
            dextrose_grams: d_grams,
            clinical_guidance: guidance,
        })
    }
}

// ============================================================================
// 4. DKA / HHS INSULIN & ELECTROLYTE PROTOCOL (ADA 2024)
// ============================================================================
pub mod dka {
    use super::{check_positive, EmergencyError};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum DkaPotassiumAction {
        HoldInsulinAndReplacePotassium,
        StartInsulinWithPotassiumInFluids,
        StartInsulinWithoutPotassium,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct DkaProtocolPlan {
        pub potassium_action: DkaPotassiumAction,
        pub insulin_allowed: bool,
        pub initial_bolus_units: f64,
        pub infusion_rate_units_per_hr: f64,
        pub pump_rate_ml_per_hr_at_1u_ml: f64,
        pub add_dextrose_to_iv_fluid: bool,
        pub reduced_rate_when_bg_low_units_per_hr: f64,
        pub clinical_guidance: &'static str,
    }

    pub fn plan_dka_hhs_insulin(
        weight_kg: f64,
        serum_k_meq_l: f64,
        blood_glucose_mg_dl: f64,
        use_initial_bolus: bool,
        is_hhs: bool,
    ) -> Result<DkaProtocolPlan, EmergencyError> {
        let w = check_positive("weight_kg", weight_kg)?;
        let k = check_positive("serum_k_meq_l", serum_k_meq_l)?;
        let bg = check_positive("blood_glucose_mg_dl", blood_glucose_mg_dl)?;

        let dextrose_trigger = if is_hhs { 300.0 } else { 250.0 };
        let needs_dextrose = bg <= dextrose_trigger;
        let reduced_rate = (0.05 * w * 10.0).round() / 10.0;

        if k < 3.3 {
            return Ok(DkaProtocolPlan {
                potassium_action: DkaPotassiumAction::HoldInsulinAndReplacePotassium,
                insulin_allowed: false,
                initial_bolus_units: 0.0,
                infusion_rate_units_per_hr: 0.0,
                pump_rate_ml_per_hr_at_1u_ml: 0.0,
                add_dextrose_to_iv_fluid: needs_dextrose,
                reduced_rate_when_bg_low_units_per_hr: reduced_rate,
                clinical_guidance: "อันตราย! Serum K⁺ < 3.3 mEq/L — ห้ามเริ่มหรือให้หยุด Insulin ทันที! (เสี่ยงหัวใจเต้นผิดจังหวะถึงชีวิต) ให้ทดแทน KCl 20–40 mEq/hr จนกว่า Serum K⁺ >= 3.3 mEq/L ก่อนเริ่ม Insulin",
            });
        }

        let k_action = if k <= 5.2 {
            DkaPotassiumAction::StartInsulinWithPotassiumInFluids
        } else {
            DkaPotassiumAction::StartInsulinWithoutPotassium
        };

        let (bolus_u, rate_u_hr) = if needs_dextrose {
            (0.0, reduced_rate)
        } else if use_initial_bolus {
            let b = (0.1 * w).round();
            let r = (0.1 * w * 10.0).round() / 10.0;
            (b, r)
        } else {
            let r = (0.14 * w * 10.0).round() / 10.0;
            (0.0, r)
        };

        let guidance = if needs_dextrose {
            "BG ลงถึงเกณฑ์แล้ว (<= 250 DKA / <= 300 HHS): เปลี่ยนสารน้ำเป็นกลุ่มที่มี Dextrose (เช่น D5N/2) และลด Insulin เหลือ ~0.05 U/kg/hr เพื่อประคอง BG 150–200 mg/dL จนกว่า Anion Gap ปิด (<= 12) และ HCO₃⁻ >= 15–18 mEq/L"
        } else if k_action == DkaPotassiumAction::StartInsulinWithPotassiumInFluids {
            "เริ่ม Regular Insulin IV (1 U/mL) พร้อมเติม KCl 20–30 mEq ต่อสารน้ำทุก 1 ลิตร (เป้า K⁺ 4–5 mEq/L) ติดตาม DTX ทุก 1 ชม. (เป้าลด BG 50–75 mg/dL/hr) และ Electrolyte/VBG ทุก 2–4 ชม."
        } else {
            "K⁺ > 5.2 mEq/L: เริ่ม Regular Insulin IV โดยยังไม่ต้องเติม KCl ในสารน้ำ ตรวจ Serum K⁺ ซ้ำทุก 2 ชม. และเริ่มเติม KCl ทันทีเมื่อ K⁺ <= 5.2 mEq/L"
        };

        Ok(DkaProtocolPlan {
            potassium_action: k_action,
            insulin_allowed: true,
            initial_bolus_units: bolus_u,
            infusion_rate_units_per_hr: rate_u_hr,
            pump_rate_ml_per_hr_at_1u_ml: rate_u_hr,
            add_dextrose_to_iv_fluid: needs_dextrose,
            reduced_rate_when_bg_low_units_per_hr: reduced_rate,
            clinical_guidance: guidance,
        })
    }
}

// ============================================================================
// 5. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use dka::{plan_dka_hhs_insulin, DkaPotassiumAction, DkaProtocolPlan};
pub use hyperkalemia::{plan_hyperkalemia_emergency, HyperkalemiaPlan, HyperkalemiaSeverity};
pub use nac::{
    evaluate_rumack_matthew, plan_nac_iv_protocol, NacBagPlan, NacProtocolType, NacRegimenPlan,
    RumackMatthewResult, NAC_MAX_WEIGHT_CAP_KG,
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
    fn test_rumack_matthew_nomogram() {
        let at_4h = evaluate_rumack_matthew(4.0, 160.0).unwrap();
        assert_approx(at_4h.treatment_threshold_mcg_ml, 150.0, 1e-6);
        assert!(at_4h.nac_indicated);

        let at_8h_safe = evaluate_rumack_matthew(8.0, 60.0).unwrap();
        assert_approx(at_8h_safe.treatment_threshold_mcg_ml, 75.0, 1e-6);
        assert!(!at_8h_safe.nac_indicated);

        let at_12h = evaluate_rumack_matthew(12.0, 40.0).unwrap();
        assert_approx(at_12h.treatment_threshold_mcg_ml, 37.5, 1e-6);
        assert!(at_12h.nac_indicated);

        assert!(evaluate_rumack_matthew(2.0, 200.0).is_err());
        assert!(evaluate_rumack_matthew(26.0, 10.0).is_err());
    }

    #[test]
    fn test_nac_3bag_prescott_and_2bag_snap() {
        let p3 = plan_nac_iv_protocol(70.0, NacProtocolType::ThreeBagPrescott).unwrap();
        assert!(!p3.was_weight_capped);
        assert_eq!(p3.bags.len(), 3);
        assert_approx(p3.total_course_dose_mg, 21_000.0, 1e-6);
        assert_approx(p3.bags[0].dose_mg, 10_500.0, 1e-6);
        assert_approx(p3.bags[0].pump_rate_ml_per_hr, 252.5, 1e-6);
        assert_approx(p3.bags[1].pump_rate_ml_per_hr, 129.375, 0.01);
        assert_approx(p3.bags[2].pump_rate_ml_per_hr, 64.6875, 0.01);

        let p2 = plan_nac_iv_protocol(120.0, NacProtocolType::TwoBagSnap).unwrap();
        assert!(p2.was_weight_capped);
        assert_approx(p2.dosing_weight_kg, 100.0, 1e-6);
        assert_eq!(p2.bags.len(), 2);
        assert_approx(p2.bags[0].dose_mg, 20_000.0, 1e-6);
        assert_approx(p2.bags[1].dose_mg, 10_000.0, 1e-6);

        let ped = plan_nac_iv_protocol(10.0, NacProtocolType::ThreeBagPrescott).unwrap();
        assert_approx(ped.bags[0].diluent_volume_ml, 30.0, 1e-6);
        assert_approx(ped.bags[1].diluent_volume_ml, 70.0, 1e-6);
        assert_approx(ped.bags[2].diluent_volume_ml, 140.0, 1e-6);
    }

    #[test]
    fn test_hyperkalemia_emergency_guardrails() {
        let esrd = plan_hyperkalemia_emergency(6.8, 140.0, true, Some(15.0)).unwrap();
        assert_eq!(esrd.severity, HyperkalemiaSeverity::SevereEmergency);
        assert!(esrd.calcium_gluconate_indicated);
        assert_approx(esrd.calcium_gluconate_10pct_ml, 10.0, 1e-6);
        assert_approx(esrd.regular_insulin_units, 5.0, 1e-6);
        assert!(esrd.reduced_insulin_for_renal_risk);
        assert_approx(esrd.dextrose_50pct_volume_ml, 50.0, 1e-6);

        let hyper_bg = plan_hyperkalemia_emergency(6.1, 280.0, false, Some(80.0)).unwrap();
        assert!(!hyper_bg.calcium_gluconate_indicated);
        assert_approx(hyper_bg.regular_insulin_units, 10.0, 1e-6);
        assert_approx(hyper_bg.dextrose_50pct_volume_ml, 0.0, 1e-6);
    }

    #[test]
    fn test_dka_hhs_potassium_gate_and_dextrose_trigger() {
        let hold = plan_dka_hhs_insulin(70.0, 3.0, 420.0, true, false).unwrap();
        assert_eq!(
            hold.potassium_action,
            DkaPotassiumAction::HoldInsulinAndReplacePotassium
        );
        assert!(!hold.insulin_allowed);
        assert_approx(hold.infusion_rate_units_per_hr, 0.0, 1e-6);

        let active = plan_dka_hhs_insulin(70.0, 4.2, 400.0, true, false).unwrap();
        assert!(active.insulin_allowed);
        assert_eq!(
            active.potassium_action,
            DkaPotassiumAction::StartInsulinWithPotassiumInFluids
        );
        assert_approx(active.initial_bolus_units, 7.0, 1e-6);
        assert_approx(active.infusion_rate_units_per_hr, 7.0, 1e-6);
        assert!(!active.add_dextrose_to_iv_fluid);

        let low_bg = plan_dka_hhs_insulin(70.0, 4.5, 220.0, true, false).unwrap();
        assert!(low_bg.add_dextrose_to_iv_fluid);
        assert_approx(low_bg.infusion_rate_units_per_hr, 3.5, 1e-6);
    }
}
