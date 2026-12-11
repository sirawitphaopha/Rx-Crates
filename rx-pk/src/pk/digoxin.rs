use crate::error::ClinicalError;
use crate::patient::Patient;
use crate::units::{Concentration, Dose};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DigoxinForm {
    Iv,
    LiquidFilledCapsule,
    Elixir,
    Tablet,
}

impl DigoxinForm {
    #[must_use]
    pub fn bioavailability(self) -> f64 {
        match self {
            Self::Iv => 1.0,
            Self::LiquidFilledCapsule => 0.9,
            Self::Elixir => 0.8,
            Self::Tablet => 0.7,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DigoxinPkEstimate {
    pub clearance_ml_min: f64,
    pub clearance_l_per_day: f64,
    pub vd_l: f64,
}

pub fn estimate_digoxin_pk(
    patient: &Patient,
    crcl_ml_min: f64,
    has_heart_failure: bool,
) -> Result<DigoxinPkEstimate, ClinicalError> {
    if !crcl_ml_min.is_finite() || crcl_ml_min < 0.0 {
        return Err(ClinicalError::OutOfRange {
            field: "crcl_ml_min",
            value: crcl_ml_min,
            min: 0.0,
            max: 300.0,
        });
    }

    let ibw = patient.ibw()?;
    let dosing_weight_kg = patient.actual_weight.as_kg().min(ibw.as_kg());

    let non_renal_cl = if has_heart_failure { 20.0 } else { 40.0 };
    let clearance_ml_min = (1.303 * crcl_ml_min) + non_renal_cl;
    let clearance_l_per_day = clearance_ml_min * 1.44;
    let vd_l = (3.8 * dosing_weight_kg) + (3.1 * crcl_ml_min);

    Ok(DigoxinPkEstimate {
        clearance_ml_min,
        clearance_l_per_day,
        vd_l,
    })
}

pub fn predict_digoxin_css(
    pk: &DigoxinPkEstimate,
    daily_dose: Dose,
    form: DigoxinForm,
) -> Result<Concentration, ClinicalError> {
    let css_ng_ml =
        (form.bioavailability() * daily_dose.as_mcg()) / pk.clearance_l_per_day;
    Concentration::from_ng_ml(css_ng_ml)
}

pub fn digoxin_loading_dose(
    pk: &DigoxinPkEstimate,
    target_css: Concentration,
    form: DigoxinForm,
) -> Result<Dose, ClinicalError> {
    let ld_mcg = (target_css.as_ng_ml() * pk.vd_l) / form.bioavailability();
    Dose::from_mcg(ld_mcg)
}
