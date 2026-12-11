use super::{check_positive, ExtendedPkError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LithiumIndication {
    AcuteMania,
    Maintenance,
}

impl LithiumIndication {
    #[must_use]
    pub fn target_range_meq_l(self) -> (f64, f64) {
        match self {
            Self::AcuteMania => (0.8, 1.2),
            Self::Maintenance => (0.6, 0.8),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LithiumAdjustmentPlan {
    pub current_daily_dose_mg: f64,
    pub current_trough_meq_l: f64,
    pub target_trough_meq_l: f64,
    pub exact_new_daily_dose_mg: f64,
    pub practical_new_daily_dose_mg: f64,
    pub predicted_trough_meq_l: f64,
    pub toxicity_alert: bool,
    pub clinical_guidance: &'static str,
}

pub fn adjust_lithium_linear_pk(
    current_daily_dose_mg: f64,
    current_trough_meq_l: f64,
    target_trough_meq_l: f64,
    indication: LithiumIndication,
) -> Result<LithiumAdjustmentPlan, ExtendedPkError> {
    let curr_dose = check_positive("current_daily_dose_mg", current_daily_dose_mg)?;
    let curr_lvl = check_positive("current_trough_meq_l", current_trough_meq_l)?;
    let targ_lvl = check_positive("target_trough_meq_l", target_trough_meq_l)?;

    if targ_lvl > 1.2 {
        return Err(ExtendedPkError::OutOfRange {
            field: "target_trough_meq_l (Lithium safe target <= 1.2 mEq/L)",
            value: targ_lvl,
            min: 0.4,
            max: 1.2,
        });
    }

    let exact_new = curr_dose * (targ_lvl / curr_lvl);
    let practical_new = ((exact_new / 150.0).round() * 150.0).max(150.0);
    let pred_trough = curr_lvl * (practical_new / curr_dose);
    let toxicity = curr_lvl >= 1.5;

    let (min_t, max_t) = indication.target_range_meq_l();
    let guidance = if toxicity {
        "เตือนภาวะพิษจาก Lithium (ระดับยา >= 1.5 mEq/L)! หยุดยาทันที ตรวจการทำงานของไต/เกลือแร่ ประเมินอาการสั่น/เดินเซ/สับสน และพิจารณาสารน้ำหรือฟอกไตหากรุนแรง (>= 2.5–4.0 mEq/L)"
    } else if curr_lvl >= min_t && curr_lvl <= max_t {
        "ระดับยาปัจจุบันอยู่ในช่วงเป้าหมายแล้ว คงขนาดยาเดิมหรือปรับเพียงเล็กน้อยตามอาการทางคลินิก ระวังยาที่เพิ่มระดับ Lithium (NSAIDs, ACEi/ARB, Thiazides)"
    } else {
        "ปรับขนาดยาตามสัดส่วน Linear PK แล้วแนะนำเจาะระดับ Lithium ซ้ำในอีก 5–7 วัน (เจาะเวลา 12 ชม. หลังมื้อสุดท้าย) และคัดกรองปฏิกิริยาระหว่างยา (NSAIDs, Diuretics, ACEi/ARB)"
    };

    Ok(LithiumAdjustmentPlan {
        current_daily_dose_mg: curr_dose,
        current_trough_meq_l: curr_lvl,
        target_trough_meq_l: targ_lvl,
        exact_new_daily_dose_mg: exact_new,
        practical_new_daily_dose_mg: practical_new,
        predicted_trough_meq_l: pred_trough,
        toxicity_alert: toxicity,
        clinical_guidance: guidance,
    })
}
