use super::{check_positive, HadExtError};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct VasopressinPlan {
    pub dose_units_per_min: f64,
    pub bag_conc_units_per_ml: f64,
    pub pump_rate_ml_per_hr: f64,
    pub exceeds_standard_ceiling: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_vasopressin_iv(
    dose_units_per_min: f64,
    bag_conc_units_per_ml: f64,
) -> Result<VasopressinPlan, HadExtError> {
    let u_min = check_positive("dose_units_per_min", dose_units_per_min)?;
    let conc = check_positive("bag_conc_units_per_ml", bag_conc_units_per_ml)?;

    let pump_rate = (u_min * 60.0) / conc;
    let exceeds = u_min > 0.04 + 1e-6;
    let guidance = if exceeds {
        "เตือน! Vasopressin > 0.04 units/min เสี่ยงภาวะขาดเลือดปลายมือปลายเท้า ลำไส้ และกล้ามเนื้อหัวใจ (Ischemia) — ขนาดมาตรฐาน Septic Shock คือ 0.03 units/min แบบไม่ปรับไตเตรต"
    } else {
        "Vasopressin (Fixed-dose 0.03 units/min ร่วมกับ Norepinephrine): แนะนำบริหารผ่าน Central Line เฝ้าระวังปลายมือปลายเท้าคล้ำและภาวะ Hyponatremia"
    };

    Ok(VasopressinPlan {
        dose_units_per_min: u_min,
        bag_conc_units_per_ml: conc,
        pump_rate_ml_per_hr: pump_rate,
        exceeds_standard_ceiling: exceeds,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct DexmedetomidinePlan {
    pub dose_mcg_per_kg_hr: f64,
    pub maintenance_pump_rate_ml_per_hr: f64,
    pub optional_loading_mcg: f64,
    pub exceeds_standard_max: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_dexmedetomidine_iv(
    weight_kg: f64,
    dose_mcg_per_kg_hr: f64,
) -> Result<DexmedetomidinePlan, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let dose = check_positive("dose_mcg_per_kg_hr", dose_mcg_per_kg_hr)?;

    let mcg_per_hr = w * dose;
    let pump_rate = mcg_per_hr / 4.0;
    let exceeds = dose > 1.5 + 1e-6;

    let guidance = if exceeds {
        "เตือน! Dexmedetomidine > 1.5 mcg/kg/hr เกินช่วงมาตรฐาน ICU (0.2–1.5 mcg/kg/hr) เสี่ยงหัวใจเต้นช้ารุนแรง (Bradycardia) และความดันตก"
    } else {
        "Dexmedetomidine (4 mcg/mL; ช่วง ICU 0.2–1.5 mcg/kg/hr): มักข้าม Loading Dose ในผู้ป่วยวิกฤตเพื่อลดความเสี่ยง Hypotension และ Bradycardia ติดตาม RASS, HR และ BP ต่อเนื่อง"
    };

    Ok(DexmedetomidinePlan {
        dose_mcg_per_kg_hr: dose,
        maintenance_pump_rate_ml_per_hr: pump_rate,
        optional_loading_mcg: w * 1.0,
        exceeds_standard_max: exceeds,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LidocaineIvPlan {
    pub loading_dose_mg: f64,
    pub recommended_rate_mg_per_min: f64,
    pub pump_rate_ml_per_hr: f64,
    pub reduced_50pct_for_chf_or_liver: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_lidocaine_iv(
    weight_kg: f64,
    desired_rate_mg_per_min: f64,
    bag_conc_mg_per_ml: f64,
    has_chf_shock_or_cirrhosis: bool,
) -> Result<LidocaineIvPlan, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let raw_rate = check_positive("desired_rate_mg_per_min", desired_rate_mg_per_min)?;
    let conc = check_positive("bag_conc_mg_per_ml", bag_conc_mg_per_ml)?;

    let final_rate = if has_chf_shock_or_cirrhosis {
        raw_rate * 0.5
    } else {
        raw_rate
    };
    let pump_rate = (final_rate * 60.0) / conc;
    let ld = (w * 1.0).min(100.0);

    let guidance = if has_chf_shock_or_cirrhosis {
        "CHF / Shock / ตับแข็ง: ลดอัตรา Maintenance Lidocaine ลง 50% อัตโนมัติ (สูงสุด <= 2 mg/min) เพราะการไหลเวียนเลือดไปตับลดลง เสี่ยงพิษต่อสมอง (ชัก/สับสน/หูอื้อ) และหัวใจ"
    } else {
        "Lidocaine IV: Loading 1–1.5 mg/kg IV (ซ้ำ 0.5–0.75 mg/kg ทุก 5–10 นาที รวมไม่เกิน 3 mg/kg) -> Maintenance 1–4 mg/min ติดตาม EKG และอาการพิษต่อ CNS"
    };

    Ok(LidocaineIvPlan {
        loading_dose_mg: ld,
        recommended_rate_mg_per_min: final_rate,
        pump_rate_ml_per_hr: pump_rate,
        reduced_50pct_for_chf_or_liver: has_chf_shock_or_cirrhosis,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NitroprussidePlan {
    pub dose_mcg_per_kg_min: f64,
    pub pump_rate_ml_per_hr: f64,
    pub cyanide_toxicity_warning: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_nitroprusside_iv(
    weight_kg: f64,
    dose_mcg_per_kg_min: f64,
    bag_conc_mcg_per_ml: f64,
    infusion_hours: f64,
) -> Result<NitroprussidePlan, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let dose = check_positive("dose_mcg_per_kg_min", dose_mcg_per_kg_min)?;
    let conc = check_positive("bag_conc_mcg_per_ml", bag_conc_mcg_per_ml)?;
    let hrs = check_positive("infusion_hours", infusion_hours)?;

    if dose > 10.0 {
        return Err(HadExtError::SafetyViolation {
            drug_name: "Sodium Nitroprusside",
            reason: "ห้ามให้ Sodium Nitroprusside เกิน 10 mcg/kg/min (และขนาด 10 mcg/kg/min ให้ได้ไม่เกิน 10 นาทีเพราะเสี่ยง Cyanide Toxicity ถึงชีวิต)",
        });
    }

    let pump_rate = (dose * w * 60.0) / conc;
    let cyanide_warn = dose > 2.0 || hrs > 48.0;

    let guidance = if cyanide_warn {
        "เตือน Cyanide/Thiocyanate Toxicity (> 2 mcg/kg/min หรือหยดนาน > 48 ชม.)! ห่อถุงและสายกันแสง ตรวจติดตาม Lactate / Metabolic Acidosis และเตรียม Hydroxocobalamin หรือ Sodium Thiosulfate"
    } else {
        "Sodium Nitroprusside (0.3–2 mcg/kg/min): ต้องห่อถุงยาป้องกันแสงเสมอ (สลายเป็น Cyanide เมื่อโดนแสง) และติดตาม BP ผ่าน Arterial Line"
    };

    Ok(NitroprussidePlan {
        dose_mcg_per_kg_min: dose,
        pump_rate_ml_per_hr: pump_rate,
        cyanide_toxicity_warning: cyanide_warn,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NmbaAgent {
    Succinylcholine,
    Rocuronium,
    Cisatracurium,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NmbaPlan {
    pub agent: NmbaAgent,
    pub weight_basis_used: &'static str,
    pub intubation_bolus_mg: f64,
    pub icu_infusion_range_mcg_kg_min: Option<(f64, f64)>,
    pub mandatory_sedation_warning: &'static str,
    pub clinical_guidance: &'static str,
}

pub fn plan_nmba_dosing(
    agent: NmbaAgent,
    actual_weight_kg: f64,
    ibw_kg: f64,
    is_rapid_sequence_intubation: bool,
) -> Result<NmbaPlan, HadExtError> {
    let abw = check_positive("actual_weight_kg", actual_weight_kg)?;
    let ibw = check_positive("ibw_kg", ibw_kg)?;
    let sed_warn = "คำเตือนสูงสุด (HIGH-ALERT): ยาหย่อนกล้ามเนื้อไม่มีฤทธิ์ทำให้หลับหรือลดปวด! ต้องให้ Sedation + Analgesia ให้เพียงพอก่อนบริหารยาและเตรียมเครื่องช่วยหายใจให้พร้อมเสมอ";

    let plan = match agent {
        NmbaAgent::Succinylcholine => NmbaPlan {
            agent,
            weight_basis_used: "Actual Body Weight (TBW)",
            intubation_bolus_mg: (abw * 1.5).round(),
            icu_infusion_range_mcg_kg_min: None,
            mandatory_sedation_warning: sed_warn,
            clinical_guidance: "Succinylcholine 1–1.5 mg/kg (Actual BW): ห้ามใช้ในภาวะ Hyperkalemia (K+ > 5.5), แผลไฟไหม้/อุบัติเหตุรุนแรง > 24–48 ชม., Crush Injury หรือประวัติ Malignant Hyperthermia",
        },
        NmbaAgent::Rocuronium => {
            let mk = if is_rapid_sequence_intubation { 1.2 } else { 0.6 };
            NmbaPlan {
                agent,
                weight_basis_used: "Ideal Body Weight (IBW)",
                intubation_bolus_mg: (ibw * mk).round(),
                icu_infusion_range_mcg_kg_min: Some((8.0, 12.0)),
                mandatory_sedation_warning: sed_warn,
                clinical_guidance: "Rocuronium (IBW: 0.6 mg/kg ปกติ / 1.2 mg/kg RSI): มียาแก้ฤทธิ์เฉพาะคือ Sugammadex (2–16 mg/kg) ระวังยาออกฤทธิ์นานขึ้นในผู้ป่วยตับวาย",
            }
        }
        NmbaAgent::Cisatracurium => NmbaPlan {
            agent,
            weight_basis_used: "Ideal Body Weight (IBW)",
            intubation_bolus_mg: (ibw * 0.2).round(),
            icu_infusion_range_mcg_kg_min: Some((1.0, 3.0)),
            mandatory_sedation_warning: sed_warn,
            clinical_guidance: "Cisatracurium (IBW: Bolus 0.15–0.2 mg/kg -> ICU ARDS Infusion 1–3 mcg/kg/min): สลายตัวผ่าน Hofmann Elimination จึงเป็นยาทางเลือกหลักในผู้ป่วยไตวาย/ตับวาย (ติดตาม Train-of-Four)",
        },
    };

    Ok(plan)
}
