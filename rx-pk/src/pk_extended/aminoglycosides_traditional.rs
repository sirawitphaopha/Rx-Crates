use super::{check_non_negative, check_positive, ExtendedPkError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TraditionalAminoglycoside {
    Gentamicin,
    Tobramycin,
    Amikacin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TraditionalAgIndication {
    GramNegativeStandard,
    GramNegativeSevere,
    GramPositiveSynergy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TraditionalAgInterval {
    Every8Hours,
    Every12Hours,
    Every24Hours,
    DoseByLevelsAfterLoading,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TraditionalAgPlan {
    pub drug: TraditionalAminoglycoside,
    pub indication: TraditionalAgIndication,
    pub loading_dose_mg: f64,
    pub maintenance_dose_mg: f64,
    pub interval: TraditionalAgInterval,
    pub target_peak_mg_l: (f64, f64),
    pub target_trough_max_mg_l: f64,
    pub clinical_guidance: &'static str,
}

pub fn plan_traditional_aminoglycoside(
    drug: TraditionalAminoglycoside,
    indication: TraditionalAgIndication,
    dosing_weight_kg: f64,
    crcl_ml_min: f64,
) -> Result<TraditionalAgPlan, ExtendedPkError> {
    let w = check_positive("dosing_weight_kg", dosing_weight_kg)?;
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;

    if indication == TraditionalAgIndication::GramPositiveSynergy
        && drug == TraditionalAminoglycoside::Amikacin
    {
        return Err(ExtendedPkError::InvalidClinicalCondition {
            reason: "Amikacin ไม่ใช่ยาทางเลือกมาตรฐานสำหรับ Gram-Positive Endocarditis Synergy (แนะนำใช้ Gentamicin 1 mg/kg q8h)",
        });
    }

    let (ld_mk, md_mk, round_step, peak_range, trough_max) = match (drug, indication) {
        (
            TraditionalAminoglycoside::Gentamicin | TraditionalAminoglycoside::Tobramycin,
            TraditionalAgIndication::GramPositiveSynergy,
        ) => (1.0, 1.0, 10.0, (3.0, 5.0), 1.0),
        (
            TraditionalAminoglycoside::Gentamicin | TraditionalAminoglycoside::Tobramycin,
            TraditionalAgIndication::GramNegativeStandard,
        ) => (2.0, 1.7, 10.0, (5.0, 8.0), 2.0),
        (
            TraditionalAminoglycoside::Gentamicin | TraditionalAminoglycoside::Tobramycin,
            TraditionalAgIndication::GramNegativeSevere,
        ) => (2.5, 2.0, 10.0, (8.0, 10.0), 2.0),
        (TraditionalAminoglycoside::Amikacin, TraditionalAgIndication::GramNegativeStandard) => {
            (7.5, 5.0, 50.0, (20.0, 25.0), 5.0)
        }
        (TraditionalAminoglycoside::Amikacin, TraditionalAgIndication::GramNegativeSevere) => {
            (7.5, 7.5, 50.0, (25.0, 35.0), 8.0)
        }
        (TraditionalAminoglycoside::Amikacin, TraditionalAgIndication::GramPositiveSynergy) => {
            unreachable!()
        }
    };

    let ld_mg = ((w * ld_mk) / round_step).round() * round_step;
    let md_mg = ((w * md_mk) / round_step).round() * round_step;

    let (interval, note) = if crcl >= 60.0 {
        (
            TraditionalAgInterval::Every8Hours,
            "CrCl >= 60 mL/min: ให้ทุก 8 ชม. แนะนำเจาะ Peak (หลังจบ Infusion 30 นาที) และ Trough (ก่อนมื้อที่ 4 ประมาณ 30 นาที)",
        )
    } else if crcl >= 40.0 {
        (
            TraditionalAgInterval::Every12Hours,
            "CrCl 40–59 mL/min: ยืดระยะห่างเป็นทุก 12 ชม. และเจาะติดตาม Peak/Trough ก่อนมื้อที่ 3–4",
        )
    } else if crcl >= 20.0 {
        (
            TraditionalAgInterval::Every24Hours,
            "CrCl 20–39 mL/min: ยืดระยะห่างเป็นทุก 24 ชม. และติดตาม SCr กับระดับ Trough อย่างใกล้ชิด",
        )
    } else {
        (
            TraditionalAgInterval::DoseByLevelsAfterLoading,
            "CrCl < 20 mL/min: ให้เฉพาะ Loading Dose ครั้งแรก แล้วเจาะระดับยาที่ 24 ชม. (ให้มื้อถัดไปเมื่อระดับยาลงต่ำกว่าเกณฑ์ Trough เพื่อป้องกันพิษต่อไตและหู)",
        )
    };

    Ok(TraditionalAgPlan {
        drug,
        indication,
        loading_dose_mg: ld_mg.max(round_step),
        maintenance_dose_mg: md_mg.max(round_step),
        interval,
        target_peak_mg_l: peak_range,
        target_trough_max_mg_l: trough_max,
        clinical_guidance: note,
    })
}
