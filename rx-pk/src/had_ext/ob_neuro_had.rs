use super::{check_positive, HadExtError};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct OxytocinInductionPlan {
    pub dose_milliunits_per_min: f64,
    pub bag_conc_milliunits_per_ml: f64,
    pub pump_rate_ml_per_hr: f64,
    pub high_dose_tachysystole_warning: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_oxytocin_induction(
    dose_milliunits_per_min: f64,
    units_in_bag: f64,
    bag_volume_ml: f64,
) -> Result<OxytocinInductionPlan, HadExtError> {
    let mu_min = check_positive("dose_milliunits_per_min", dose_milliunits_per_min)?;
    let units = check_positive("units_in_bag", units_in_bag)?;
    let vol = check_positive("bag_volume_ml", bag_volume_ml)?;

    if mu_min > 40.0 {
        return Err(HadExtError::SafetyViolation {
            drug_name: "Oxytocin (Induction)",
            reason: "ห้ามให้ Oxytocin สำหรับชักนำการคลอดเกิน 40 mU/min (เสี่ยงมดลูกแตกและทารกขาดออกซิเจนรุนแรง!)",
        });
    }

    let conc_mu_ml = (units * 1_000.0) / vol;
    let pump_rate = (mu_min * 60.0) / conc_mu_ml;
    let high_warn = mu_min > 20.0 + 1e-6;

    let guidance = if high_warn {
        "เตือน High-Dose Oxytocin (> 20 mU/min)! ต้องประเมินการหดรัดตัวของมดลูกและเสียงหัวใจทารก (EFM) ต่อเนื่อง หากมี Tachysystole (> 5 ครั้ง/10 นาที) ให้หยุดยาทันที"
    } else {
        "Oxytocin Induction: ต้องหยดผ่าน Infusion Pump เท่านั้น (เริ่ม 1–2 mU/min ปรับเพิ่มทุก 30–40 นาที) และติดตาม EFM ต่อเนื่อง (ห้ามฉีด IV Push เด็ดขาด)"
    };

    Ok(OxytocinInductionPlan {
        dose_milliunits_per_min: mu_min,
        bag_conc_milliunits_per_ml: conc_mu_ml,
        pump_rate_ml_per_hr: pump_rate,
        high_dose_tachysystole_warning: high_warn,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StatusEpilepticusSecondLine {
    SodiumValproate,
    Levetiracetam,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct StatusEpilepticusLoadPlan {
    pub drug: StatusEpilepticusSecondLine,
    pub raw_dose_mg: f64,
    pub final_capped_dose_mg: f64,
    pub was_capped: bool,
    pub recommended_infusion_minutes: f64,
    pub clinical_guidance: &'static str,
}

pub fn plan_status_epilepticus_loading(
    drug: StatusEpilepticusSecondLine,
    weight_kg: f64,
) -> Result<StatusEpilepticusLoadPlan, HadExtError> {
    let w = check_positive("weight_kg", weight_kg)?;

    let (mk, cap, mins, guidance) = match drug {
        StatusEpilepticusSecondLine::SodiumValproate => (
            40.0,
            3_000.0,
            10.0,
            "Sodium Valproate IV 40 mg/kg (max 3,000 mg) หยดใน 10 นาที (<= 6 mg/kg/min): หลีกเลี่ยงในหญิงตั้งครรภ์ ผู้ป่วยโรคตับรุนแรง หรือสงสัย Urea Cycle Disorder",
        ),
        StatusEpilepticusSecondLine::Levetiracetam => (
            60.0,
            4_500.0,
            15.0,
            "Levetiracetam IV 60 mg/kg (max 4,500 mg) เจือจางใน NSS/D5W 100 mL หยดใน 10–15 นาที: ปลอดภัยต่อระบบหัวใจและตับ (ปรับ Maintenance Dose ตามค่า CrCl ภายหลัง)",
        ),
    };

    let raw = w * mk;
    let was_capped = raw > cap;
    let final_dose = raw.min(cap).round();

    Ok(StatusEpilepticusLoadPlan {
        drug,
        raw_dose_mg: raw,
        final_capped_dose_mg: final_dose,
        was_capped,
        recommended_infusion_minutes: mins,
        clinical_guidance: guidance,
    })
}
