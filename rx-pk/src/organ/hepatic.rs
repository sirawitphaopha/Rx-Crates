use crate::error::ClinicalError;
use crate::units::Albumin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ascites {
    None,
    MildModerate,
    Severe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Encephalopathy {
    None,
    Grade1To2,
    Grade3To4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ChildPughClass {
    A,
    B,
    C,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ChildPughInput {
    pub total_bilirubin_mg_dl: f64,
    pub albumin: Albumin,
    pub inr: f64,
    pub ascites: Ascites,
    pub encephalopathy: Encephalopathy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ChildPughResult {
    pub score: u8,
    pub class: ChildPughClass,
}

pub fn child_pugh(input: &ChildPughInput) -> Result<ChildPughResult, ClinicalError> {
    if !input.total_bilirubin_mg_dl.is_finite() || input.total_bilirubin_mg_dl <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "total_bilirubin_mg_dl",
            value: input.total_bilirubin_mg_dl,
        });
    }
    if !input.inr.is_finite() || input.inr <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "inr",
            value: input.inr,
        });
    }

    let bili_pts = if input.total_bilirubin_mg_dl < 2.0 {
        1
    } else if input.total_bilirubin_mg_dl <= 3.0 {
        2
    } else {
        3
    };

    let alb = input.albumin.as_g_dl();
    let alb_pts = if alb > 3.5 {
        1
    } else if alb >= 2.8 {
        2
    } else {
        3
    };

    let inr_pts = if input.inr < 1.7 {
        1
    } else if input.inr <= 2.3 {
        2
    } else {
        3
    };

    let ascites_pts = match input.ascites {
        Ascites::None => 1,
        Ascites::MildModerate => 2,
        Ascites::Severe => 3,
    };

    let enceph_pts = match input.encephalopathy {
        Encephalopathy::None => 1,
        Encephalopathy::Grade1To2 => 2,
        Encephalopathy::Grade3To4 => 3,
    };

    let score = bili_pts + alb_pts + inr_pts + ascites_pts + enceph_pts;
    let class = match score {
        5..=6 => ChildPughClass::A,
        7..=9 => ChildPughClass::B,
        _ => ChildPughClass::C,
    };

    Ok(ChildPughResult { score, class })
}
