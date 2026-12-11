use super::{check_positive, HadExtError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IvCalciumSalt {
    CalciumChloride10Pct,
    CalciumGluconate10Pct,
}

impl IvCalciumSalt {
    #[must_use]
    pub fn elemental_ca_mg_per_gram(self) -> f64 {
        match self {
            Self::CalciumChloride10Pct => 272.0,
            Self::CalciumGluconate10Pct => 93.0,
        }
    }

    #[must_use]
    pub fn meq_per_gram(self) -> f64 {
        match self {
            Self::CalciumChloride10Pct => 13.6,
            Self::CalciumGluconate10Pct => 4.65,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CalciumSaltEquivalence {
    pub elemental_calcium_mg: f64,
    pub calcium_meq: f64,
    pub calcium_mmol: f64,
    pub cacl2_10pct_grams: f64,
    pub cacl2_10pct_ml: f64,
    pub cagluconate_10pct_grams: f64,
    pub cagluconate_10pct_ml: f64,
    pub safety_warning: &'static str,
}

pub fn convert_iv_calcium_salt(
    salt: IvCalciumSalt,
    volume_10pct_ml: f64,
    has_central_line: bool,
) -> Result<CalciumSaltEquivalence, HadExtError> {
    let vol = check_positive("volume_10pct_ml", volume_10pct_ml)?;

    if salt == IvCalciumSalt::CalciumChloride10Pct && !has_central_line {
        return Err(HadExtError::SafetyViolation {
            drug_name: "10% Calcium Chloride",
            reason: "ห้ามให้ 10% CaCl2 ผ่าน Peripheral Line (Vesicant รุนแรง เสี่ยงเนื้อตายหากรั่วซึม — เว้นแต่ภาวะ Cardiac Arrest)! เปลี่ยนเป็น 10% Calcium Gluconate ในขนาด 3 เท่าแทน",
        });
    }

    let grams = vol / 10.0;
    let elem_mg = grams * salt.elemental_ca_mg_per_gram();
    let meq = grams * salt.meq_per_gram();
    let mmol = meq / 2.0;

    let cacl2_g = elem_mg / IvCalciumSalt::CalciumChloride10Pct.elemental_ca_mg_per_gram();
    let cagluc_g = elem_mg / IvCalciumSalt::CalciumGluconate10Pct.elemental_ca_mg_per_gram();

    Ok(CalciumSaltEquivalence {
        elemental_calcium_mg: elem_mg,
        calcium_meq: meq,
        calcium_mmol: mmol,
        cacl2_10pct_grams: cacl2_g,
        cacl2_10pct_ml: cacl2_g * 10.0,
        cagluconate_10pct_grams: cagluc_g,
        cagluconate_10pct_ml: cagluc_g * 10.0,
        safety_warning: "10% CaCl2 มี Elemental Calcium มากกว่า 10% Ca Gluconate ~3 เท่า! ห้ามผสมร่วมสายกับ NaHCO3 หรือ Phosphate (ตกตะกอนทันที) และระวัง Digoxin Toxicity",
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BicarbonateDeficitResult {
    pub total_deficit_meq: f64,
    pub initial_half_dose_meq: f64,
    pub initial_half_volume_7_5pct_ml: f64,
    pub initial_half_volume_8_4pct_ml: f64,
    pub clinical_guidance: &'static str,
}

pub fn calculate_bicarbonate_deficit(
    weight_kg: f64,
    current_hco3_meq_l: f64,
    target_hco3_meq_l: f64,
) -> Result<BicarbonateDeficitResult, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let curr = check_positive("current_hco3_meq_l", current_hco3_meq_l)?;
    let targ = check_positive("target_hco3_meq_l", target_hco3_meq_l)?;

    if targ <= curr {
        return Err(HadExtError::OutOfRange {
            field: "target_hco3_meq_l (must exceed current_hco3)",
            value: targ,
            min: curr + 0.1,
            max: 24.0,
        });
    }

    let total_meq = 0.5 * w * (targ - curr);
    let half_meq = total_meq / 2.0;

    Ok(BicarbonateDeficitResult {
        total_deficit_meq: total_meq,
        initial_half_dose_meq: half_meq,
        initial_half_volume_7_5pct_ml: half_meq / 0.892,
        initial_half_volume_8_4pct_ml: half_meq,
        clinical_guidance: "แนะนำให้ทดแทนเพียง 50% แรกใน 4–8 ชม. แล้วเจาะ ABG/Electrolyte ซ้ำ (หลีกเลี่ยงการแก้จน HCO3 ปกติทันทีเพราะเสี่ยง Overshoot Alkalosis, Hypernatremia, Hypokalemia และ Paradoxical CNS Acidosis)",
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IvPhosphateSalt {
    PotassiumPhosphate,
    SodiumPhosphate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct IvPhosphatePlan {
    pub recommended_salt: IvPhosphateSalt,
    pub recommended_dose_mmol: f64,
    pub accompanying_cation_meq: f64,
    pub min_safe_infusion_hours: f64,
    pub infusion_rate_mmol_per_hr: f64,
    pub clinical_guidance: &'static str,
}

pub fn plan_iv_phosphate_replacement(
    weight_kg: f64,
    serum_phosphate_mg_dl: f64,
    serum_k_meq_l: f64,
    crcl_ml_min: f64,
) -> Result<IvPhosphatePlan, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let phos = check_positive("serum_phosphate_mg_dl", serum_phosphate_mg_dl)?;
    let k = check_positive("serum_k_meq_l", serum_k_meq_l)?;
    let crcl = check_positive("crcl_ml_min", crcl_ml_min)?;

    if phos >= 2.5 {
        return Err(HadExtError::OutOfRange {
            field: "serum_phosphate_mg_dl (IV replacement for < 2.5 mg/dL)",
            value: phos,
            min: 0.1,
            max: 2.49,
        });
    }

    let mut mmol_per_kg = if phos < 1.0 {
        0.64
    } else if phos < 2.0 {
        0.32
    } else {
        0.16
    };
    if crcl < 30.0 {
        mmol_per_kg *= 0.5;
    }

    let raw_mmol = (w * mmol_per_kg).clamp(9.0, 45.0);
    let practical_mmol = ((raw_mmol / 3.0).round() * 3.0).max(9.0);

    let (salt, cation_meq) = if k < 4.0 {
        (IvPhosphateSalt::PotassiumPhosphate, practical_mmol * 1.47)
    } else {
        (IvPhosphateSalt::SodiumPhosphate, practical_mmol * 1.33)
    };

    let hours_by_phos = (practical_mmol / 7.5).ceil();
    let hours_by_k = if salt == IvPhosphateSalt::PotassiumPhosphate {
        (cation_meq / 10.0).ceil()
    } else {
        0.0
    };
    let safe_hours = hours_by_phos.max(hours_by_k).max(4.0);

    let guidance = if crcl < 30.0 {
        "CrCl < 30 mL/min: ลดขนาด IV Phosphate ลง 50%! ห้ามให้ร่วมสายกับ Calcium หรือ Magnesium (ตกตะกอนทันที) และติดตาม Serum Phos/Ca/K ซ้ำหลังหยด 2–4 ชม."
    } else {
        "หยด IV Phosphate ช้าๆ (<= 7.5 mmol/hr, นาน 4–6 ชม.) เพื่อป้องกัน Hypocalcemia, หัวใจเต้นผิดจังหวะ และการตกตะกอนของ Calcium-Phosphate (ห้ามผสมใน LRS หรือสายที่มี Calcium)"
    };

    Ok(IvPhosphatePlan {
        recommended_salt: salt,
        recommended_dose_mmol: practical_mmol,
        accompanying_cation_meq: cation_meq,
        min_safe_infusion_hours: safe_hours,
        infusion_rate_mmol_per_hr: practical_mmol / safe_hours,
        clinical_guidance: guidance,
    })
}
