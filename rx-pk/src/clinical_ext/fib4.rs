use super::{check_positive, ClinicalExtError, EnzymeActivityUnit, PlateletUnit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LiverDiseaseType {
    Masld,
    NonMasld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Fib4RiskCategory {
    LowRisk,
    Indeterminate,
    HighRisk,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Fib4Input {
    pub disease_type: LiverDiseaseType,
    pub age_years: f64,
    pub platelets: f64,
    pub platelet_unit: PlateletUnit,
    pub ast: f64,
    pub alt: f64,
    pub enzyme_unit: EnzymeActivityUnit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Fib4Result {
    pub fib4_score: f64,
    pub risk_category: Fib4RiskCategory,
    pub cutoffs_used: (f64, f64),
    pub age_under_35_caution: bool,
    pub clinical_guidance: &'static str,
}

pub fn calculate_fib4(input: &Fib4Input) -> Result<Fib4Result, ClinicalExtError> {
    let age = check_positive("age_years", input.age_years)?;
    if age > 130.0 {
        return Err(ClinicalExtError::OutOfRange {
            field: "age_years",
            value: age,
            min: 1.0,
            max: 130.0,
        });
    }
    let plt_10e9 = input.platelet_unit.to_billion_per_l(input.platelets)?;
    let ast_u_l = input.enzyme_unit.to_u_per_l(input.ast)?;
    let alt_u_l = input.enzyme_unit.to_u_per_l(input.alt)?;

    let score = (age * ast_u_l) / (plt_10e9 * alt_u_l.sqrt());

    let (low_cut, high_cut) = match input.disease_type {
        LiverDiseaseType::Masld => {
            if age >= 65.0 {
                (2.00, 2.67)
            } else {
                (1.30, 2.67)
            }
        }
        LiverDiseaseType::NonMasld => (1.45, 3.25),
    };

    let (cat, guidance) = if score < low_cut {
        (
            Fib4RiskCategory::LowRisk,
            "Low Risk: ความเสี่ยงต่ำต่อพังผืดตับระยะลุกลาม (Advanced Fibrosis) แนะนำควบคุมปัจจัยเสี่ยงและประเมิน FIB-4 ซ้ำใน 1–3 ปี",
        )
    } else if score <= high_cut {
        (
            Fib4RiskCategory::Indeterminate,
            "Indeterminate Risk: ผลก้ำกึ่ง — แนะนำส่งตรวจประเมินพังผืดตับขั้นที่สอง เช่น Vibration-Controlled Transient Elastography (FibroScan) หรือ ELF test",
        )
    } else {
        (
            Fib4RiskCategory::HighRisk,
            "High Risk: ความเสี่ยงสูงต่อพังผืดตับระยะลุกลาม (F3–F4) / ตับแข็ง — แนะนำส่งต่ออายุรแพทย์ทางเดินอาหารและตับเพื่อยืนยันและคัดกรองภาวะแทรกซ้อน",
        )
    };

    Ok(Fib4Result {
        fib4_score: score,
        risk_category: cat,
        cutoffs_used: (low_cut, high_cut),
        age_under_35_caution: age < 35.0,
        clinical_guidance: guidance,
    })
}
