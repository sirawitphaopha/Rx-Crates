use crate::error::ClinicalError;
use crate::units::Dose;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LiquidFormulation {
    pub strength_mg: f64,
    pub per_volume_ml: f64,
}

impl LiquidFormulation {
    pub fn new(strength_mg: f64, per_volume_ml: f64) -> Result<Self, ClinicalError> {
        if !strength_mg.is_finite() || strength_mg <= 0.0 {
            return Err(ClinicalError::NonPositiveValue {
                field: "strength_mg",
                value: strength_mg,
            });
        }
        if !per_volume_ml.is_finite() || per_volume_ml <= 0.0 {
            return Err(ClinicalError::NonPositiveValue {
                field: "per_volume_ml",
                value: per_volume_ml,
            });
        }
        Ok(Self {
            strength_mg,
            per_volume_ml,
        })
    }

    #[must_use]
    pub fn mg_per_ml(&self) -> f64 {
        self.strength_mg / self.per_volume_ml
    }

    #[must_use]
    pub fn volume_ml_for_dose(&self, dose: Dose) -> f64 {
        dose.as_mg() / self.mg_per_ml()
    }

    pub fn dose_for_volume_ml(&self, volume_ml: f64) -> Result<Dose, ClinicalError> {
        if !volume_ml.is_finite() || volume_ml <= 0.0 {
            return Err(ClinicalError::NonPositiveValue {
                field: "volume_ml",
                value: volume_ml,
            });
        }
        Dose::from_mg(volume_ml * self.mg_per_ml())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VolumeRoundingStrategy {
    Nearest0_1Ml,
    Nearest0_5Ml,
    Nearest1Ml,
    HalfTeaspoon,
    AutoPractical,
}

impl VolumeRoundingStrategy {
    #[must_use]
    pub fn step_ml(self) -> Option<f64> {
        match self {
            Self::Nearest0_1Ml => Some(0.1),
            Self::Nearest0_5Ml => Some(0.5),
            Self::Nearest1Ml => Some(1.0),
            Self::HalfTeaspoon => Some(2.5),
            Self::AutoPractical => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RoundedLiquidDose {
    pub exact_dose_mg: f64,
    pub exact_volume_ml: f64,
    pub recommended_volume_ml: f64,
    pub delivered_dose_mg: f64,
    pub teaspoons: f64,
    pub strategy_used: VolumeRoundingStrategy,
    pub within_safe_range: bool,
}

fn best_safe_multiple(
    exact_vol: f64,
    step: f64,
    formulation: &LiquidFormulation,
    min_safe_mg: f64,
    max_safe_mg: f64,
) -> Option<f64> {
    let lower = (exact_vol / step).floor() * step;
    let upper = (exact_vol / step).ceil() * step;

    [lower, upper]
        .into_iter()
        .filter(|&v| v > 0.0)
        .filter(|&v| {
            let mg = v * formulation.mg_per_ml();
            mg >= min_safe_mg - 1e-6 && mg <= max_safe_mg + 1e-6
        })
        .min_by(|a, b| (a - exact_vol).abs().total_cmp(&(b - exact_vol).abs()))
}

pub fn round_liquid_dose(
    formulation: &LiquidFormulation,
    target_dose_mg: f64,
    min_safe_mg: f64,
    max_safe_mg: f64,
    strategy: VolumeRoundingStrategy,
) -> Result<RoundedLiquidDose, ClinicalError> {
    if !target_dose_mg.is_finite() || target_dose_mg <= 0.0 {
        return Err(ClinicalError::NonPositiveValue {
            field: "target_dose_mg",
            value: target_dose_mg,
        });
    }
    if !min_safe_mg.is_finite()
        || !max_safe_mg.is_finite()
        || min_safe_mg <= 0.0
        || max_safe_mg < min_safe_mg
    {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ช่วงขนาดยาปลอดภัย (min_safe_mg..=max_safe_mg) ไม่ถูกต้อง",
        });
    }

    let exact_vol = target_dose_mg / formulation.mg_per_ml();

    let (rec_vol, used_strategy) = match strategy {
        VolumeRoundingStrategy::AutoPractical => {
            let priority: &[VolumeRoundingStrategy] = if exact_vol >= 2.5 {
                &[
                    VolumeRoundingStrategy::HalfTeaspoon,
                    VolumeRoundingStrategy::Nearest1Ml,
                    VolumeRoundingStrategy::Nearest0_5Ml,
                    VolumeRoundingStrategy::Nearest0_1Ml,
                ]
            } else {
                &[
                    VolumeRoundingStrategy::Nearest1Ml,
                    VolumeRoundingStrategy::Nearest0_5Ml,
                    VolumeRoundingStrategy::Nearest0_1Ml,
                ]
            };

            let mut chosen = None;
            for &strat in priority {
                if let Some(step) = strat.step_ml() {
                    if let Some(v) = best_safe_multiple(
                        exact_vol,
                        step,
                        formulation,
                        min_safe_mg,
                        max_safe_mg,
                    ) {
                        chosen = Some((v, strat));
                        break;
                    }
                }
            }

            chosen.unwrap_or_else(|| {
                let fallback = ((exact_vol * 10.0).round() / 10.0).max(0.1);
                (fallback, VolumeRoundingStrategy::Nearest0_1Ml)
            })
        }
        specific => {
            let step = specific.step_ml().unwrap_or(0.5);
            let v = best_safe_multiple(
                exact_vol,
                step,
                formulation,
                min_safe_mg,
                max_safe_mg,
            )
            .unwrap_or_else(|| ((exact_vol / step).round() * step).max(step));
            (v, specific)
        }
    };

    let rec_vol_clean = (rec_vol * 100.0).round() / 100.0;
    let delivered_mg = rec_vol_clean * formulation.mg_per_ml();
    let within_safe =
        delivered_mg >= min_safe_mg - 1e-6 && delivered_mg <= max_safe_mg + 1e-6;

    Ok(RoundedLiquidDose {
        exact_dose_mg: target_dose_mg,
        exact_volume_ml: exact_vol,
        recommended_volume_ml: rec_vol_clean,
        delivered_dose_mg: delivered_mg,
        teaspoons: rec_vol_clean / 5.0,
        strategy_used: used_strategy,
        within_safe_range: within_safe,
    })
}
