use crate::error::ClinicalError;
use crate::patient::{BsaFormula, Patient};
use crate::units::{Mass, SerumCreatinine, SerumCystatinC, Sex};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WeightUsed {
    Actual(Mass),
    Ideal(Mass),
    Adjusted(Mass),
}

impl WeightUsed {
    #[must_use]
    pub fn mass(self) -> Mass {
        match self {
            Self::Actual(m) | Self::Ideal(m) | Self::Adjusted(m) => m,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CockcroftGaultOptions {
    pub obesity_ratio_threshold: f64,
    pub abw_factor: f64,
    pub round_elderly_scr_to: Option<SerumCreatinine>,
}

impl Default for CockcroftGaultOptions {
    fn default() -> Self {
        Self {
            obesity_ratio_threshold: 1.20,
            abw_factor: 0.4,
            round_elderly_scr_to: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CrClResult {
    pub crcl_ml_min: f64,
    pub weight_used: WeightUsed,
    pub scr_used: SerumCreatinine,
}

pub fn cockcroft_gault(
    patient: &Patient,
    scr: SerumCreatinine,
    options: &CockcroftGaultOptions,
) -> Result<CrClResult, ClinicalError> {
    let ibw = patient.ibw()?;
    let tbw = patient.actual_weight;

    let weight_used = if tbw.as_kg() < ibw.as_kg() {
        WeightUsed::Actual(tbw)
    } else if tbw.as_kg() > ibw.as_kg() * options.obesity_ratio_threshold {
        let abw = patient.abw_with_factor(options.abw_factor)?;
        WeightUsed::Adjusted(abw)
    } else {
        WeightUsed::Ideal(ibw)
    };

    let scr_used = match options.round_elderly_scr_to {
        Some(min_scr)
            if patient.age.as_years() >= 65.0 && scr.as_mg_dl() < min_scr.as_mg_dl() =>
        {
            min_scr
        }
        _ => scr,
    };

    let sex_factor = match patient.sex {
        Sex::Male => 1.0,
        Sex::Female => 0.85,
    };

    let crcl = ((140.0 - patient.age.as_years()) * weight_used.mass().as_kg() * sex_factor)
        / (72.0 * scr_used.as_mg_dl());

    Ok(CrClResult {
        crcl_ml_min: crcl,
        weight_used,
        scr_used,
    })
}

pub fn ckd_epi_2021(patient: &Patient, scr: SerumCreatinine) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    if age < 18.0 {
        return Err(ClinicalError::OutOfRange {
            field: "age_years (CKD-EPI 2021 requires adult >= 18y)",
            value: age,
            min: 18.0,
            max: 130.0,
        });
    }

    let (kappa, alpha, sex_multiplier) = match patient.sex {
        Sex::Female => (0.7, -0.241, 1.012),
        Sex::Male => (0.9, -0.302, 1.0),
    };

    let scr_val = scr.as_mg_dl();
    let ratio = scr_val / kappa;

    let egfr = 142.0
        * ratio.min(1.0).powf(alpha)
        * ratio.max(1.0).powf(-1.200)
        * 0.9938_f64.powf(age)
        * sex_multiplier;

    Ok(egfr)
}

pub fn ckd_epi_cystatin_c_2012(
    patient: &Patient,
    scys: SerumCystatinC,
) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    if age < 18.0 {
        return Err(ClinicalError::OutOfRange {
            field: "age_years (CKD-EPI Cystatin C 2012 requires adult >= 18y)",
            value: age,
            min: 18.0,
            max: 130.0,
        });
    }

    let sex_multiplier = match patient.sex {
        Sex::Female => 0.932,
        Sex::Male => 1.0,
    };

    let ratio = scys.as_mg_l() / 0.8;

    let egfr = 133.0
        * ratio.min(1.0).powf(-0.499)
        * ratio.max(1.0).powf(-1.328)
        * 0.996_f64.powf(age)
        * sex_multiplier;

    Ok(egfr)
}

pub fn ckd_epi_cr_cysc_2021(
    patient: &Patient,
    scr: SerumCreatinine,
    scys: SerumCystatinC,
) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    if age < 18.0 {
        return Err(ClinicalError::OutOfRange {
            field: "age_years (CKD-EPI 2021 Cr-CysC requires adult >= 18y)",
            value: age,
            min: 18.0,
            max: 130.0,
        });
    }

    let (kappa, alpha, sex_multiplier) = match patient.sex {
        Sex::Female => (0.7, -0.219, 0.963),
        Sex::Male => (0.9, -0.144, 1.0),
    };

    let scr_ratio = scr.as_mg_dl() / kappa;
    let cys_ratio = scys.as_mg_l() / 0.8;

    let egfr = 135.0
        * scr_ratio.min(1.0).powf(alpha)
        * scr_ratio.max(1.0).powf(-0.544)
        * cys_ratio.min(1.0).powf(-0.323)
        * cys_ratio.max(1.0).powf(-0.778)
        * 0.9961_f64.powf(age)
        * sex_multiplier;

    Ok(egfr)
}

pub fn deindex_egfr(
    indexed_egfr_ml_min_173m2: f64,
    patient: &Patient,
    bsa_formula: BsaFormula,
) -> Result<f64, ClinicalError> {
    if !indexed_egfr_ml_min_173m2.is_finite() || indexed_egfr_ml_min_173m2 <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "indexed_egfr_ml_min_173m2",
            value: indexed_egfr_ml_min_173m2,
        });
    }
    let bsa = patient.bsa(bsa_formula);
    Ok(indexed_egfr_ml_min_173m2 * (bsa / 1.73))
}

pub fn bedside_schwartz_2009(
    patient: &Patient,
    scr: SerumCreatinine,
) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    if !(1.0..=18.0).contains(&age) {
        return Err(ClinicalError::OutOfRange {
            field: "age_years (Bedside Schwartz requires 1–18y)",
            value: age,
            min: 1.0,
            max: 18.0,
        });
    }

    Ok((0.413 * patient.height.as_cm()) / scr.as_mg_dl())
}

pub fn mdrd_4_variable(
    patient: &Patient,
    scr: SerumCreatinine,
    is_black: bool,
) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    if age < 18.0 {
        return Err(ClinicalError::OutOfRange {
            field: "age_years (MDRD requires adult >= 18y)",
            value: age,
            min: 18.0,
            max: 130.0,
        });
    }

    let sex_factor = match patient.sex {
        Sex::Female => 0.742,
        Sex::Male => 1.0,
    };
    let race_factor = if is_black { 1.212 } else { 1.0 };

    let egfr = 175.0
        * scr.as_mg_dl().powf(-1.154)
        * age.powf(-0.203)
        * sex_factor
        * race_factor;

    Ok(egfr)
}

pub fn salazar_corcoran(
    patient: &Patient,
    scr: SerumCreatinine,
) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    let w = patient.actual_weight.as_kg();
    let h_m_sq = patient.height.as_m().powi(2);
    let scr_val = scr.as_mg_dl();

    let crcl = match patient.sex {
        Sex::Male => ((137.0 - age) * (0.285 * w + 12.1 * h_m_sq)) / (51.0 * scr_val),
        Sex::Female => ((146.0 - age) * (0.287 * w + 9.74 * h_m_sq)) / (60.0 * scr_val),
    };

    if crcl <= 0.0 {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ค่า CrCl ที่คำนวณได้จาก Salazar-Corcoran น้อยกว่าหรือเท่ากับ 0",
        });
    }

    Ok(crcl)
}

pub fn jelliffe_1973(
    patient: &Patient,
    scr: SerumCreatinine,
) -> Result<f64, ClinicalError> {
    let age = patient.age.as_years();
    if age < 20.0 {
        return Err(ClinicalError::OutOfRange {
            field: "age_years (Jelliffe 1973 requires age >= 20y)",
            value: age,
            min: 20.0,
            max: 130.0,
        });
    }

    let sex_factor = match patient.sex {
        Sex::Male => 1.0,
        Sex::Female => 0.9,
    };

    let crcl = ((98.0 - 0.8 * (age - 20.0)) / scr.as_mg_dl()) * sex_factor;
    if crcl <= 0.0 {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ค่า CrCl ที่คำนวณได้จาก Jelliffe น้อยกว่าหรือเท่ากับ 0",
        });
    }

    Ok(crcl)
}
