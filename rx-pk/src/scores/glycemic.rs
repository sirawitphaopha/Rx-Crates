use super::{check_positive, ScoreError};

const MG_DL_PER_MMOL_L_GLUCOSE: f64 = 18.0182;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GlycemicEquivalence {
    pub hba1c_ngsp_percent: f64,
    pub hba1c_ifcc_mmol_mol: f64,
    pub eag_mg_dl: f64,
    pub eag_mmol_l: f64,
    pub fructosamine_umol_l: f64,
}

fn build_from_a1c(a1c_pct: f64) -> Result<GlycemicEquivalence, ScoreError> {
    if !a1c_pct.is_finite() || !(3.0..=25.0).contains(&a1c_pct) {
        return Err(ScoreError::OutOfRange {
            field: "hba1c_ngsp_percent",
            value: a1c_pct,
            min: 3.0,
            max: 25.0,
        });
    }
    let ifcc = 10.929 * (a1c_pct - 2.15);
    let eag_mg = (28.7 * a1c_pct) - 46.7;
    let eag_mmol = eag_mg / MG_DL_PER_MMOL_L_GLUCOSE;
    let fructo = (a1c_pct - 1.61) / 0.017;

    Ok(GlycemicEquivalence {
        hba1c_ngsp_percent: a1c_pct,
        hba1c_ifcc_mmol_mol: ifcc,
        eag_mg_dl: eag_mg,
        eag_mmol_l: eag_mmol,
        fructosamine_umol_l: fructo,
    })
}

pub fn from_hba1c_percent(hba1c_percent: f64) -> Result<GlycemicEquivalence, ScoreError> {
    build_from_a1c(hba1c_percent)
}

pub fn from_hba1c_ifcc_mmol_mol(ifcc_mmol_mol: f64) -> Result<GlycemicEquivalence, ScoreError> {
    let valid = check_positive("hba1c_ifcc_mmol_mol", ifcc_mmol_mol)?;
    let a1c_pct = (valid / 10.929) + 2.15;
    build_from_a1c(a1c_pct)
}

pub fn from_average_glucose_mg_dl(eag_mg_dl: f64) -> Result<GlycemicEquivalence, ScoreError> {
    let valid = check_positive("eag_mg_dl", eag_mg_dl)?;
    let a1c_pct = (valid + 46.7) / 28.7;
    build_from_a1c(a1c_pct)
}

pub fn from_average_glucose_mmol_l(eag_mmol_l: f64) -> Result<GlycemicEquivalence, ScoreError> {
    let valid = check_positive("eag_mmol_l", eag_mmol_l)?;
    from_average_glucose_mg_dl(valid * MG_DL_PER_MMOL_L_GLUCOSE)
}

pub fn from_fructosamine_umol_l(
    fructosamine_umol_l: f64,
) -> Result<GlycemicEquivalence, ScoreError> {
    let valid = check_positive("fructosamine_umol_l", fructosamine_umol_l)?;
    let a1c_pct = (0.017 * valid) + 1.61;
    build_from_a1c(a1c_pct)
}
