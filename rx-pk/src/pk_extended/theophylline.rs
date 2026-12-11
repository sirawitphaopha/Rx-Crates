use super::{check_non_negative, check_positive, ExtendedPkError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TheophyllineSalt {
    Theophylline,
    Aminophylline,
}

impl TheophyllineSalt {
    #[must_use]
    pub fn salt_factor(self) -> f64 {
        match self {
            Self::Theophylline => 1.0,
            Self::Aminophylline => 0.80,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TheophyllinePatientProfile {
    HealthyNonSmokerAdult,
    SmokerAdult,
    ElderlyNonSmoker,
    HeartFailureOrCorPulmonale,
    LiverCirrhosis,
}

impl TheophyllinePatientProfile {
    #[must_use]
    pub fn theophylline_mg_per_kg_hr(self) -> f64 {
        match self {
            Self::HealthyNonSmokerAdult => 0.4,
            Self::SmokerAdult => 0.7,
            Self::ElderlyNonSmoker => 0.3,
            Self::HeartFailureOrCorPulmonale | Self::LiverCirrhosis => 0.2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TheophyllineIvPlan {
    pub salt: TheophyllineSalt,
    pub estimated_vd_l: f64,
    pub loading_dose_mg: f64,
    pub maintenance_rate_mg_per_hr: f64,
    pub maintenance_mg_per_kg_hr: f64,
    pub clinical_guidance: &'static str,
}

pub fn plan_theophylline_iv(
    salt: TheophyllineSalt,
    profile: TheophyllinePatientProfile,
    dosing_weight_kg: f64,
    target_conc_mg_l: f64,
    current_conc_mg_l: f64,
) -> Result<TheophyllineIvPlan, ExtendedPkError> {
    let w = check_positive("dosing_weight_kg", dosing_weight_kg)?;
    let target = check_positive("target_conc_mg_l", target_conc_mg_l)?;
    let current = check_non_negative("current_conc_mg_l", current_conc_mg_l)?;

    if target > 20.0 {
        return Err(ExtendedPkError::OutOfRange {
            field: "target_conc_mg_l (Theophylline therapeutic ceiling <= 20 mg/L)",
            value: target,
            min: 1.0,
            max: 20.0,
        });
    }
    if target <= current {
        return Err(ExtendedPkError::InvalidClinicalCondition {
            reason: "ระดับยาเป้าหมายต้องสูงกว่าระดับยาปัจจุบันในเลือดเพื่อคำนวณ Loading Dose",
        });
    }

    let s = salt.salt_factor();
    let vd_l = 0.5 * w;
    let ld_mg = ((target - current) * vd_l) / s;

    let theo_maint_mk_hr = profile.theophylline_mg_per_kg_hr();
    let salt_maint_mk_hr = theo_maint_mk_hr / s;
    let salt_maint_mg_hr = salt_maint_mk_hr * w;

    let guidance = match profile {
        TheophyllinePatientProfile::HeartFailureOrCorPulmonale
        | TheophyllinePatientProfile::LiverCirrhosis => {
            "กลุ่มเสี่ยงพิษสูง (CHF/ตับแข็ง): ลด Maintenance ลงอย่างมาก หยด Loading ช้าๆ 20–30 นาที (<= 25 mg/min) และเจาะระดับยาในเลือดที่ 12–24 ชม. (เป้า 8–15 mg/L)"
        }
        _ => {
            "หยด Loading Dose ช้าๆ นาน 20–30 นาที (ห้ามเร็วเกิน 25 mg/min เสี่ยงหัวใจเต้นผิดจังหวะ/ชัก) และเจาะติดตามระดับ Theophylline ที่ 12–24 ชม. หลังเริ่ม Maintenance"
        }
    };

    Ok(TheophyllineIvPlan {
        salt,
        estimated_vd_l: vd_l,
        loading_dose_mg: ld_mg,
        maintenance_rate_mg_per_hr: salt_maint_mg_hr,
        maintenance_mg_per_kg_hr: salt_maint_mk_hr,
        clinical_guidance: guidance,
    })
}
