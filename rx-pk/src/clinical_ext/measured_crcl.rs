use super::{check_positive, ClinicalExtError, CreatinineUnit, ExtSex, UrineVolumeUnit};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeasuredCrClInput {
    pub urine_creatinine: f64,
    pub urine_cr_unit: CreatinineUnit,
    pub serum_creatinine: f64,
    pub serum_cr_unit: CreatinineUnit,
    pub urine_volume: f64,
    pub urine_volume_unit: UrineVolumeUnit,
    pub collection_hours: f64,
    pub bsa_m2: Option<f64>,
    pub weight_kg_and_sex: Option<(f64, ExtSex)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UrineCollectionAdequacy {
    PossibleUnderCollection,
    Adequate,
    PossibleOverCollection,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeasuredCrClResult {
    pub crcl_ml_per_min: f64,
    pub crcl_ml_per_sec: f64,
    pub bsa_indexed_ml_per_min_173m2: Option<f64>,
    pub bsa_indexed_ml_per_sec_173m2: Option<f64>,
    pub urine_creatinine_mg_per_24h: f64,
    pub urine_creatinine_mg_per_kg_24h: Option<f64>,
    pub collection_adequacy: Option<UrineCollectionAdequacy>,
}

pub fn calculate_measured_crcl(
    input: &MeasuredCrClInput,
) -> Result<MeasuredCrClResult, ClinicalExtError> {
    let u_cr = input.urine_cr_unit.to_mg_dl(input.urine_creatinine)?;
    let s_cr = input.serum_cr_unit.to_mg_dl(input.serum_creatinine)?;
    let vol_ml = input.urine_volume_unit.to_ml(input.urine_volume)?;
    let hrs = check_positive("collection_hours", input.collection_hours)?;

    let mins = hrs * 60.0;
    let crcl_ml_min = (u_cr * vol_ml) / (s_cr * mins);
    let crcl_ml_sec = crcl_ml_min / 60.0;

    let (bsa_min, bsa_sec) = match input.bsa_m2 {
        Some(bsa_raw) => {
            let bsa = check_positive("bsa_m2", bsa_raw)?;
            let idx = crcl_ml_min * (1.73 / bsa);
            (Some(idx), Some(idx / 60.0))
        }
        None => (None, None),
    };

    let total_mg_24h = u_cr * (vol_ml / 100.0) * (24.0 / hrs);

    let (mg_kg_24h, adequacy) = match input.weight_kg_and_sex {
        Some((w_raw, sex)) => {
            let w = check_positive("weight_kg", w_raw)?;
            let per_kg = total_mg_24h / w;
            let (low, high) = match sex {
                ExtSex::Male => (20.0, 25.0),
                ExtSex::Female => (15.0, 20.0),
            };
            let adeq = if per_kg < low {
                UrineCollectionAdequacy::PossibleUnderCollection
            } else if per_kg > high {
                UrineCollectionAdequacy::PossibleOverCollection
            } else {
                UrineCollectionAdequacy::Adequate
            };
            (Some(per_kg), Some(adeq))
        }
        None => (None, None),
    };

    Ok(MeasuredCrClResult {
        crcl_ml_per_min: crcl_ml_min,
        crcl_ml_per_sec: crcl_ml_sec,
        bsa_indexed_ml_per_min_173m2: bsa_min,
        bsa_indexed_ml_per_sec_173m2: bsa_sec,
        urine_creatinine_mg_per_24h: total_mg_24h,
        urine_creatinine_mg_per_kg_24h: mg_kg_24h,
        collection_adequacy: adequacy,
    })
}
