use crate::error::ClinicalError;
use crate::patient::Patient;
use crate::units::{Concentration, Dose, Hours};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VancomycinRegimen {
    pub dose: Dose,
    pub infusion_duration: Hours,
    pub interval: Hours,
}

impl VancomycinRegimen {
    pub fn new(
        dose: Dose,
        infusion_duration: Hours,
        interval: Hours,
    ) -> Result<Self, ClinicalError> {
        if infusion_duration.as_hours() >= interval.as_hours() {
            return Err(ClinicalError::InvalidPkInput {
                reason: "ระยะเวลาหยดยา (t_inf) ต้องน้อยกว่าช่วงห่างระหว่างมื้อยา (τ)",
            });
        }
        Ok(Self {
            dose,
            infusion_duration,
            interval,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SteadyStateTwoPointLevels {
    pub peak_conc: Concentration,
    pub time_to_peak_from_start: Hours,
    pub trough_conc: Concentration,
    pub time_to_trough_from_start: Hours,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VancomycinPkProfile {
    pub ke_per_hr: f64,
    pub half_life_hr: f64,
    pub vd_l: f64,
    pub vd_l_per_kg: f64,
    pub clearance_l_per_hr: f64,
    pub extrapolated_cmax: Concentration,
    pub extrapolated_cmin: Concentration,
    pub auc_tau: f64,
    pub auc_24: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SimulatedRegimenOutcome {
    pub regimen: VancomycinRegimen,
    pub predicted_cmax: Concentration,
    pub predicted_cmin: Concentration,
    pub predicted_auc_24: f64,
    pub auc24_to_mic_ratio: f64,
}

pub fn analyze_steady_state_two_point(
    patient: &Patient,
    regimen: &VancomycinRegimen,
    levels: &SteadyStateTwoPointLevels,
) -> Result<VancomycinPkProfile, ClinicalError> {
    let t_inf = regimen.infusion_duration.as_hours();
    let tau = regimen.interval.as_hours();
    let t1 = levels.time_to_peak_from_start.as_hours();
    let t2 = levels.time_to_trough_from_start.as_hours();
    let c1 = levels.peak_conc.as_mg_l();
    let c2 = levels.trough_conc.as_mg_l();

    if t1 <= t_inf {
        return Err(ClinicalError::InvalidPkInput {
            reason: "เวลาที่เจาะ Peak ต้องอยู่หลังสิ้นสุดการหยดยา (t1 > t_inf)",
        });
    }
    if t2 <= t1 {
        return Err(ClinicalError::InvalidPkInput {
            reason: "เวลาที่เจาะ Trough ต้องอยู่หลังเวลาที่เจาะ Peak (t2 > t1)",
        });
    }
    if t2 > tau {
        return Err(ClinicalError::InvalidPkInput {
            reason: "เวลาที่เจาะ Trough ต้องไม่เกินช่วงห่างระหว่างมื้อยา (t2 <= τ)",
        });
    }
    if c1 <= c2 {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ระดับยา Peak ต้องสูงกว่าระดับยา Trough (C1 > C2)",
        });
    }

    let dt = t2 - t1;
    let ke = (c1 / c2).ln() / dt;
    let half_life = std::f64::consts::LN_2 / ke;

    let cmax_val = c1 / (-ke * (t1 - t_inf)).exp();
    let cmin_val = c2 * (-ke * (tau - t2)).exp();

    let dose_mg = regimen.dose.as_mg();
    let infusion_rate = dose_mg / t_inf;
    let exp_inf = (-ke * t_inf).exp();
    let denominator = ke * (cmax_val - cmin_val * exp_inf);

    if denominator <= 0.0 || !denominator.is_finite() {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ไม่สามารถคำนวณค่า Vd ได้จากข้อมูลระดับยาที่ระบุ",
        });
    }

    let vd_l = (infusion_rate * (1.0 - exp_inf)) / denominator;
    let clearance_l_per_hr = ke * vd_l;

    let auc_infusion = ((cmax_val + cmin_val) * t_inf) / 2.0;
    let auc_elimination = (cmax_val - cmin_val) / ke;
    let auc_tau = auc_infusion + auc_elimination;
    let auc_24 = auc_tau * (24.0 / tau);

    Ok(VancomycinPkProfile {
        ke_per_hr: ke,
        half_life_hr: half_life,
        vd_l,
        vd_l_per_kg: vd_l / patient.actual_weight.as_kg(),
        clearance_l_per_hr,
        extrapolated_cmax: Concentration::from_mg_l(cmax_val)?,
        extrapolated_cmin: Concentration::from_mg_l(cmin_val)?,
        auc_tau,
        auc_24,
    })
}

pub fn simulate_steady_state_regimen(
    profile: &VancomycinPkProfile,
    new_regimen: &VancomycinRegimen,
    mic_mg_l: f64,
) -> Result<SimulatedRegimenOutcome, ClinicalError> {
    if !mic_mg_l.is_finite() || mic_mg_l <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "mic_mg_l",
            value: mic_mg_l,
        });
    }

    let ke = profile.ke_per_hr;
    let vd = profile.vd_l;
    let dose_mg = new_regimen.dose.as_mg();
    let t_inf = new_regimen.infusion_duration.as_hours();
    let tau = new_regimen.interval.as_hours();

    let infusion_rate = dose_mg / t_inf;
    let exp_inf = (-ke * t_inf).exp();
    let exp_tau = (-ke * tau).exp();
    let exp_elim = (-ke * (tau - t_inf)).exp();

    let cmax_pred = (infusion_rate / (ke * vd)) * ((1.0 - exp_inf) / (1.0 - exp_tau));
    let cmin_pred = cmax_pred * exp_elim;

    let daily_dose_mg = dose_mg * (24.0 / tau);
    let auc_24_pred = daily_dose_mg / profile.clearance_l_per_hr;

    Ok(SimulatedRegimenOutcome {
        regimen: *new_regimen,
        predicted_cmax: Concentration::from_mg_l(cmax_pred)?,
        predicted_cmin: Concentration::from_mg_l(cmin_pred)?,
        predicted_auc_24: auc_24_pred,
        auc24_to_mic_ratio: auc_24_pred / mic_mg_l,
    })
}

pub fn empirical_loading_dose(
    patient: &Patient,
    mg_per_kg: f64,
) -> Result<Dose, ClinicalError> {
    if !mg_per_kg.is_finite() || mg_per_kg < 15.0 || mg_per_kg > 35.0 {
        return Err(ClinicalError::OutOfRange {
            field: "loading_dose_mg_per_kg",
            value: mg_per_kg,
            min: 15.0,
            max: 35.0,
        });
    }

    let raw_mg = patient.actual_weight.as_kg() * mg_per_kg;
    let rounded_250 = (raw_mg / 250.0).round() * 250.0;
    let capped_mg = rounded_250.clamp(500.0, 3000.0);
    Dose::from_mg(capped_mg)
}
