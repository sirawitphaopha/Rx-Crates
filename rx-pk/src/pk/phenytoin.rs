use crate::error::ClinicalError;
use crate::patient::Patient;
use crate::units::{Albumin, Concentration, Dose};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PhenytoinForm {
    Sodium,
    FreeAcid,
}

impl PhenytoinForm {
    #[must_use]
    pub fn salt_factor(self) -> f64 {
        match self {
            Self::Sodium => 0.92,
            Self::FreeAcid => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CorrectedPhenytoin {
    pub corrected_level: Concentration,
    pub albumin_factor_used: f64,
}

pub fn winter_tozer_corrected_level(
    measured_total: Concentration,
    albumin: Albumin,
    crcl_ml_min: f64,
    is_dialysis: bool,
) -> Result<CorrectedPhenytoin, ClinicalError> {
    if !crcl_ml_min.is_finite() || crcl_ml_min < 0.0 {
        return Err(ClinicalError::OutOfRange {
            field: "crcl_ml_min",
            value: crcl_ml_min,
            min: 0.0,
            max: 300.0,
        });
    }

    let alb_factor = if is_dialysis || crcl_ml_min < 10.0 {
        0.1
    } else {
        0.2
    };

    let denominator = (alb_factor * albumin.as_g_dl()) + 0.1;
    let corrected_val = measured_total.as_mg_l() / denominator;

    Ok(CorrectedPhenytoin {
        corrected_level: Concentration::from_mg_l(corrected_val)?,
        albumin_factor_used: alb_factor,
    })
}

pub fn phenytoin_loading_dose(
    patient: &Patient,
    target_conc: Concentration,
    current_conc: Option<Concentration>,
    form: PhenytoinForm,
) -> Result<Dose, ClinicalError> {
    let current = current_conc.map_or(0.0, Concentration::as_mg_l);
    let target = target_conc.as_mg_l();
    if target <= current {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ระดับยาเป้าหมายต้องสูงกว่าระดับยาปัจจุบัน",
        });
    }

    let ibw = patient.ibw()?;
    let dosing_weight_kg = if patient.actual_weight.as_kg() > ibw.as_kg() * 1.20 {
        patient.abw_with_factor(1.33)?.as_kg()
    } else {
        patient.actual_weight.as_kg()
    };

    let vd_l = 0.7 * dosing_weight_kg;
    let ld_mg = ((target - current) * vd_l) / form.salt_factor();
    Dose::from_mg(ld_mg)
}

pub fn michaelis_menten_maintenance_dose(
    vmax_mg_per_day: f64,
    km_mg_l: f64,
    target_css: Concentration,
    form: PhenytoinForm,
    bioavailability: f64,
) -> Result<Dose, ClinicalError> {
    if !vmax_mg_per_day.is_finite() || vmax_mg_per_day <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "vmax_mg_per_day",
            value: vmax_mg_per_day,
        });
    }
    if !km_mg_l.is_finite() || km_mg_l <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "km_mg_l",
            value: km_mg_l,
        });
    }
    if !bioavailability.is_finite() || bioavailability <= 0.0 || bioavailability > 1.0 {
        return Err(ClinicalError::OutOfRange {
            field: "bioavailability",
            value: bioavailability,
            min: 0.01,
            max: 1.0,
        });
    }

    let css = target_css.as_mg_l();
    let daily_dose_mg =
        (vmax_mg_per_day * css) / ((km_mg_l + css) * form.salt_factor() * bioavailability);
    Dose::from_mg(daily_dose_mg)
}
