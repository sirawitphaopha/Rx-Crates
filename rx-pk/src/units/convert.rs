use super::{validate_positive, Dose, Volume};
use crate::error::ClinicalError;

// ── กลุ่มที่ 1: มวลและปริมาตรพื้นฐาน (Mass & Volume) ──────────────────

/// หน่วยมวลทางเภสัชกรรมทั้งหมด (รวมหน่วยอิมพีเรียลและ Grain)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MassUnit {
    Kilogram,
    Gram,
    Milligram,
    Microgram,
    Nanogram,
    Pound,
    Ounce,
    /// หน่วย Grain ตามตำราเภสัชกรรมดั้งเดิม (1 gr ≈ 64.79891 mg)
    Grain,
}

impl MassUnit {
    #[must_use]
    fn to_mg_factor(self) -> f64 {
        match self {
            Self::Kilogram => 1_000_000.0,
            Self::Gram => 1_000.0,
            Self::Milligram => 1.0,
            Self::Microgram => 1e-3,
            Self::Nanogram => 1e-6,
            Self::Pound => 453_592.37,
            Self::Ounce => 28_349.523_125,
            Self::Grain => 64.798_91,
        }
    }
}

/// แปลงหน่วยมวลทางเภสัชกรรมระหว่างหน่วยใดๆ ใน `MassUnit`
pub fn convert_mass(
    value: f64,
    from: MassUnit,
    to: MassUnit,
) -> Result<f64, ClinicalError> {
    let valid = validate_positive("mass_value", value)?;
    let mg = valid * from.to_mg_factor();
    Ok(mg / to.to_mg_factor())
}

/// หน่วยปริมาตรทางเภสัชกรรมและหน่วยตวงมาตรฐาน
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VolumeUnit {
    Liter,
    Milliliter,
    Microliter,
    /// ช้อนชามาตรฐาน (1 tsp = 5 mL)
    Teaspoon,
    /// ช้อนโต๊ะมาตรฐาน (1 tbsp = 15 mL)
    Tablespoon,
    /// ออนซ์ของเหลวทางเภสัชกรรม (1 fl oz = 30 mL)
    FluidOunce,
}

impl VolumeUnit {
    #[must_use]
    fn to_ml_factor(self) -> f64 {
        match self {
            Self::Liter => 1_000.0,
            Self::Milliliter => 1.0,
            Self::Microliter => 1e-3,
            Self::Teaspoon => 5.0,
            Self::Tablespoon => 15.0,
            Self::FluidOunce => 30.0,
        }
    }
}

/// แปลงหน่วยปริมาตรระหว่างหน่วยใดๆ ใน `VolumeUnit`
pub fn convert_volume(
    value: f64,
    from: VolumeUnit,
    to: VolumeUnit,
) -> Result<f64, ClinicalError> {
    let valid = validate_positive("volume_value", value)?;
    let ml = valid * from.to_ml_factor();
    Ok(ml / to.to_ml_factor())
}

// ── กลุ่มที่ 2: ความเข้มข้นสารละลาย (Concentration, % w/v, Ratio 1:X) ──

/// ความเข้มข้นของสารละลายยา (เก็บภายในเป็นหน่วย `mg/mL`)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SolutionStrength(f64);

impl SolutionStrength {
    pub fn from_mg_per_ml(mg_per_ml: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_positive("strength_mg_per_ml", mg_per_ml)?))
    }

    pub fn from_mcg_per_ml(mcg_per_ml: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_per_ml(mcg_per_ml / 1000.0)
    }

    pub fn from_g_per_l(g_per_l: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_per_ml(g_per_l)
    }

    pub fn from_mg_per_dl(mg_per_dl: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_per_ml(mg_per_dl / 100.0)
    }

    pub fn from_percent_wv(percent_wv: f64) -> Result<Self, ClinicalError> {
        let p = validate_positive("percent_wv", percent_wv)?;
        Ok(Self(p * 10.0))
    }

    pub fn from_ratio_1_in(denominator_ml: f64) -> Result<Self, ClinicalError> {
        let denom = validate_positive("ratio_denominator", denominator_ml)?;
        Ok(Self(1000.0 / denom))
    }

    #[must_use]
    pub fn from_dose_in_volume(dose: Dose, volume: Volume) -> Self {
        Self(dose.as_mg() / volume.as_ml())
    }

    #[must_use]
    pub fn as_mg_per_ml(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_mcg_per_ml(self) -> f64 {
        self.0 * 1000.0
    }

    #[must_use]
    pub fn as_g_per_l(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_mg_per_dl(self) -> f64 {
        self.0 * 100.0
    }

    #[must_use]
    pub fn as_percent_wv(self) -> f64 {
        self.0 / 10.0
    }

    #[must_use]
    pub fn as_ratio_1_in(self) -> f64 {
        1000.0 / self.0
    }
}

// ── กลุ่มที่ 3: อิเล็กโทรไลต์ (mg <-> mmol <-> mEq) ─────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElectrolyteSalt {
    KCl,
    NaCl,
    NaHCO3,
    MgSO4Heptahydrate,
    CaCl2Dihydrate,
    CalciumGluconate,
    Custom { molecular_weight: f64, valence: u8 },
}

impl ElectrolyteSalt {
    fn properties(self) -> Result<(f64, f64), ClinicalError> {
        match self {
            Self::KCl => Ok((74.5513, 1.0)),
            Self::NaCl => Ok((58.44, 1.0)),
            Self::NaHCO3 => Ok((84.007, 1.0)),
            Self::MgSO4Heptahydrate => Ok((246.47, 2.0)),
            Self::CaCl2Dihydrate => Ok((147.01, 2.0)),
            Self::CalciumGluconate => Ok((430.37, 2.0)),
            Self::Custom {
                molecular_weight,
                valence,
            } => {
                let mw = validate_positive("molecular_weight", molecular_weight)?;
                if valence == 0 {
                    return Err(ClinicalError::NonPositiveValue {
                        field: "valence",
                        value: 0.0,
                    });
                }
                Ok((mw, f64::from(valence)))
            }
        }
    }

    pub fn mg_to_mmol(self, mg: f64) -> Result<f64, ClinicalError> {
        let valid_mg = validate_positive("salt_mg", mg)?;
        let (mw, _) = self.properties()?;
        Ok(valid_mg / mw)
    }

    pub fn mmol_to_mg(self, mmol: f64) -> Result<f64, ClinicalError> {
        let valid_mmol = validate_positive("salt_mmol", mmol)?;
        let (mw, _) = self.properties()?;
        Ok(valid_mmol * mw)
    }

    pub fn mg_to_meq(self, mg: f64) -> Result<f64, ClinicalError> {
        let mmol = self.mg_to_mmol(mg)?;
        let (_, z) = self.properties()?;
        Ok(mmol * z)
    }

    pub fn meq_to_mg(self, meq: f64) -> Result<f64, ClinicalError> {
        let valid_meq = validate_positive("salt_meq", meq)?;
        let (mw, z) = self.properties()?;
        Ok((valid_meq / z) * mw)
    }

    pub fn grams_to_meq(self, grams: f64) -> Result<f64, ClinicalError> {
        self.mg_to_meq(grams * 1000.0)
    }

    pub fn meq_to_grams(self, meq: f64) -> Result<f64, ClinicalError> {
        Ok(self.meq_to_mg(meq)? / 1000.0)
    }

    pub fn mmol_to_meq(self, mmol: f64) -> Result<f64, ClinicalError> {
        let valid_mmol = validate_positive("salt_mmol", mmol)?;
        let (_, z) = self.properties()?;
        Ok(valid_mmol * z)
    }

    pub fn meq_to_mmol(self, meq: f64) -> Result<f64, ClinicalError> {
        let valid_meq = validate_positive("salt_meq", meq)?;
        let (_, z) = self.properties()?;
        Ok(valid_meq / z)
    }
}

// ── กลุ่มที่ 4: ค่าแล็บทางคลินิก (Conventional <-> SI Units) ────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LabAnalyte {
    Creatinine,
    Glucose,
    Bun,
    Calcium,
    Magnesium,
    Bilirubin,
    Albumin,
    MonovalentIon,
    Cholesterol,
    Triglycerides,
}

impl LabAnalyte {
    #[must_use]
    fn conv_to_si_factor(self) -> f64 {
        match self {
            Self::Creatinine => 88.4,
            Self::Glucose => 1.0 / 18.0182,
            Self::Bun => 0.357,
            Self::Calcium => 1.0 / 4.008,
            Self::Magnesium => 1.0 / 2.4305,
            Self::Bilirubin => 17.104,
            Self::Albumin => 10.0,
            Self::MonovalentIon => 1.0,
            Self::Cholesterol => 0.02586,
            Self::Triglycerides => 0.01129,
        }
    }

    pub fn conventional_to_si(self, value: f64) -> Result<f64, ClinicalError> {
        let valid = validate_positive("lab_conventional", value)?;
        Ok(valid * self.conv_to_si_factor())
    }

    pub fn si_to_conventional(self, value: f64) -> Result<f64, ClinicalError> {
        let valid = validate_positive("lab_si", value)?;
        Ok(valid / self.conv_to_si_factor())
    }
}

pub fn magnesium_mg_dl_to_meq_l(mg_dl: f64) -> Result<f64, ClinicalError> {
    let valid = validate_positive("mg_mg_dl", mg_dl)?;
    Ok(valid / 1.21525)
}

pub fn magnesium_meq_l_to_mg_dl(meq_l: f64) -> Result<f64, ClinicalError> {
    let valid = validate_positive("mg_meq_l", meq_l)?;
    Ok(valid * 1.21525)
}

// ── กลุ่มที่ 5: หน่วยฤทธิ์ทางชีวภาพ (Bio-activity / IU แบบแยก Type ตามยา) ─

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InsulinUnits(f64);

impl InsulinUnits {
    pub fn from_units(units: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_positive("insulin_units", units)?))
    }

    #[must_use]
    pub fn as_units(self) -> f64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HeparinUnits(f64);

impl HeparinUnits {
    pub fn from_units(units: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_positive("heparin_units", units)?))
    }

    #[must_use]
    pub fn as_units(self) -> f64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VitaminD(f64);

impl VitaminD {
    pub fn from_iu(iu: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_positive("vitamin_d_iu", iu)?))
    }

    pub fn from_mcg(mcg: f64) -> Result<Self, ClinicalError> {
        Self::from_iu(mcg * 40.0)
    }

    #[must_use]
    pub fn as_iu(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_mcg(self) -> f64 {
        self.0 / 40.0
    }
}
