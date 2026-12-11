use super::liquid::{
    round_liquid_dose, LiquidFormulation, RoundedLiquidDose, VolumeRoundingStrategy,
};
use crate::error::ClinicalError;
use crate::patient::Patient;

pub const MIN_MG_PER_KG: f64 = 10.0;
pub const MAX_MG_PER_KG: f64 = 15.0;
pub const MAX_SINGLE_DOSE_MG: f64 = 1000.0;
pub const MAX_DAILY_MG_PER_KG: f64 = 75.0;
pub const MAX_DAILY_DOSE_MG: f64 = 4000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ParacetamolStrength {
    Drops100MgPer1Ml,
    Syrup120MgPer5Ml,
    Syrup160MgPer5Ml,
    Suspension250MgPer5Ml,
}

impl ParacetamolStrength {
    #[must_use]
    pub fn formulation(self) -> LiquidFormulation {
        match self {
            Self::Drops100MgPer1Ml => LiquidFormulation {
                strength_mg: 100.0,
                per_volume_ml: 1.0,
            },
            Self::Syrup120MgPer5Ml => LiquidFormulation {
                strength_mg: 120.0,
                per_volume_ml: 5.0,
            },
            Self::Syrup160MgPer5Ml => LiquidFormulation {
                strength_mg: 160.0,
                per_volume_ml: 5.0,
            },
            Self::Suspension250MgPer5Ml => LiquidFormulation {
                strength_mg: 250.0,
                per_volume_ml: 5.0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParacetamolLiquidPlan {
    pub formulation: LiquidFormulation,
    pub liquid: RoundedLiquidDose,
    pub delivered_mg_per_kg: f64,
    pub max_daily_dose_mg: f64,
}

pub fn paracetamol_liquid_dose(
    patient: &Patient,
    formulation: LiquidFormulation,
    target_mg_per_kg: f64,
    rounding: VolumeRoundingStrategy,
) -> Result<ParacetamolLiquidPlan, ClinicalError> {
    if !target_mg_per_kg.is_finite()
        || !(MIN_MG_PER_KG..=MAX_MG_PER_KG).contains(&target_mg_per_kg)
    {
        return Err(ClinicalError::OutOfRange {
            field: "target_mg_per_kg (Paracetamol standard: 10–15 mg/kg)",
            value: target_mg_per_kg,
            min: MIN_MG_PER_KG,
            max: MAX_MG_PER_KG,
        });
    }

    let weight_kg = patient.actual_weight.as_kg();
    let target_mg = (weight_kg * target_mg_per_kg).min(MAX_SINGLE_DOSE_MG);
    let min_safe_mg = (weight_kg * MIN_MG_PER_KG).min(MAX_SINGLE_DOSE_MG);
    let max_safe_mg = (weight_kg * MAX_MG_PER_KG).min(MAX_SINGLE_DOSE_MG);

    let liquid =
        round_liquid_dose(&formulation, target_mg, min_safe_mg, max_safe_mg, rounding)?;
    let delivered_mg_per_kg = liquid.delivered_dose_mg / weight_kg;
    let max_daily_dose_mg = (weight_kg * MAX_DAILY_MG_PER_KG).min(MAX_DAILY_DOSE_MG);

    Ok(ParacetamolLiquidPlan {
        formulation,
        liquid,
        delivered_mg_per_kg,
        max_daily_dose_mg,
    })
}
