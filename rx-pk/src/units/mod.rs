use crate::error::ClinicalError;

const CM_PER_INCH: f64 = 2.54;
const KG_PER_LB: f64 = 0.453_592_37;
const UMOL_L_PER_MG_DL: f64 = 88.4;

/// ฟังก์ชันช่วยตรวจสอบความถูกต้องและขอบเขตของค่าตัวเลขทางสรีรวิทยา
fn validate_range(
    field: &'static str,
    value: f64,
    min: f64,
    max: f64,
) -> Result<f64, ClinicalError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ClinicalError::NonPositiveValue { field, value });
    }
    if value < min || value > max {
        return Err(ClinicalError::OutOfRange {
            field,
            value,
            min,
            max,
        });
    }
    Ok(value)
}

/// ฟังก์ชันช่วยตรวจสอบค่าบวกทั่วไปสำหรับระบบแปลงหน่วย
fn validate_positive(field: &'static str, value: f64) -> Result<f64, ClinicalError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ClinicalError::NonPositiveValue { field, value });
    }
    Ok(value)
}

/// เพศทางชีววิทยาสำหรับการคำนวณสมการทางคลินิก
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Sex {
    Male,
    Female,
}

/// อายุ (เก็บภายในเป็นหน่วย ปี)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Age(f64);

impl Age {
    pub fn from_years(years: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("age_years", years, 0.01, 130.0)?))
    }

    #[must_use]
    pub fn as_years(self) -> f64 {
        self.0
    }
}

/// มวล / น้ำหนักตัว (เก็บภายในเป็นหน่วย กิโลกรัม)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Mass(f64);

impl Mass {
    pub fn from_kg(kg: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("mass_kg", kg, 0.3, 500.0)?))
    }

    pub fn from_lbs(lbs: f64) -> Result<Self, ClinicalError> {
        Self::from_kg(lbs * KG_PER_LB)
    }

    #[must_use]
    pub fn as_kg(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_lbs(self) -> f64 {
        self.0 / KG_PER_LB
    }
}

/// ส่วนสูง (เก็บภายในเป็นหน่วย เซนติเมตร)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Height(f64);

impl Height {
    pub fn from_cm(cm: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("height_cm", cm, 30.0, 275.0)?))
    }

    pub fn from_inches(inches: f64) -> Result<Self, ClinicalError> {
        Self::from_cm(inches * CM_PER_INCH)
    }

    #[must_use]
    pub fn as_cm(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_m(self) -> f64 {
        self.0 / 100.0
    }

    #[must_use]
    pub fn as_inches(self) -> f64 {
        self.0 / CM_PER_INCH
    }
}

/// ปริมาตรของเหลว/สารน้ำ (เก็บภายในเป็นหน่วย มิลลิลิตร: mL)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Volume(f64);

impl Volume {
    pub fn from_ml(ml: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_positive("volume_ml", ml)?))
    }

    pub fn from_liters(liters: f64) -> Result<Self, ClinicalError> {
        Self::from_ml(liters * 1000.0)
    }

    pub fn from_microliters(ul: f64) -> Result<Self, ClinicalError> {
        Self::from_ml(ul / 1000.0)
    }

    pub fn from_teaspoons(tsp: f64) -> Result<Self, ClinicalError> {
        Self::from_ml(tsp * 5.0)
    }

    pub fn from_tablespoons(tbsp: f64) -> Result<Self, ClinicalError> {
        Self::from_ml(tbsp * 15.0)
    }

    pub fn from_fluid_oz(fl_oz: f64) -> Result<Self, ClinicalError> {
        Self::from_ml(fl_oz * 30.0)
    }

    #[must_use]
    pub fn as_ml(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_liters(self) -> f64 {
        self.0 / 1000.0
    }

    #[must_use]
    pub fn as_microliters(self) -> f64 {
        self.0 * 1000.0
    }

    #[must_use]
    pub fn as_teaspoons(self) -> f64 {
        self.0 / 5.0
    }

    #[must_use]
    pub fn as_tablespoons(self) -> f64 {
        self.0 / 15.0
    }

    #[must_use]
    pub fn as_fluid_oz(self) -> f64 {
        self.0 / 30.0
    }
}

/// ค่า Serum Creatinine (เก็บภายในเป็นหน่วย mg/dL)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SerumCreatinine(f64);

impl SerumCreatinine {
    pub fn from_mg_dl(mg_dl: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("scr_mg_dl", mg_dl, 0.05, 30.0)?))
    }

    pub fn from_umol_l(umol_l: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_dl(umol_l / UMOL_L_PER_MG_DL)
    }

    #[must_use]
    pub fn as_mg_dl(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_umol_l(self) -> f64 {
        self.0 * UMOL_L_PER_MG_DL
    }
}

/// ค่า Serum Cystatin C (เก็บภายในเป็นหน่วย mg/L ซึ่งเท่ากับ mcg/mL)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SerumCystatinC(f64);

impl SerumCystatinC {
    pub fn from_mg_l(mg_l: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("scys_mg_l", mg_l, 0.1, 15.0)?))
    }

    /// เทียบเท่ากับ mg/L ในทางคลินิก (1 mcg/mL == 1 mg/L)
    pub fn from_mcg_ml(mcg_ml: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_l(mcg_ml)
    }

    #[must_use]
    pub fn as_mg_l(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_mcg_ml(self) -> f64 {
        self.0
    }
}

/// ค่า Serum Albumin (เก็บภายในเป็นหน่วย g/dL)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Albumin(f64);

impl Albumin {
    pub fn from_g_dl(g_dl: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("albumin_g_dl", g_dl, 0.5, 8.0)?))
    }

    pub fn from_g_l(g_l: f64) -> Result<Self, ClinicalError> {
        Self::from_g_dl(g_l / 10.0)
    }

    #[must_use]
    pub fn as_g_dl(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_g_l(self) -> f64 {
        self.0 * 10.0
    }
}

/// ขนาดยา (เก็บภายในเป็นหน่วย มิลลิกรัม: mg)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Dose(f64);

impl Dose {
    pub fn from_mg(mg: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("dose_mg", mg, 0.0001, 200_000.0)?))
    }

    pub fn from_mcg(mcg: f64) -> Result<Self, ClinicalError> {
        Self::from_mg(mcg / 1000.0)
    }

    pub fn from_ng(ng: f64) -> Result<Self, ClinicalError> {
        Self::from_mg(ng / 1_000_000.0)
    }

    pub fn from_grams(grams: f64) -> Result<Self, ClinicalError> {
        Self::from_mg(grams * 1000.0)
    }

    #[must_use]
    pub fn as_mg(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_mcg(self) -> f64 {
        self.0 * 1000.0
    }

    #[must_use]
    pub fn as_ng(self) -> f64 {
        self.0 * 1_000_000.0
    }

    #[must_use]
    pub fn as_grams(self) -> f64 {
        self.0 / 1000.0
    }
}

/// ความเข้มข้นของยาในเลือด (เก็บภายในเป็นหน่วย mg/L ซึ่งเท่ากับ mcg/mL)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Concentration(f64);

impl Concentration {
    pub fn from_mg_l(mg_l: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("conc_mg_l", mg_l, 0.0001, 500.0)?))
    }

    /// เทียบเท่ากับ mg/L ในทางคลินิก (1 mcg/mL == 1 mg/L)
    pub fn from_mcg_ml(mcg_ml: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_l(mcg_ml)
    }

    /// หน่วย ng/mL หรือ mcg/L (เหมาะสำหรับยาที่มีระดับยาต่ำ เช่น Digoxin)
    pub fn from_ng_ml(ng_ml: f64) -> Result<Self, ClinicalError> {
        Self::from_mg_l(ng_ml / 1000.0)
    }

    #[must_use]
    pub fn as_mg_l(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_mcg_ml(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_ng_ml(self) -> f64 {
        self.0 * 1000.0
    }
}

/// ระยะเวลาทางเภสัชจลนศาสตร์ (เก็บภายในเป็นหน่วย ชั่วโมง: hours)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Hours(f64);

impl Hours {
    pub fn from_hours(hours: f64) -> Result<Self, ClinicalError> {
        Ok(Self(validate_range("hours", hours, 0.001, 720.0)?))
    }

    pub fn from_minutes(minutes: f64) -> Result<Self, ClinicalError> {
        Self::from_hours(minutes / 60.0)
    }

    #[must_use]
    pub fn as_hours(self) -> f64 {
        self.0
    }

    #[must_use]
    pub fn as_minutes(self) -> f64 {
        self.0 * 60.0
    }
}

// ------------------------------------------------------------------------
// SUBMODULE: COMPREHENSIVE PHARMACEUTICAL UNIT CONVERSION (5 GROUPS)
// ------------------------------------------------------------------------
pub mod convert;
