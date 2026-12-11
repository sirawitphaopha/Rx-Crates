//! # Clinical Labs, Electrolytes & Acid-Base Module (`labs`)
//!
//! โมดูลปรับแก้ค่าแล็บและประเมินสมดุลเกลือแร่-กรดด่างสำหรับงาน Ward / ICU (Roadmap v0.2.0 — Item 1B):
//! 1. **Corrected Calcium (Payne's Formula):** ปรับแก้ระดับแคลเซียมในภาวะ Albumin ต่ำ
//! 2. **Corrected Sodium for Hyperglycemia (Katz 1973 & Hillier 1999):** ปรับแก้ระดับโซเดียมในเคส DKA/HHS
//! 3. **Anion Gap, Albumin-Corrected AG (Figge) & Delta-Delta Ratio:** แยกประเภท Metabolic Acidosis
//! 4. **Winter's Formula:** ประเมินการชดเชยทางระบบหายใจ (Expected PaCO₂) ในภาวะ Metabolic Acidosis
//! 5. **Serum Osmolality & Osmolar Gap:** ประเมินภาวะ Hyperosmolar และคัดกรอง Toxic Alcohols
//! 6. **Free Water Deficit:** คำนวณปริมาณน้ำที่ขาดในภาวะ Hypernatremia พร้อมคำเตือนอัตราการลด Na⁺

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & VALIDATION
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบค่าแล็บทางคลินิก
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum LabError {
    NonPositiveValue { field: &'static str, value: f64 },
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    InvalidClinicalCondition { reason: &'static str },
}

impl fmt::Display for LabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
            Self::OutOfRange {
                field,
                value,
                min,
                max,
            } => {
                write!(
                    f,
                    "ค่าของ '{field}' ({value}) อยู่นอกช่วงที่ยอมรับได้ [{min}..={max}]"
                )
            }
            Self::InvalidClinicalCondition { reason } => {
                write!(f, "เงื่อนไขทางคลินิกไม่ถูกต้อง: {reason}")
            }
        }
    }
}

impl std::error::Error for LabError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, LabError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(LabError::NonPositiveValue { field, value });
    }
    Ok(value)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<f64, LabError> {
    if !value.is_finite() || value < 0.0 {
        return Err(LabError::OutOfRange {
            field,
            value,
            min: 0.0,
            max: f64::MAX,
        });
    }
    Ok(value)
}

// ============================================================================
// 2. CORRECTED CALCIUM (PAYNE'S FORMULA)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CorrectedCalciumResult {
    pub measured_ca_mg_dl: f64,
    pub corrected_ca_mg_dl: f64,
    pub corrected_ca_mmol_l: f64,
    pub normal_albumin_g_dl: f64,
}

pub fn corrected_calcium_payne(
    measured_ca_mg_dl: f64,
    albumin_g_dl: f64,
) -> Result<CorrectedCalciumResult, LabError> {
    let ca = check_positive("measured_ca_mg_dl", measured_ca_mg_dl)?;
    let alb = check_positive("albumin_g_dl", albumin_g_dl)?;
    let normal_alb = 4.0;

    let corrected = ca + 0.8 * (normal_alb - alb);

    Ok(CorrectedCalciumResult {
        measured_ca_mg_dl: ca,
        corrected_ca_mg_dl: corrected,
        corrected_ca_mmol_l: corrected / 4.008,
        normal_albumin_g_dl: normal_alb,
    })
}

// ============================================================================
// 3. CORRECTED SODIUM FOR HYPERGLYCEMIA (KATZ & HILLIER)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SodiumCorrectionFormula {
    Katz,
    Hillier,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CorrectedSodiumResult {
    pub measured_na_meq_l: f64,
    pub corrected_na_meq_l: f64,
    pub formula_used: SodiumCorrectionFormula,
    pub factor_used: f64,
}

pub fn corrected_sodium_hyperglycemia(
    measured_na_meq_l: f64,
    glucose_mg_dl: f64,
    formula: SodiumCorrectionFormula,
) -> Result<CorrectedSodiumResult, LabError> {
    let na = check_positive("measured_na_meq_l", measured_na_meq_l)?;
    let gluc = check_positive("glucose_mg_dl", glucose_mg_dl)?;

    let chosen = match formula {
        SodiumCorrectionFormula::Auto => {
            if gluc > 400.0 {
                SodiumCorrectionFormula::Hillier
            } else {
                SodiumCorrectionFormula::Katz
            }
        }
        other => other,
    };

    let factor = match chosen {
        SodiumCorrectionFormula::Katz => 0.016,
        SodiumCorrectionFormula::Hillier => 0.024,
        SodiumCorrectionFormula::Auto => unreachable!(),
    };

    let excess_glucose = (gluc - 100.0).max(0.0);
    let corrected = na + factor * excess_glucose;

    Ok(CorrectedSodiumResult {
        measured_na_meq_l: na,
        corrected_na_meq_l: corrected,
        formula_used: chosen,
        factor_used: factor,
    })
}

// ============================================================================
// 4. ANION GAP, ALBUMIN-CORRECTED AG (FIGGE), DELTA-DELTA & WINTER'S FORMULA
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DeltaDeltaInterpretation {
    HyperchloremicNormalAgAcidosis,
    CombinedHighAndNormalAgAcidosis,
    PureHighAgMetabolicAcidosis,
    HagmaWithMetabolicAlkalosisOrChronicRespAcidosis,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AnionGapResult {
    pub raw_anion_gap: f64,
    pub corrected_anion_gap: Option<f64>,
    pub effective_anion_gap: f64,
    pub delta_ag: f64,
    pub delta_hco3: f64,
    pub delta_delta_ratio: Option<f64>,
    pub delta_delta_interpretation: Option<DeltaDeltaInterpretation>,
}

pub fn evaluate_anion_gap(
    na_meq_l: f64,
    cl_meq_l: f64,
    hco3_meq_l: f64,
    albumin_g_dl: Option<f64>,
) -> Result<AnionGapResult, LabError> {
    let na = check_positive("na_meq_l", na_meq_l)?;
    let cl = check_positive("cl_meq_l", cl_meq_l)?;
    let hco3 = check_positive("hco3_meq_l", hco3_meq_l)?;

    let raw_ag = na - (cl + hco3);

    let corrected_ag = match albumin_g_dl {
        Some(alb_raw) => {
            let alb = check_positive("albumin_g_dl", alb_raw)?;
            Some(raw_ag + 2.5 * (4.0 - alb))
        }
        None => None,
    };

    let effective_ag = corrected_ag.unwrap_or(raw_ag);
    let delta_ag = effective_ag - 12.0;
    let delta_hco3 = 24.0 - hco3;

    let (ratio, interpretation) = if delta_ag > 0.0 && delta_hco3 > 0.0 {
        let r = delta_ag / delta_hco3;
        let interp = if r < 0.4 {
            DeltaDeltaInterpretation::HyperchloremicNormalAgAcidosis
        } else if r < 1.0 {
            DeltaDeltaInterpretation::CombinedHighAndNormalAgAcidosis
        } else if r <= 2.0 {
            DeltaDeltaInterpretation::PureHighAgMetabolicAcidosis
        } else {
            DeltaDeltaInterpretation::HagmaWithMetabolicAlkalosisOrChronicRespAcidosis
        };
        (Some(r), Some(interp))
    } else {
        (None, None)
    };

    Ok(AnionGapResult {
        raw_anion_gap: raw_ag,
        corrected_anion_gap: corrected_ag,
        effective_anion_gap: effective_ag,
        delta_ag,
        delta_hco3,
        delta_delta_ratio: ratio,
        delta_delta_interpretation: interpretation,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WintersFormulaResult {
    pub expected_paco2_mid_mmhg: f64,
    pub expected_paco2_min_mmhg: f64,
    pub expected_paco2_max_mmhg: f64,
}

pub fn winters_formula(hco3_meq_l: f64) -> Result<WintersFormulaResult, LabError> {
    let hco3 = check_positive("hco3_meq_l", hco3_meq_l)?;
    let mid = (1.5 * hco3) + 8.0;
    Ok(WintersFormulaResult {
        expected_paco2_mid_mmhg: mid,
        expected_paco2_min_mmhg: mid - 2.0,
        expected_paco2_max_mmhg: mid + 2.0,
    })
}

// ============================================================================
// 5. SERUM OSMOLALITY & OSMOLAR GAP
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OsmolalityResult {
    pub calculated_osmolality_mosm_kg: f64,
    pub osmolar_gap_mosm_kg: Option<f64>,
    pub elevated_osmolar_gap_warning: bool,
}

pub fn evaluate_serum_osmolality(
    na_meq_l: f64,
    glucose_mg_dl: f64,
    bun_mg_dl: f64,
    ethanol_mg_dl: Option<f64>,
    measured_osmolality_mosm_kg: Option<f64>,
) -> Result<OsmolalityResult, LabError> {
    let na = check_positive("na_meq_l", na_meq_l)?;
    let gluc = check_positive("glucose_mg_dl", glucose_mg_dl)?;
    let bun = check_non_negative("bun_mg_dl", bun_mg_dl)?;

    let ethanol_contrib = match ethanol_mg_dl {
        Some(eth) => check_non_negative("ethanol_mg_dl", eth)? / 4.6,
        None => 0.0,
    };

    let calc_osm = (2.0 * na) + (gluc / 18.0) + (bun / 2.8) + ethanol_contrib;

    let (gap, elevated) = match measured_osmolality_mosm_kg {
        Some(meas) => {
            let m = check_positive("measured_osmolality_mosm_kg", meas)?;
            let g = m - calc_osm;
            (Some(g), g > 10.0)
        }
        None => (None, false),
    };

    Ok(OsmolalityResult {
        calculated_osmolality_mosm_kg: calc_osm,
        osmolar_gap_mosm_kg: gap,
        elevated_osmolar_gap_warning: elevated,
    })
}

// ============================================================================
// 6. FREE WATER DEFICIT (HYPERNATREMIA)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TbwDemographic {
    Child,
    AdultMale,
    AdultFemale,
    ElderlyMale,
    ElderlyFemale,
}

impl TbwDemographic {
    #[must_use]
    pub fn tbw_factor(self) -> f64 {
        match self {
            Self::Child | Self::AdultMale => 0.60,
            Self::AdultFemale | Self::ElderlyMale => 0.50,
            Self::ElderlyFemale => 0.45,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FreeWaterDeficitResult {
    pub estimated_tbw_l: f64,
    pub free_water_deficit_l: f64,
    pub free_water_deficit_ml: f64,
    pub safe_first_24h_replacement_l: f64,
}

pub fn free_water_deficit(
    weight_kg: f64,
    demographic: TbwDemographic,
    current_na_meq_l: f64,
    target_na_meq_l: f64,
) -> Result<FreeWaterDeficitResult, LabError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let curr_na = check_positive("current_na_meq_l", current_na_meq_l)?;
    let targ_na = check_positive("target_na_meq_l", target_na_meq_l)?;

    if curr_na <= targ_na {
        return Err(LabError::InvalidClinicalCondition {
            reason: "Serum Na⁺ ปัจจุบันต้องสูงกว่า Target Na⁺ สำหรับการคำนวณ Free Water Deficit",
        });
    }

    let tbw = w * demographic.tbw_factor();
    let fwd_l = tbw * ((curr_na / targ_na) - 1.0);

    let safe_24h_target_na = targ_na.max(curr_na - 10.0);
    let safe_24h_l = tbw * ((curr_na / safe_24h_target_na) - 1.0);

    Ok(FreeWaterDeficitResult {
        estimated_tbw_l: tbw,
        free_water_deficit_l: fwd_l,
        free_water_deficit_ml: fwd_l * 1000.0,
        safe_first_24h_replacement_l: safe_24h_l,
    })
}

// ============================================================================
// 7. UNIT TESTS
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn assert_approx(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "Expected {expected:.4} ± {tolerance}, got {actual:.4}"
        );
    }

    #[test]
    fn test_corrected_calcium_payne() {
        let res = corrected_calcium_payne(7.8, 2.0).unwrap();
        assert_approx(res.corrected_ca_mg_dl, 9.4, 1e-6);
        assert_approx(res.corrected_ca_mmol_l, 2.345, 0.01);
        assert!(corrected_calcium_payne(0.0, 3.0).is_err());
    }

    #[test]
    fn test_corrected_sodium_katz_and_hillier() {
        let katz = corrected_sodium_hyperglycemia(130.0, 300.0, SodiumCorrectionFormula::Auto)
            .unwrap();
        assert_eq!(katz.formula_used, SodiumCorrectionFormula::Katz);
        assert_approx(katz.corrected_na_meq_l, 133.2, 1e-6);

        let hillier = corrected_sodium_hyperglycemia(128.0, 600.0, SodiumCorrectionFormula::Auto)
            .unwrap();
        assert_eq!(hillier.formula_used, SodiumCorrectionFormula::Hillier);
        assert_approx(hillier.corrected_na_meq_l, 140.0, 1e-6);

        let normal = corrected_sodium_hyperglycemia(138.0, 90.0, SodiumCorrectionFormula::Katz)
            .unwrap();
        assert_approx(normal.corrected_na_meq_l, 138.0, 1e-6);
    }

    #[test]
    fn test_anion_gap_delta_delta_and_winters() {
        let ag = evaluate_anion_gap(140.0, 100.0, 14.0, Some(2.0)).unwrap();
        assert_approx(ag.raw_anion_gap, 26.0, 1e-6);
        assert_approx(ag.corrected_anion_gap.unwrap(), 31.0, 1e-6);
        assert_approx(ag.delta_delta_ratio.unwrap(), 1.9, 1e-6);
        assert_eq!(
            ag.delta_delta_interpretation,
            Some(DeltaDeltaInterpretation::PureHighAgMetabolicAcidosis)
        );

        let winters = winters_formula(14.0).unwrap();
        assert_approx(winters.expected_paco2_mid_mmhg, 29.0, 1e-6);
        assert_approx(winters.expected_paco2_min_mmhg, 27.0, 1e-6);
        assert_approx(winters.expected_paco2_max_mmhg, 31.0, 1e-6);
    }

    #[test]
    fn test_serum_osmolality_and_osmolar_gap() {
        let osm = evaluate_serum_osmolality(140.0, 90.0, 14.0, None, Some(315.0)).unwrap();
        assert_approx(osm.calculated_osmolality_mosm_kg, 290.0, 1e-6);
        assert_approx(osm.osmolar_gap_mosm_kg.unwrap(), 25.0, 1e-6);
        assert!(osm.elevated_osmolar_gap_warning);
    }

    #[test]
    fn test_free_water_deficit() {
        let fwd = free_water_deficit(70.0, TbwDemographic::AdultMale, 160.0, 140.0).unwrap();
        assert_approx(fwd.estimated_tbw_l, 42.0, 1e-6);
        assert_approx(fwd.free_water_deficit_l, 6.0, 1e-6);
        assert_approx(fwd.safe_first_24h_replacement_l, 2.8, 1e-6);
        assert!(free_water_deficit(70.0, TbwDemographic::AdultMale, 138.0, 140.0).is_err());
    }
}
