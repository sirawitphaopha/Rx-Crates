use super::{check_non_negative, check_positive, HadExtError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InsulinPatientRiskProfile {
    Standard0_5UnitsKg,
    HighHypoglycemiaRisk0_3UnitsKg,
    InsulinResistant0_7UnitsKg,
}

impl InsulinPatientRiskProfile {
    #[must_use]
    pub fn initial_tdd_units_per_kg(self) -> f64 {
        match self {
            Self::Standard0_5UnitsKg => 0.5,
            Self::HighHypoglycemiaRisk0_3UnitsKg => 0.3,
            Self::InsulinResistant0_7UnitsKg => 0.7,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BasalBolusSplitRatio {
    FiftyFifty,
    FortyBasalSixtyBolus,
    SixtyBasalFortyBolus,
}

impl BasalBolusSplitRatio {
    #[must_use]
    pub fn ratios(self) -> (f64, f64) {
        match self {
            Self::FiftyFifty => (0.50, 0.50),
            Self::FortyBasalSixtyBolus => (0.40, 0.60),
            Self::SixtyBasalFortyBolus => (0.60, 0.40),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BasalInsulinType {
    OnceDailyLongActing,
    TwiceDailyIntermediateOrDetemir,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BasalBolusPlan {
    pub total_daily_dose_units: f64,
    pub basal_daily_units: f64,
    pub basal_per_injection_units: f64,
    pub basal_injections_per_day: u8,
    pub bolus_daily_units: f64,
    pub bolus_per_meal_units: f64,
    pub meals_per_day: u8,
    pub isf_mg_dl_per_unit: f64,
    pub hypoglycemia_rescue_note: &'static str,
    pub clinical_guidance: &'static str,
}

fn round_to_half_unit(units: f64) -> f64 {
    (units * 2.0).round() / 2.0
}

pub fn plan_initial_basal_bolus(
    weight_kg: f64,
    risk_profile: InsulinPatientRiskProfile,
    split_ratio: BasalBolusSplitRatio,
    basal_type: BasalInsulinType,
    meals_per_day: u8,
) -> Result<BasalBolusPlan, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;
    if meals_per_day == 0 || meals_per_day > 6 {
        return Err(HadExtError::OutOfRange {
            field: "meals_per_day (1–6)",
            value: f64::from(meals_per_day),
            min: 1.0,
            max: 6.0,
        });
    }

    let raw_tdd = w * risk_profile.initial_tdd_units_per_kg();
    let tdd = round_to_half_unit(raw_tdd).max(1.0);

    let (basal_pct, _bolus_pct) = split_ratio.ratios();
    let basal_day = round_to_half_unit(tdd * basal_pct);
    let bolus_day = round_to_half_unit((tdd - basal_day).max(0.0));

    let basal_inj_per_day: u8 = match basal_type {
        BasalInsulinType::OnceDailyLongActing => 1,
        BasalInsulinType::TwiceDailyIntermediateOrDetemir => 2,
    };
    let basal_per_inj = round_to_half_unit(basal_day / f64::from(basal_inj_per_day));
    let bolus_per_meal = round_to_half_unit(bolus_day / f64::from(meals_per_day));
    let isf = 1800.0 / tdd;

    let guidance = if risk_profile == InsulinPatientRiskProfile::HighHypoglycemiaRisk0_3UnitsKg {
        "High Hypoglycemia Risk (0.3 U/kg/day): เริ่มขนาดระมัดระวังในผู้สูงอายุ/ไตเสื่อม/กินได้น้อย และให้ Prandial Bolus เฉพาะมื้อที่ผู้ป่วยรับประทานอาหารได้จริง (เจาะ DTX ก่อนมื้ออาหารและก่อนนอน)"
    } else {
        "Basal-Bolus Regimen: ฉีด Basal ตามเวลาเดิมทุกวัน และฉีด Prandial Bolus (Rapid/Short-acting) ก่อนอาหาร 0–15 นาที (หากผู้ป่วยกินอาหารไม่แน่นอนสามารถให้หลังมื้ออาหารทันทีได้)"
    };

    Ok(BasalBolusPlan {
        total_daily_dose_units: tdd,
        basal_daily_units: basal_day,
        basal_per_injection_units: basal_per_inj,
        basal_injections_per_day: basal_inj_per_day,
        bolus_daily_units: bolus_day,
        bolus_per_meal_units: bolus_per_meal,
        meals_per_day,
        isf_mg_dl_per_unit: isf,
        hypoglycemia_rescue_note: "Hypoglycemia Protocol (BG < 70 mg/dL): ให้ Glucose 15–20 g (เช่น น้ำส้ม/น้ำเชื่อม หรือ 50% Glucose 20–40 mL IV หากซึม/NPO) ตรวจ DTX ซ้ำใน 15 นาทีและทบทวนลดขนาด Insulin",
        clinical_guidance: guidance,
    })
}

pub fn convert_iv_drip_to_basal_bolus(
    last_24h_iv_units: f64,
    de_escalation_factor: f64,
    split_ratio: BasalBolusSplitRatio,
    basal_type: BasalInsulinType,
    meals_per_day: u8,
) -> Result<BasalBolusPlan, HadExtError> {
    let iv_24h = check_positive("last_24h_iv_units", last_24h_iv_units)?;
    if !de_escalation_factor.is_finite()
        || !(0.30..=1.0).contains(&de_escalation_factor)
    {
        return Err(HadExtError::OutOfRange {
            field: "de_escalation_factor (typical 0.60–0.80)",
            value: de_escalation_factor,
            min: 0.30,
            max: 1.0,
        });
    }
    if meals_per_day == 0 || meals_per_day > 6 {
        return Err(HadExtError::OutOfRange {
            field: "meals_per_day (1–6)",
            value: f64::from(meals_per_day),
            min: 1.0,
            max: 6.0,
        });
    }

    let tdd = round_to_half_unit(iv_24h * de_escalation_factor).max(1.0);
    let (basal_pct, _bolus_pct) = split_ratio.ratios();
    let basal_day = round_to_half_unit(tdd * basal_pct);
    let bolus_day = round_to_half_unit((tdd - basal_day).max(0.0));

    let basal_inj_per_day: u8 = match basal_type {
        BasalInsulinType::OnceDailyLongActing => 1,
        BasalInsulinType::TwiceDailyIntermediateOrDetemir => 2,
    };
    let basal_per_inj = round_to_half_unit(basal_day / f64::from(basal_inj_per_day));
    let bolus_per_meal = round_to_half_unit(bolus_day / f64::from(meals_per_day));
    let isf = 1800.0 / tdd;

    Ok(BasalBolusPlan {
        total_daily_dose_units: tdd,
        basal_daily_units: basal_day,
        basal_per_injection_units: basal_per_inj,
        basal_injections_per_day: basal_inj_per_day,
        bolus_daily_units: bolus_day,
        bolus_per_meal_units: bolus_per_meal,
        meals_per_day,
        isf_mg_dl_per_unit: isf,
        hypoglycemia_rescue_note: "Hypoglycemia Protocol (BG < 70 mg/dL): ให้ Glucose 15–20 g (หรือ 50% Glucose 20–40 mL IV หากซึม) เจาะ DTX ซ้ำใน 15 นาทีและทบทวนลดขนาด Insulin",
        clinical_guidance: "IV-to-SC Transition: ฉีด Basal Insulin ก่อนหยุด IV Insulin Drip อย่างน้อย 1–2 ชม. (สำหรับ Glargine/Detemir) หรือ 2–3 ชม. (สำหรับ NPH) เพื่อรักษาระดับอินซูลินต่อเนื่องและป้องกัน Rebound DKA/Hyperglycemia",
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CorrectionDoseResult {
    pub current_bg_mg_dl: f64,
    pub target_bg_mg_dl: f64,
    pub isf_mg_dl_per_unit: f64,
    pub raw_correction_units: f64,
    pub recommended_correction_units: f64,
}

pub fn calculate_correction_dose(
    current_bg_mg_dl: f64,
    target_bg_mg_dl: f64,
    isf_mg_dl_per_unit: f64,
) -> Result<CorrectionDoseResult, HadExtError> {
    let bg = check_non_negative("current_bg_mg_dl", current_bg_mg_dl)?;
    let target = check_positive("target_bg_mg_dl", target_bg_mg_dl)?;
    let isf = check_positive("isf_mg_dl_per_unit", isf_mg_dl_per_unit)?;

    let raw = if bg > target {
        (bg - target) / isf
    } else {
        0.0
    };
    let rec = round_to_half_unit(raw).max(0.0);

    Ok(CorrectionDoseResult {
        current_bg_mg_dl: bg,
        target_bg_mg_dl: target,
        isf_mg_dl_per_unit: isf,
        raw_correction_units: raw,
        recommended_correction_units: rec,
    })
}
