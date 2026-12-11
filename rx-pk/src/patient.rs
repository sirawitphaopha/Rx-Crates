use crate::error::ClinicalError;
use crate::units::{Age, Height, Mass, Sex};

const MIN_ADULT_IBW_HEIGHT_INCHES: f64 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BsaFormula {
    Mosteller,
    DuBois,
    Haycock,
    GehanGeorge,
    Boyd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IbwFormula {
    Devine,
    Robinson,
    Miller,
    Hamwi,
    TraubPediatric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LbwFormula {
    Janmahasatian,
    Boer,
    James,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DosingWeightMethod {
    Actual,
    Ideal(IbwFormula),
    Adjusted { ibw_formula: IbwFormula, factor: f64 },
    Lean(LbwFormula),
    AutoClinical {
        obesity_ratio: f64,
        abw_factor: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Patient {
    pub age: Age,
    pub sex: Sex,
    pub actual_weight: Mass,
    pub height: Height,
}

impl Patient {
    #[must_use]
    pub fn new(age: Age, sex: Sex, actual_weight: Mass, height: Height) -> Self {
        Self {
            age,
            sex,
            actual_weight,
            height,
        }
    }

    #[must_use]
    pub fn bmi(&self) -> f64 {
        let h_m = self.height.as_m();
        self.actual_weight.as_kg() / (h_m * h_m)
    }

    pub fn ibw(&self) -> Result<Mass, ClinicalError> {
        self.ibw_with(IbwFormula::Devine)
    }

    pub fn ibw_with(&self, formula: IbwFormula) -> Result<Mass, ClinicalError> {
        if formula == IbwFormula::TraubPediatric {
            let h_cm = self.height.as_cm();
            let ibw_kg = (h_cm * h_cm * 1.65) / 1000.0;
            return Mass::from_kg(ibw_kg);
        }

        let inches = self.height.as_inches();
        if inches < MIN_ADULT_IBW_HEIGHT_INCHES {
            return Err(ClinicalError::HeightBelowStandard {
                height_cm: self.height.as_cm(),
                min_cm: MIN_ADULT_IBW_HEIGHT_INCHES * 2.54,
            });
        }

        let over_60 = inches - MIN_ADULT_IBW_HEIGHT_INCHES;
        let (base, slope) = match (formula, self.sex) {
            (IbwFormula::Devine, Sex::Male) => (50.0, 2.3),
            (IbwFormula::Devine, Sex::Female) => (45.5, 2.3),
            (IbwFormula::Robinson, Sex::Male) => (52.0, 1.9),
            (IbwFormula::Robinson, Sex::Female) => (49.0, 1.7),
            (IbwFormula::Miller, Sex::Male) => (56.2, 1.41),
            (IbwFormula::Miller, Sex::Female) => (53.1, 1.36),
            (IbwFormula::Hamwi, Sex::Male) => (48.0, 2.7),
            (IbwFormula::Hamwi, Sex::Female) => (45.5, 2.2),
            (IbwFormula::TraubPediatric, _) => unreachable!(),
        };

        Mass::from_kg(base + slope * over_60)
    }

    pub fn abw(&self) -> Result<Mass, ClinicalError> {
        self.abw_with_factor(0.4)
    }

    pub fn abw_with_factor(&self, factor: f64) -> Result<Mass, ClinicalError> {
        self.abw_with_formula(IbwFormula::Devine, factor)
    }

    pub fn abw_with_formula(
        &self,
        ibw_formula: IbwFormula,
        factor: f64,
    ) -> Result<Mass, ClinicalError> {
        if !factor.is_finite() || factor <= 0.0 || factor > 2.0 {
            return Err(ClinicalError::OutOfRange {
                field: "abw_factor",
                value: factor,
                min: 0.01,
                max: 2.0,
            });
        }

        let ibw_kg = self.ibw_with(ibw_formula)?.as_kg();
        let tbw_kg = self.actual_weight.as_kg();
        let abw_kg = ibw_kg + factor * (tbw_kg - ibw_kg);
        Mass::from_kg(abw_kg)
    }

    #[must_use]
    pub fn lbw(&self) -> Mass {
        self.lbw_with(LbwFormula::Janmahasatian)
            .unwrap_or(self.actual_weight)
    }

    pub fn lbw_with(&self, formula: LbwFormula) -> Result<Mass, ClinicalError> {
        let w = self.actual_weight.as_kg();
        let h_cm = self.height.as_cm();
        let bmi = self.bmi();

        let lbw_kg = match (formula, self.sex) {
            (LbwFormula::Janmahasatian, Sex::Male) => (9270.0 * w) / (6680.0 + (216.0 * bmi)),
            (LbwFormula::Janmahasatian, Sex::Female) => (9270.0 * w) / (8780.0 + (244.0 * bmi)),
            (LbwFormula::Boer, Sex::Male) => (0.407 * w) + (0.267 * h_cm) - 19.2,
            (LbwFormula::Boer, Sex::Female) => (0.252 * w) + (0.473 * h_cm) - 48.3,
            (LbwFormula::James, Sex::Male) => (1.10 * w) - 128.0 * (w / h_cm).powi(2),
            (LbwFormula::James, Sex::Female) => (1.07 * w) - 148.0 * (w / h_cm).powi(2),
        };

        Mass::from_kg(lbw_kg)
    }

    pub fn dosing_weight(&self, method: DosingWeightMethod) -> Result<Mass, ClinicalError> {
        match method {
            DosingWeightMethod::Actual => Ok(self.actual_weight),
            DosingWeightMethod::Ideal(f) => self.ibw_with(f),
            DosingWeightMethod::Adjusted {
                ibw_formula,
                factor,
            } => self.abw_with_formula(ibw_formula, factor),
            DosingWeightMethod::Lean(f) => self.lbw_with(f),
            DosingWeightMethod::AutoClinical {
                obesity_ratio,
                abw_factor,
            } => {
                let ibw = self.ibw()?;
                let tbw = self.actual_weight;
                if tbw.as_kg() < ibw.as_kg() {
                    Ok(tbw)
                } else if tbw.as_kg() > ibw.as_kg() * obesity_ratio {
                    self.abw_with_factor(abw_factor)
                } else {
                    Ok(ibw)
                }
            }
        }
    }

    #[must_use]
    pub fn bsa(&self, formula: BsaFormula) -> f64 {
        let w = self.actual_weight.as_kg();
        let h_cm = self.height.as_cm();
        match formula {
            BsaFormula::Mosteller => ((h_cm * w) / 3600.0).sqrt(),
            BsaFormula::DuBois => 0.007_184 * w.powf(0.425) * h_cm.powf(0.725),
            BsaFormula::Haycock => 0.024_265 * w.powf(0.5378) * h_cm.powf(0.3964),
            BsaFormula::GehanGeorge => 0.0235 * w.powf(0.51456) * h_cm.powf(0.42246),
            BsaFormula::Boyd => {
                let w_g = w * 1000.0;
                let exp = 0.7285 - (0.0188 * w_g.log10());
                0.000_320_7 * h_cm.powf(0.3) * w_g.powf(exp)
            }
        }
    }

    #[must_use]
    pub fn bsa_mosteller(&self) -> f64 {
        self.bsa(BsaFormula::Mosteller)
    }

    #[must_use]
    pub fn bsa_dubois(&self) -> f64 {
        self.bsa(BsaFormula::DuBois)
    }
}
