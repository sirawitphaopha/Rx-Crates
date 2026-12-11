use super::{check_positive, SpecialtyTdmError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TransplantPhase {
    Early0To3Months,
    Intermediate3To12Months,
    MaintenanceOver12Months,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Cyp3a5Status {
    NonExpressorStar3Star3,
    ExpressorStar1Star3,
    ExpressorStar1Star1,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TacrolimusInitialPlan {
    pub cyp3a5: Cyp3a5Status,
    pub target_mg_per_kg_day: f64,
    pub raw_daily_dose_mg: f64,
    pub practical_daily_dose_mg: f64,
    pub practical_bid_dose_mg: f64,
    pub clinical_guidance: &'static str,
}

pub fn tacrolimus_initial_dosing(
    weight_kg: f64,
    cyp3a5: Cyp3a5Status,
) -> Result<TacrolimusInitialPlan, SpecialtyTdmError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let (mk_day, note) = match cyp3a5 {
        Cyp3a5Status::NonExpressorStar3Star3 => (
            0.10,
            "CYP3A5 *3/*3 (Non-expressor): เริ่มขนาดมาตรฐาน 0.10 mg/kg/day (แบ่ง BID) เจาะ C0 ครั้งแรกหลังเริ่มยา 2–3 วัน",
        ),
        Cyp3a5Status::ExpressorStar1Star3 => (
            0.15,
            "CYP3A5 *1/*3 (Expressor): เมแทบอลิซึมยาเร็วกว่าปกติ แนะนำเพิ่มขนาดเริ่มต้นเป็น 1.5x (~0.15 mg/kg/day แบ่ง BID, ไม่เกิน 0.3 mg/kg/day) และเจาะติดตาม C0 ใน 2–3 วัน",
        ),
        Cyp3a5Status::ExpressorStar1Star1 => (
            0.20,
            "CYP3A5 *1/*1 (Extensive Expressor): ขจัดยาเร็วมาก แนะนำเพิ่มขนาดเริ่มต้นเป็น 2x (~0.20 mg/kg/day แบ่ง BID, ไม่เกิน 0.3 mg/kg/day) และเจาะติดตาม C0 ใน 2–3 วัน",
        ),
    };

    let raw_daily = (w * mk_day).min(w * 0.30);
    let practical_daily = (raw_daily.round()).max(1.0);

    Ok(TacrolimusInitialPlan {
        cyp3a5,
        target_mg_per_kg_day: mk_day,
        raw_daily_dose_mg: raw_daily,
        practical_daily_dose_mg: practical_daily,
        practical_bid_dose_mg: practical_daily / 2.0,
        clinical_guidance: note,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TacrolimusAdjustmentPlan {
    pub phase: TransplantPhase,
    pub target_c0_range_ng_ml: (f64, f64),
    pub current_c0_ng_ml: f64,
    pub exact_new_daily_dose_mg: f64,
    pub practical_daily_dose_mg: f64,
    pub practical_bid_dose_mg: f64,
    pub toxicity_alert: bool,
    pub clinical_guidance: &'static str,
}

pub fn adjust_tacrolimus_c0(
    current_daily_dose_mg: f64,
    current_c0_ng_ml: f64,
    target_c0_ng_ml: f64,
    phase: TransplantPhase,
) -> Result<TacrolimusAdjustmentPlan, SpecialtyTdmError> {
    let curr_dose = check_positive("current_daily_dose_mg", current_daily_dose_mg)?;
    let curr_c0 = check_positive("current_c0_ng_ml", current_c0_ng_ml)?;
    let targ_c0 = check_positive("target_c0_ng_ml", target_c0_ng_ml)?;

    let range = match phase {
        TransplantPhase::Early0To3Months => (8.0, 12.0),
        TransplantPhase::Intermediate3To12Months => (6.0, 10.0),
        TransplantPhase::MaintenanceOver12Months => (4.0, 7.0),
    };

    let exact_new = curr_dose * (targ_c0 / curr_c0);
    let safe_bounded = exact_new.clamp(curr_dose * 0.50, curr_dose * 1.50);
    let practical_daily = ((safe_bounded * 2.0).round() / 2.0).max(0.5);
    let toxicity = curr_c0 > 15.0;

    let guidance = if toxicity {
        "เตือน Tacrolimus Toxicity (C0 > 15 ng/mL)! พิจารณาหยุดยา 1–2 มื้อ ตรวจ SCr/K⁺/Mg²⁺/BP คัดกรอง CYP3A4 inhibitors (เช่น Azoles, Clarithromycin, Paxlovid) และเจาะ C0 ซ้ำก่อนลดขนาดยา"
    } else if curr_c0 >= range.0 && curr_c0 <= range.1 {
        "ระดับ Tacrolimus C0 อยู่ในช่วงเป้าหมายแล้ว คงขนาดยาเดิม (ระวังค่า Hematocrit ต่ำมากอาจทำให้ Whole-blood C0 ดูต่ำกว่า Free drug จริง)"
    } else {
        "ปรับขนาดยาตามสัดส่วน (จำกัดการปรับไม่เกิน ±50% ต่อรอบ) แนะนำเจาะ C0 ซ้ำใน 3–5 วัน ตรวจสอบความสม่ำเสมอการกินยาและปฏิกิริยา CYP3A4/P-gp"
    };

    Ok(TacrolimusAdjustmentPlan {
        phase,
        target_c0_range_ng_ml: range,
        current_c0_ng_ml: curr_c0,
        exact_new_daily_dose_mg: exact_new,
        practical_daily_dose_mg: practical_daily,
        practical_bid_dose_mg: practical_daily / 2.0,
        toxicity_alert: toxicity,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CyclosporineSampleType {
    C0Trough,
    C2TwoHourPostDose,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CyclosporineAdjustmentPlan {
    pub sample_type: CyclosporineSampleType,
    pub target_range_ng_ml: (f64, f64),
    pub exact_new_daily_dose_mg: f64,
    pub practical_daily_dose_mg: f64,
    pub toxicity_alert: bool,
    pub clinical_guidance: &'static str,
}

pub fn adjust_cyclosporine(
    current_daily_dose_mg: f64,
    current_level_ng_ml: f64,
    target_level_ng_ml: f64,
    sample_type: CyclosporineSampleType,
    phase: TransplantPhase,
) -> Result<CyclosporineAdjustmentPlan, SpecialtyTdmError> {
    let curr_dose = check_positive("current_daily_dose_mg", current_daily_dose_mg)?;
    let curr_lvl = check_positive("current_level_ng_ml", current_level_ng_ml)?;
    let targ_lvl = check_positive("target_level_ng_ml", target_level_ng_ml)?;

    let (range, tox_limit) = match (sample_type, phase) {
        (CyclosporineSampleType::C0Trough, TransplantPhase::Early0To3Months) => {
            ((200.0, 300.0), 400.0)
        }
        (CyclosporineSampleType::C0Trough, TransplantPhase::Intermediate3To12Months) => {
            ((150.0, 250.0), 350.0)
        }
        (CyclosporineSampleType::C0Trough, TransplantPhase::MaintenanceOver12Months) => {
            ((100.0, 200.0), 300.0)
        }
        (CyclosporineSampleType::C2TwoHourPostDose, TransplantPhase::Early0To3Months) => {
            ((1_200.0, 1_700.0), 2_000.0)
        }
        (
            CyclosporineSampleType::C2TwoHourPostDose,
            TransplantPhase::Intermediate3To12Months,
        ) => ((800.0, 1_200.0), 1_500.0),
        (
            CyclosporineSampleType::C2TwoHourPostDose,
            TransplantPhase::MaintenanceOver12Months,
        ) => ((600.0, 800.0), 1_200.0),
    };

    let exact_new = curr_dose * (targ_lvl / curr_lvl);
    let bounded = exact_new.clamp(curr_dose * 0.50, curr_dose * 1.50);
    let practical = ((bounded / 25.0).round() * 25.0).max(25.0);
    let toxicity = curr_lvl > tox_limit;

    let guidance = if toxicity {
        "เตือน Cyclosporine ระดับสูงเป็นพิษ! เสี่ยง Nephrotoxicity, ความดันสูงและพิษต่อระบบประสาท — พิจารณาหยุด 1 มื้อ ตรวจสอบยาตีกันผ่าน CYP3A4 และลดขนาดยา"
    } else if curr_lvl >= range.0 && curr_lvl <= range.1 {
        "ระดับ Cyclosporine อยู่ในช่วงเป้าหมายแล้ว คงขนาดยาเดิมและติดตาม SCr, BP, Lipid ตามรอบ"
    } else {
        "ปรับขนาดยา Cyclosporine (ปัดทวีคูณ 25 mg) และเจาะติดตามระดับยาซ้ำใน 3–5 วัน (ห้ามสลับตำรับ Modified กับ Non-modified โดยไม่ติดตามระดับยา)"
    };

    Ok(CyclosporineAdjustmentPlan {
        sample_type,
        target_range_ng_ml: range,
        exact_new_daily_dose_mg: exact_new,
        practical_daily_dose_mg: practical,
        toxicity_alert: toxicity,
        clinical_guidance: guidance,
    })
}
