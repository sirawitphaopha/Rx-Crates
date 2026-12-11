use super::{check_non_negative, check_positive, SpecialtyTdmError};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CarbamazepineTdmPlan {
    pub current_daily_dose_mg: f64,
    pub current_trough_mg_l: f64,
    pub exact_new_daily_dose_mg: f64,
    pub practical_new_daily_dose_mg: f64,
    pub auto_induction_not_steady_warning: bool,
    pub toxicity_alert: bool,
    pub clinical_guidance: &'static str,
}

pub fn adjust_carbamazepine(
    current_daily_dose_mg: f64,
    current_trough_mg_l: f64,
    target_trough_mg_l: f64,
    days_on_current_dose: u16,
) -> Result<CarbamazepineTdmPlan, SpecialtyTdmError> {
    let curr_dose = check_positive("current_daily_dose_mg", current_daily_dose_mg)?;
    let curr_lvl = check_positive("current_trough_mg_l", current_trough_mg_l)?;
    let targ_lvl = check_positive("target_trough_mg_l", target_trough_mg_l)?;

    if !(4.0..=12.0).contains(&targ_lvl) {
        return Err(SpecialtyTdmError::OutOfRange {
            field: "target_trough_mg_l (Carbamazepine therapeutic range 4–12 mg/L)",
            value: targ_lvl,
            min: 4.0,
            max: 12.0,
        });
    }

    let auto_ind = days_on_current_dose < 21;
    let tox = curr_lvl > 12.0;
    let exact_new = curr_dose * (targ_lvl / curr_lvl);
    let practical = ((exact_new / 100.0).round() * 100.0).max(100.0);

    let guidance = if tox {
        "เตือน Carbamazepine Toxicity (> 12 mg/L)! ประเมินอาการเดินเซ (Ataxia), เห็นภาพซ้อน (Diplopia), ตากระตุก (Nystagmus), ง่วงซึม และตรวจ Serum Na⁺ (SIADH) พิจารณาหยุดยาชั่วคราวแล้วลดขนาดยา"
    } else if auto_ind {
        "เตือน Auto-Induction! ผู้ป่วยเพิ่งเริ่ม/ปรับขนาดยาไม่ถึง 21 วัน — Carbamazepine กระตุ้นเอนไซม์ CYP3A4 ทำลายตัวเอง ระดับยาปัจจุบันอาจลดลงได้อีกในสัปดาห์ที่ 3–4 ควรรอครบ 3–4 สัปดาห์ก่อนปรับขนาดยาจากระดับยา (เว้นแต่มีอาการพิษ)"
    } else if (4.0..=12.0).contains(&curr_lvl) {
        "ระดับ Carbamazepine อยู่ในช่วงการรักษา (4–12 mg/L) ประเมินการคุมชักและติดตาม Na⁺, CBC, LFT ตามรอบ (คัดกรอง HLA-B*15:02 ก่อนเริ่มยาครั้งแรก)"
    } else {
        "ปรับขนาดยา Carbamazepine (ปัดทวีคูณ 100 mg; สูงสุดทั่วไป 1,200–1,600 mg/day) และเจาะระดับยา Trough ซ้ำหลังปรับยา 2–4 สัปดาห์"
    };

    Ok(CarbamazepineTdmPlan {
        current_daily_dose_mg: curr_dose,
        current_trough_mg_l: curr_lvl,
        exact_new_daily_dose_mg: exact_new,
        practical_new_daily_dose_mg: practical,
        auto_induction_not_steady_warning: auto_ind,
        toxicity_alert: tox,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PhenobarbitalLoadingPlan {
    pub estimated_vd_l: f64,
    pub exact_loading_dose_mg: f64,
    pub practical_loading_dose_mg: f64,
    pub min_safe_infusion_minutes: f64,
    pub clinical_guidance: &'static str,
}

pub fn phenobarbital_loading_dose(
    weight_kg: f64,
    target_conc_mg_l: f64,
    current_conc_mg_l: f64,
) -> Result<PhenobarbitalLoadingPlan, SpecialtyTdmError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let target = check_positive("target_conc_mg_l", target_conc_mg_l)?;
    let current = check_non_negative("current_conc_mg_l", current_conc_mg_l)?;

    if target > 40.0 {
        return Err(SpecialtyTdmError::OutOfRange {
            field: "target_conc_mg_l (Phenobarbital therapeutic ceiling <= 40 mg/L)",
            value: target,
            min: 10.0,
            max: 40.0,
        });
    }
    if target <= current {
        return Err(SpecialtyTdmError::InvalidClinicalCondition {
            reason: "ระดับยาเป้าหมายต้องสูงกว่าระดับยาปัจจุบันในเลือด",
        });
    }

    let vd_l = 0.7 * w;
    let exact_ld = (target - current) * vd_l;
    let practical_ld = ((exact_ld / 50.0).round() * 50.0).max(50.0);
    let min_mins = practical_ld / 60.0;

    Ok(PhenobarbitalLoadingPlan {
        estimated_vd_l: vd_l,
        exact_loading_dose_mg: exact_ld,
        practical_loading_dose_mg: practical_ld,
        min_safe_infusion_minutes: min_mins,
        clinical_guidance: "Phenobarbital IV Loading: ห้ามหยดเร็วเกิน 60 mg/min (เสี่ยงกดการหายใจและความดันตก — เตรียมอุปกรณ์ช่วยหายใจ) หมายเหตุ: ค่าครึ่งชีวิตยาวมาก (50–140 ชม.) ต้องรอ >= 14–21 วันจึงจะถึง Steady State หลังปรับ Maintenance Dose",
    })
}
