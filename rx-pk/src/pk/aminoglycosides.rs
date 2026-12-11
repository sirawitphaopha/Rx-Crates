use crate::error::ClinicalError;
use crate::organ::renal::WeightUsed;
use crate::patient::Patient;
use crate::units::{Concentration, Dose, Hours};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Aminoglycoside {
    Gentamicin,
    Tobramycin,
    Amikacin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HartfordInterval {
    Every24h,
    Every36h,
    Every48h,
    StopAndMonitorLevels,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExtendedIntervalPlan {
    pub drug: Aminoglycoside,
    pub dose: Dose,
    pub initial_interval: HartfordInterval,
    pub dosing_weight: WeightUsed,
}

pub fn hartford_initial_dosing(
    patient: &Patient,
    drug: Aminoglycoside,
    crcl_ml_min: f64,
) -> Result<ExtendedIntervalPlan, ClinicalError> {
    if !crcl_ml_min.is_finite() || crcl_ml_min <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "crcl_ml_min",
            value: crcl_ml_min,
        });
    }

    let initial_interval = if crcl_ml_min >= 60.0 {
        HartfordInterval::Every24h
    } else if crcl_ml_min >= 40.0 {
        HartfordInterval::Every36h
    } else if crcl_ml_min >= 20.0 {
        HartfordInterval::Every48h
    } else {
        return Err(ClinicalError::InvalidPkInput {
            reason: "CrCl < 20 mL/min ไม่เหมาะสำหรับ Extended-Interval (Hartford Nomogram) ควรพิจารณา Traditional Dosing",
        });
    };

    let ibw = patient.ibw()?;
    let tbw = patient.actual_weight;
    let dosing_weight = if tbw.as_kg() < ibw.as_kg() {
        WeightUsed::Actual(tbw)
    } else if tbw.as_kg() >= ibw.as_kg() * 1.20 {
        WeightUsed::Adjusted(patient.abw()?)
    } else {
        WeightUsed::Ideal(ibw)
    };

    let (mg_per_kg, round_step) = match drug {
        Aminoglycoside::Gentamicin | Aminoglycoside::Tobramycin => (7.0, 10.0),
        Aminoglycoside::Amikacin => (15.0, 50.0),
    };

    let raw_mg = dosing_weight.mass().as_kg() * mg_per_kg;
    let rounded_mg = (raw_mg / round_step).round() * round_step;

    Ok(ExtendedIntervalPlan {
        drug,
        dose: Dose::from_mg(rounded_mg)?,
        initial_interval,
        dosing_weight,
    })
}

pub fn evaluate_hartford_nomogram(
    drug: Aminoglycoside,
    level: Concentration,
    hours_post_start: Hours,
) -> Result<HartfordInterval, ClinicalError> {
    let t = hours_post_start.as_hours();
    if !(6.0..=14.0).contains(&t) {
        return Err(ClinicalError::OutOfRange {
            field: "hours_post_start (Hartford Nomogram requires 6–14 hr)",
            value: t,
            min: 6.0,
            max: 14.0,
        });
    }

    let normalized_conc = match drug {
        Aminoglycoside::Gentamicin | Aminoglycoside::Tobramycin => level.as_mg_l(),
        Aminoglycoside::Amikacin => level.as_mg_l() / 2.0,
    };

    let limit_24h = 7.0 - 0.75 * (t - 6.0);
    let limit_36h = 10.5 - 1.0625 * (t - 6.0);
    let limit_48h = 13.0 - 1.25 * (t - 6.0);

    let interval = if normalized_conc < limit_24h {
        HartfordInterval::Every24h
    } else if normalized_conc < limit_36h {
        HartfordInterval::Every36h
    } else if normalized_conc < limit_48h {
        HartfordInterval::Every48h
    } else {
        HartfordInterval::StopAndMonitorLevels
    };

    Ok(interval)
}
