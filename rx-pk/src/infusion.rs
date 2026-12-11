use crate::error::ClinicalError;
use crate::patient::Patient;
use crate::units::convert::SolutionStrength;
use crate::units::{Mass, Sex, Volume};

fn check_pos(field: &'static str, value: f64) -> Result<f64, ClinicalError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ClinicalError::NonPositiveValue { field, value });
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DoseRate {
    McgPerKgPerMin(f64),
    MgPerKgPerMin(f64),
    McgPerKgPerHr(f64),
    MgPerKgPerHr(f64),
    McgPerMin(f64),
    MgPerMin(f64),
    MgPerHr(f64),
    GramsPerHr(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DoseRateUnit {
    McgPerKgPerMin,
    MgPerKgPerMin,
    McgPerKgPerHr,
    MgPerKgPerHr,
    McgPerMin,
    MgPerMin,
    MgPerHr,
    GramsPerHr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnitDoseRate {
    UnitsPerHr(f64),
    UnitsPerKgPerHr(f64),
    UnitsPerMin(f64),
    UnitsPerKgPerMin(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnitDoseRateUnit {
    UnitsPerHr,
    UnitsPerKgPerHr,
    UnitsPerMin,
    UnitsPerKgPerMin,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DropFactor {
    Macro10,
    Macro15,
    Macro20,
    Micro60,
    Custom(f64),
}

impl DropFactor {
    pub fn gtt_per_ml(self) -> Result<f64, ClinicalError> {
        match self {
            Self::Macro10 => Ok(10.0),
            Self::Macro15 => Ok(15.0),
            Self::Macro20 => Ok(20.0),
            Self::Micro60 => Ok(60.0),
            Self::Custom(val) => check_pos("drop_factor_gtt_per_ml", val),
        }
    }
}

pub fn pump_rate_ml_per_hr(
    dose_rate: DoseRate,
    strength: SolutionStrength,
    weight: Option<Mass>,
) -> Result<f64, ClinicalError> {
    let require_weight = || -> Result<f64, ClinicalError> {
        weight.map(Mass::as_kg).ok_or(ClinicalError::InvalidPkInput {
            reason: "ต้องระบุน้ำหนักตัวผู้ป่วย (weight) สำหรับอัตราการให้ยาแบบ Weight-based",
        })
    };

    let mg_per_ml = strength.as_mg_per_ml();
    let mcg_per_ml = strength.as_mcg_per_ml();

    let rate = match dose_rate {
        DoseRate::McgPerKgPerMin(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * require_weight()? * 60.0) / mcg_per_ml
        }
        DoseRate::MgPerKgPerMin(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * require_weight()? * 60.0) / mg_per_ml
        }
        DoseRate::McgPerKgPerHr(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * require_weight()?) / mcg_per_ml
        }
        DoseRate::MgPerKgPerHr(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * require_weight()?) / mg_per_ml
        }
        DoseRate::McgPerMin(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * 60.0) / mcg_per_ml
        }
        DoseRate::MgPerMin(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * 60.0) / mg_per_ml
        }
        DoseRate::MgPerHr(d) => {
            let d = check_pos("dose_rate", d)?;
            d / mg_per_ml
        }
        DoseRate::GramsPerHr(d) => {
            let d = check_pos("dose_rate", d)?;
            (d * 1000.0) / mg_per_ml
        }
    };

    Ok(rate)
}

pub fn reverse_dose_rate(
    pump_rate_ml_hr: f64,
    strength: SolutionStrength,
    target_unit: DoseRateUnit,
    weight: Option<Mass>,
) -> Result<DoseRate, ClinicalError> {
    let ml_hr = check_pos("pump_rate_ml_hr", pump_rate_ml_hr)?;
    let require_weight = || -> Result<f64, ClinicalError> {
        weight.map(Mass::as_kg).ok_or(ClinicalError::InvalidPkInput {
            reason: "ต้องระบุน้ำหนักตัวผู้ป่วย (weight) เพื่อคำนวณกลับเป็นหน่วย Weight-based",
        })
    };

    let mg_per_hr = ml_hr * strength.as_mg_per_ml();
    let mcg_per_hr = ml_hr * strength.as_mcg_per_ml();

    let result = match target_unit {
        DoseRateUnit::McgPerKgPerMin => {
            DoseRate::McgPerKgPerMin(mcg_per_hr / (require_weight()? * 60.0))
        }
        DoseRateUnit::MgPerKgPerMin => {
            DoseRate::MgPerKgPerMin(mg_per_hr / (require_weight()? * 60.0))
        }
        DoseRateUnit::McgPerKgPerHr => DoseRate::McgPerKgPerHr(mcg_per_hr / require_weight()?),
        DoseRateUnit::MgPerKgPerHr => DoseRate::MgPerKgPerHr(mg_per_hr / require_weight()?),
        DoseRateUnit::McgPerMin => DoseRate::McgPerMin(mcg_per_hr / 60.0),
        DoseRateUnit::MgPerMin => DoseRate::MgPerMin(mg_per_hr / 60.0),
        DoseRateUnit::MgPerHr => DoseRate::MgPerHr(mg_per_hr),
        DoseRateUnit::GramsPerHr => DoseRate::GramsPerHr(mg_per_hr / 1000.0),
    };

    Ok(result)
}

pub fn unit_pump_rate_ml_per_hr(
    dose_rate: UnitDoseRate,
    units_per_ml: f64,
    weight: Option<Mass>,
) -> Result<f64, ClinicalError> {
    let conc = check_pos("units_per_ml", units_per_ml)?;
    let require_weight = || -> Result<f64, ClinicalError> {
        weight.map(Mass::as_kg).ok_or(ClinicalError::InvalidPkInput {
            reason: "ต้องระบุน้ำหนักตัวผู้ป่วย (weight) สำหรับหน่วย Units/kg",
        })
    };

    let units_per_hr = match dose_rate {
        UnitDoseRate::UnitsPerHr(u) => check_pos("units_per_hr", u)?,
        UnitDoseRate::UnitsPerKgPerHr(u) => check_pos("units_per_kg_hr", u)? * require_weight()?,
        UnitDoseRate::UnitsPerMin(u) => check_pos("units_per_min", u)? * 60.0,
        UnitDoseRate::UnitsPerKgPerMin(u) => {
            check_pos("units_per_kg_min", u)? * require_weight()? * 60.0
        }
    };

    Ok(units_per_hr / conc)
}

pub fn reverse_unit_dose_rate(
    pump_rate_ml_hr: f64,
    units_per_ml: f64,
    target_unit: UnitDoseRateUnit,
    weight: Option<Mass>,
) -> Result<UnitDoseRate, ClinicalError> {
    let ml_hr = check_pos("pump_rate_ml_hr", pump_rate_ml_hr)?;
    let conc = check_pos("units_per_ml", units_per_ml)?;
    let require_weight = || -> Result<f64, ClinicalError> {
        weight.map(Mass::as_kg).ok_or(ClinicalError::InvalidPkInput {
            reason: "ต้องระบุน้ำหนักตัวผู้ป่วย (weight) เพื่อคำนวณกลับเป็นหน่วย Units/kg",
        })
    };

    let units_per_hr = ml_hr * conc;
    let result = match target_unit {
        UnitDoseRateUnit::UnitsPerHr => UnitDoseRate::UnitsPerHr(units_per_hr),
        UnitDoseRateUnit::UnitsPerKgPerHr => {
            UnitDoseRate::UnitsPerKgPerHr(units_per_hr / require_weight()?)
        }
        UnitDoseRateUnit::UnitsPerMin => UnitDoseRate::UnitsPerMin(units_per_hr / 60.0),
        UnitDoseRateUnit::UnitsPerKgPerMin => {
            UnitDoseRate::UnitsPerKgPerMin(units_per_hr / (require_weight()? * 60.0))
        }
    };

    Ok(result)
}

pub fn ml_per_hr_to_drops_per_min(
    ml_per_hr: f64,
    drop_factor: DropFactor,
) -> Result<f64, ClinicalError> {
    let rate = check_pos("ml_per_hr", ml_per_hr)?;
    let df = drop_factor.gtt_per_ml()?;
    Ok((rate * df) / 60.0)
}

pub fn drops_per_min_to_ml_per_hr(
    gtt_per_min: f64,
    drop_factor: DropFactor,
) -> Result<f64, ClinicalError> {
    let drops = check_pos("gtt_per_min", gtt_per_min)?;
    let df = drop_factor.gtt_per_ml()?;
    Ok((drops * 60.0) / df)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IvAccessLine {
    Peripheral,
    Central,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KclSafetyWarning {
    ExceedsPeripheralConcentration,
    ExceedsCentralConcentration,
    ExceedsPeripheralRate,
    ExceedsCentralMaxRate,
    RequiresEkgMonitoring,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KclInfusionEvaluation {
    pub concentration_meq_per_l: f64,
    pub rate_meq_per_hr: f64,
    pub warnings: Vec<KclSafetyWarning>,
    pub is_within_standard_limits: bool,
}

pub fn evaluate_kcl_infusion(
    kcl_meq: f64,
    total_volume: Volume,
    pump_rate_ml_hr: f64,
    line: IvAccessLine,
) -> Result<KclInfusionEvaluation, ClinicalError> {
    let meq = check_pos("kcl_meq", kcl_meq)?;
    let rate_ml_hr = check_pos("pump_rate_ml_hr", pump_rate_ml_hr)?;

    let conc_meq_l = meq / total_volume.as_liters();
    let rate_meq_hr = (rate_ml_hr / 1000.0) * conc_meq_l;

    let mut warnings = Vec::new();
    let mut critical_violation = false;

    match line {
        IvAccessLine::Peripheral => {
            if conc_meq_l > 40.0 + 1e-6 {
                warnings.push(KclSafetyWarning::ExceedsPeripheralConcentration);
                critical_violation = true;
            }
            if rate_meq_hr > 10.0 + 1e-6 {
                warnings.push(KclSafetyWarning::ExceedsPeripheralRate);
                critical_violation = true;
            }
        }
        IvAccessLine::Central => {
            if conc_meq_l > 80.0 + 1e-6 {
                warnings.push(KclSafetyWarning::ExceedsCentralConcentration);
                critical_violation = true;
            }
            if rate_meq_hr > 40.0 + 1e-6 {
                warnings.push(KclSafetyWarning::ExceedsCentralMaxRate);
                critical_violation = true;
            }
        }
    }

    if rate_meq_hr > 10.0 + 1e-6 {
        warnings.push(KclSafetyWarning::RequiresEkgMonitoring);
    }

    Ok(KclInfusionEvaluation {
        concentration_meq_per_l: conc_meq_l,
        rate_meq_per_hr: rate_meq_hr,
        warnings,
        is_within_standard_limits: !critical_violation,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AlteplaseStrokePlan {
    pub total_dose_mg: f64,
    pub bolus_dose_mg: f64,
    pub infusion_dose_mg: f64,
    pub infusion_rate_ml_per_hr: f64,
    pub was_capped_at_90mg: bool,
}

#[must_use]
pub fn alteplase_stroke_dosing(actual_weight: Mass) -> AlteplaseStrokePlan {
    let raw_total = actual_weight.as_kg() * 0.9;
    let was_capped = raw_total > 90.0;
    let total = raw_total.min(90.0);
    let bolus = total * 0.10;
    let infusion = total * 0.90;

    AlteplaseStrokePlan {
        total_dose_mg: total,
        bolus_dose_mg: bolus,
        infusion_dose_mg: infusion,
        infusion_rate_ml_per_hr: infusion,
        was_capped_at_90mg: was_capped,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PropofolEvaluation {
    pub dose_mcg_kg_min: f64,
    pub dose_mg_kg_hr: f64,
    pub lipid_kcal_per_hr: f64,
    pub lipid_kcal_per_day: f64,
    pub pris_risk_warning: bool,
}

pub fn evaluate_propofol_infusion(
    weight: Mass,
    pump_rate_ml_hr: f64,
    duration_hours: f64,
) -> Result<PropofolEvaluation, ClinicalError> {
    let rate = check_pos("pump_rate_ml_hr", pump_rate_ml_hr)?;
    let dur = check_pos("duration_hours", duration_hours)?;

    let mg_per_hr = rate * 10.0;
    let dose_mg_kg_hr = mg_per_hr / weight.as_kg();
    let dose_mcg_kg_min = (dose_mg_kg_hr * 1000.0) / 60.0;

    let lipid_kcal_per_hr = rate * 1.1;
    let lipid_kcal_per_day = lipid_kcal_per_hr * 24.0;
    let pris_risk = dose_mg_kg_hr > 5.0 || (dose_mg_kg_hr > 4.0 && dur > 48.0);

    Ok(PropofolEvaluation {
        dose_mcg_kg_min,
        dose_mg_kg_hr,
        lipid_kcal_per_hr,
        lipid_kcal_per_day,
        pris_risk_warning: pris_risk,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct InfusionPhase {
    pub phase_name: &'static str,
    pub dose_mg: f64,
    pub duration_minutes: f64,
    pub dose_rate_mg_per_min: f64,
    pub pump_rate_ml_per_hr: f64,
}

#[must_use]
pub fn amiodarone_standard_iv_protocol(
    loading_strength: SolutionStrength,
    maintenance_strength: SolutionStrength,
) -> [InfusionPhase; 3] {
    let p1_mg_per_min = 15.0;
    let p1_ml_hr = (p1_mg_per_min * 60.0) / loading_strength.as_mg_per_ml();

    let p2_mg_per_min = 1.0;
    let p2_ml_hr = (p2_mg_per_min * 60.0) / maintenance_strength.as_mg_per_ml();

    let p3_mg_per_min = 0.5;
    let p3_ml_hr = (p3_mg_per_min * 60.0) / maintenance_strength.as_mg_per_ml();

    [
        InfusionPhase {
            phase_name: "Loading (150 mg over 10 min)",
            dose_mg: 150.0,
            duration_minutes: 10.0,
            dose_rate_mg_per_min: p1_mg_per_min,
            pump_rate_ml_per_hr: p1_ml_hr,
        },
        InfusionPhase {
            phase_name: "Early Maintenance (1 mg/min x 6 hr)",
            dose_mg: 360.0,
            duration_minutes: 360.0,
            dose_rate_mg_per_min: p2_mg_per_min,
            pump_rate_ml_per_hr: p2_ml_hr,
        },
        InfusionPhase {
            phase_name: "Late Maintenance (0.5 mg/min x 18 hr)",
            dose_mg: 540.0,
            duration_minutes: 1080.0,
            dose_rate_mg_per_min: p3_mg_per_min,
            pump_rate_ml_per_hr: p3_ml_hr,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Vasopressor {
    Norepinephrine,
    Epinephrine,
    Dopamine,
    Dobutamine,
}

impl Vasopressor {
    #[must_use]
    pub fn standard_range_mcg_kg_min(self) -> (f64, f64) {
        match self {
            Self::Norepinephrine => (0.01, 3.0),
            Self::Epinephrine => (0.01, 0.5),
            Self::Dopamine | Self::Dobutamine => (2.0, 20.0),
        }
    }

    #[must_use]
    pub fn central_line_preferred(self) -> bool {
        matches!(
            self,
            Self::Norepinephrine | Self::Epinephrine | Self::Dopamine
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VasopressorEvaluation {
    pub drug: Vasopressor,
    pub dose_mcg_kg_min: f64,
    pub pump_rate_ml_per_hr: f64,
    pub within_standard_range: bool,
    pub central_line_recommended: bool,
}

pub fn evaluate_vasopressor_infusion(
    drug: Vasopressor,
    dose_mcg_kg_min: f64,
    weight: Mass,
    strength: SolutionStrength,
) -> Result<VasopressorEvaluation, ClinicalError> {
    let rate = pump_rate_ml_per_hr(
        DoseRate::McgPerKgPerMin(dose_mcg_kg_min),
        strength,
        Some(weight),
    )?;
    let (min_d, max_d) = drug.standard_range_mcg_kg_min();
    let within_range = dose_mcg_kg_min >= min_d && dose_mcg_kg_min <= max_d;

    Ok(VasopressorEvaluation {
        drug,
        dose_mcg_kg_min,
        pump_rate_ml_per_hr: rate,
        within_standard_range: within_range,
        central_line_recommended: drug.central_line_preferred(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AlligationResult {
    pub high_conc_volume_ml: f64,
    pub low_conc_volume_ml: f64,
    pub parts_high: f64,
    pub parts_low: f64,
}

pub fn alligation_alternate(
    high_conc_percent: f64,
    low_conc_percent: f64,
    target_conc_percent: f64,
    target_volume: Volume,
) -> Result<AlligationResult, ClinicalError> {
    if !high_conc_percent.is_finite()
        || !low_conc_percent.is_finite()
        || !target_conc_percent.is_finite()
        || low_conc_percent < 0.0
        || high_conc_percent <= low_conc_percent
    {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ความเข้มข้นสูงต้องมากกว่าความเข้มข้นต่ำ และต้องไม่ติดลบ",
        });
    }
    if target_conc_percent <= low_conc_percent || target_conc_percent >= high_conc_percent {
        return Err(ClinicalError::InvalidPkInput {
            reason: "ความเข้มข้นเป้าหมายต้องอยู่ระหว่างความเข้มข้นต่ำและความเข้มข้นสูง (low < target < high)",
        });
    }

    let parts_high = target_conc_percent - low_conc_percent;
    let parts_low = high_conc_percent - target_conc_percent;
    let total_parts = parts_high + parts_low;
    let total_ml = target_volume.as_ml();

    Ok(AlligationResult {
        high_conc_volume_ml: (parts_high / total_parts) * total_ml,
        low_conc_volume_ml: (parts_low / total_parts) * total_ml,
        parts_high,
        parts_low,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaintenanceFluidPlan {
    pub rate_ml_per_hr: f64,
    pub volume_ml_per_day: f64,
}

#[must_use]
pub fn holliday_segar_maintenance_fluid(weight: Mass) -> MaintenanceFluidPlan {
    let w = weight.as_kg();

    let rate_ml_per_hr = if w <= 10.0 {
        4.0 * w
    } else if w <= 20.0 {
        40.0 + 2.0 * (w - 10.0)
    } else {
        60.0 + 1.0 * (w - 20.0)
    };

    let volume_ml_per_day = if w <= 10.0 {
        100.0 * w
    } else if w <= 20.0 {
        1000.0 + 50.0 * (w - 10.0)
    } else {
        1500.0 + 20.0 * (w - 20.0)
    };

    MaintenanceFluidPlan {
        rate_ml_per_hr,
        volume_ml_per_day,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AdrogueMadiasResult {
    pub estimated_tbw_l: f64,
    pub delta_na_per_liter_meq_l: f64,
    pub max_volume_ml_for_8meq_change: Option<f64>,
}

pub fn adrogue_madias_delta_na(
    patient: &Patient,
    serum_na_meq_l: f64,
    infusate_na_meq_l: f64,
    infusate_k_meq_l: f64,
) -> Result<AdrogueMadiasResult, ClinicalError> {
    let s_na = check_pos("serum_na_meq_l", serum_na_meq_l)?;
    if !infusate_na_meq_l.is_finite() || infusate_na_meq_l < 0.0 {
        return Err(ClinicalError::OutOfRange {
            field: "infusate_na_meq_l",
            value: infusate_na_meq_l,
            min: 0.0,
            max: 2000.0,
        });
    }
    if !infusate_k_meq_l.is_finite() || infusate_k_meq_l < 0.0 {
        return Err(ClinicalError::OutOfRange {
            field: "infusate_k_meq_l",
            value: infusate_k_meq_l,
            min: 0.0,
            max: 500.0,
        });
    }

    let age = patient.age.as_years();
    let tbw_factor = if age < 18.0 {
        0.60
    } else if age >= 65.0 {
        match patient.sex {
            Sex::Male => 0.50,
            Sex::Female => 0.45,
        }
    } else {
        match patient.sex {
            Sex::Male => 0.60,
            Sex::Female => 0.50,
        }
    };

    let tbw_l = patient.actual_weight.as_kg() * tbw_factor;
    let delta_na = ((infusate_na_meq_l + infusate_k_meq_l) - s_na) / (tbw_l + 1.0);
    let max_vol_8meq = if delta_na.abs() > 1e-6 {
        Some((8.0 / delta_na.abs()) * 1000.0)
    } else {
        None
    };

    Ok(AdrogueMadiasResult {
        estimated_tbw_l: tbw_l,
        delta_na_per_liter_meq_l: delta_na,
        max_volume_ml_for_8meq_change: max_vol_8meq,
    })
}
