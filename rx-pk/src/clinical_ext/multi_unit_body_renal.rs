use super::{
    check_positive, ClinicalExtError, CystatinCUnit, ExtSex, LengthUnit, WeightUnit,
};

const LB_PER_KG: f64 = 2.204_622_621_8;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MultiUnitEgfrCysResult {
    pub egfr_indexed_ml_per_min_173m2: f64,
    pub egfr_indexed_ml_per_sec_173m2: f64,
    pub bsa_m2: Option<f64>,
    pub egfr_deindexed_ml_per_min: Option<f64>,
    pub egfr_deindexed_ml_per_sec: Option<f64>,
}

pub fn ckd_epi_cys_2012_multi_unit(
    age_years: f64,
    sex: ExtSex,
    cystatin_c: f64,
    cys_unit: CystatinCUnit,
    height_and_weight: Option<(f64, LengthUnit, f64, WeightUnit)>,
) -> Result<MultiUnitEgfrCysResult, ClinicalExtError> {
    let age = check_positive("age_years", age_years)?;
    if !(18.0..=130.0).contains(&age) {
        return Err(ClinicalExtError::OutOfRange {
            field: "age_years (CKD-EPI Cystatin C requires >= 18y)",
            value: age,
            min: 18.0,
            max: 130.0,
        });
    }
    let scys = cys_unit.to_mg_l(cystatin_c)?;
    let sex_mult = match sex {
        ExtSex::Female => 0.932,
        ExtSex::Male => 1.0,
    };
    let ratio = scys / 0.8;
    let egfr = 133.0
        * ratio.min(1.0).powf(-0.499)
        * ratio.max(1.0).powf(-1.328)
        * 0.996_f64.powf(age)
        * sex_mult;

    let (bsa_opt, deidx_min, deidx_sec) = match height_and_weight {
        Some((h_val, h_unit, w_val, w_unit)) => {
            let h_cm = h_unit.to_cm(h_val)?;
            let w_kg = w_unit.to_kg(w_val)?;
            let bsa = ((h_cm * w_kg) / 3600.0).sqrt();
            let abs_min = egfr * (bsa / 1.73);
            (Some(bsa), Some(abs_min), Some(abs_min / 60.0))
        }
        None => (None, None, None),
    };

    Ok(MultiUnitEgfrCysResult {
        egfr_indexed_ml_per_min_173m2: egfr,
        egfr_indexed_ml_per_sec_173m2: egfr / 60.0,
        bsa_m2: bsa_opt,
        egfr_deindexed_ml_per_min: deidx_min,
        egfr_deindexed_ml_per_sec: deidx_sec,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct UpToDateIbwAdjBwResult {
    pub actual_weight_kg: f64,
    pub ibw_kg: f64,
    pub ibw_lb: f64,
    pub percent_of_ibw: f64,
    pub adjbw_kg: Option<f64>,
    pub adjbw_lb: Option<f64>,
    pub clinical_note: &'static str,
}

pub fn calculate_ibw_adjbw_uptodate(
    sex: ExtSex,
    height: f64,
    height_unit: LengthUnit,
    actual_weight: f64,
    weight_unit: WeightUnit,
) -> Result<UpToDateIbwAdjBwResult, ClinicalExtError> {
    let h_cm = height_unit.to_cm(height)?;
    let h_in = h_cm / 2.54;
    if h_in < 60.0 - 1e-6 {
        return Err(ClinicalExtError::HeightBelowStandard {
            height_cm: h_cm,
            min_cm: 152.4,
        });
    }
    let w_kg = weight_unit.to_kg(actual_weight)?;

    let base = match sex {
        ExtSex::Male => 50.0,
        ExtSex::Female => 45.5,
    };
    let ibw_kg = base + 2.3 * (h_in - 60.0);
    let pct_ibw = (w_kg / ibw_kg) * 100.0;

    let (adjbw_kg, note) = if w_kg < ibw_kg {
        (
            None,
            "Actual BW < IBW: AdjBW = N/A (แนะนำใช้น้ำหนักตัวจริง Actual Body Weight ในการคำนวณขนาดยาและ CrCl)",
        )
    } else if w_kg < ibw_kg * 1.20 {
        (
            None,
            "Actual BW อยู่ระหว่าง 100% ถึง < 120% ของ IBW: AdjBW = N/A ตามเกณฑ์ UpToDate (พิจารณาใช้ IBW หรือ Actual BW ตามชนิดยา)",
        )
    } else {
        let adj = ibw_kg + 0.4 * (w_kg - ibw_kg);
        (
            Some(adj),
            "Actual BW >= 120% ของ IBW: ใช้ AdjBW (Factor 0.4) สำหรับยาที่กระจายเข้าเนื้อเยื่อไขมันได้บางส่วน (เช่น Aminoglycosides, Daptomycin, Lidocaine, Cockcroft-Gault)",
        )
    };

    Ok(UpToDateIbwAdjBwResult {
        actual_weight_kg: w_kg,
        ibw_kg,
        ibw_lb: ibw_kg * LB_PER_KG,
        percent_of_ibw: pct_ibw,
        adjbw_kg,
        adjbw_lb: adjbw_kg.map(|a| a * LB_PER_KG),
        clinical_note: note,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BmiBasedIbwResult {
    pub sex: ExtSex,
    pub target_bmi_used: f64,
    pub ibw_kg: f64,
    pub ibw_lb: f64,
    pub ibw_stones_uk: f64,
    pub clinical_note: &'static str,
}

pub fn calculate_ibw_bmi_based(
    sex: ExtSex,
    height: f64,
    height_unit: LengthUnit,
) -> Result<BmiBasedIbwResult, ClinicalExtError> {
    let h_m = height_unit.to_meters(height)?;
    let target_bmi = match sex {
        ExtSex::Female => 21.5,
        ExtSex::Male => 23.0,
    };
    let ibw_kg = target_bmi * h_m * h_m;

    Ok(BmiBasedIbwResult {
        sex,
        target_bmi_used: target_bmi,
        ibw_kg,
        ibw_lb: WeightUnit::Pounds.from_kg(ibw_kg),
        ibw_stones_uk: WeightUnit::StonesUk.from_kg(ibw_kg),
        clinical_note: "คำนวณจากค่า BMI เป้าหมาย (หญิง 21.5, ชาย 23.0) สำหรับการประเมินน้ำหนักสุขภาพดีทั่วไป (สำหรับการปรับขนาดยาเฉพาะทาง แนะนำใช้ Devine IBW / AdjBW)",
    })
}
