use std::fmt;

/// ข้อผิดพลาดจากการตรวจสอบค่าทางคลินิกและหน่วยวัด
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum ClinicalError {
    /// ค่าตัวเลขต้องมากกว่าศูนย์ (เช่น น้ำหนัก, ส่วนสูง, SCr)
    NonPositiveValue { field: &'static str, value: f64 },
    /// ค่าอยู่นอกช่วงที่เป็นไปได้ทางสรีรวิทยา หรือค่าไม่ใช่ตัวเลข (NaN / Inf)
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    /// ส่วนสูงต่ำกว่าเกณฑ์มาตรฐานของสูตร (เช่น สูตร Devine IBW ใช้ได้เมื่อส่วนสูง >= 152.4 cm / 60 นิ้ว)
    HeightBelowStandard { height_cm: f64, min_cm: f64 },
    /// ข้อผิดพลาดเฉพาะทางเภสัชจลนศาสตร์ (เช่น เวลาเจาะเลือดไม่สมเหตุสมผล หรือระดับยา Trough สูงกว่า Peak)
    InvalidPkInput { reason: &'static str },
}

impl fmt::Display for ClinicalError {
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
            Self::HeightBelowStandard { height_cm, min_cm } => {
                write!(
                    f,
                    "ส่วนสูง {height_cm:.1} cm ต่ำกว่าเกณฑ์มาตรฐานของสูตร ({min_cm:.1} cm)"
                )
            }
            Self::InvalidPkInput { reason } => {
                write!(f, "ข้อมูลทางเภสัชจลนศาสตร์ไม่ถูกต้อง: {reason}")
            }
        }
    }
}

impl std::error::Error for ClinicalError {}
