use super::{ClinicalExtError, ExtSex, IronUnit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TsatCategory {
    LowIronDeficiency,
    Normal,
    HighIronOverloadSuspected,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TsatResult {
    pub serum_iron_mcg_dl: f64,
    pub tibc_mcg_dl: f64,
    pub tsat_percent: f64,
    pub category: TsatCategory,
    pub clinical_guidance: &'static str,
}

pub fn calculate_tsat(
    serum_iron: f64,
    iron_unit: IronUnit,
    tibc: f64,
    tibc_unit: IronUnit,
    sex: Option<ExtSex>,
) -> Result<TsatResult, ClinicalExtError> {
    let iron_mcg_dl = iron_unit.to_mcg_dl(serum_iron)?;
    let tibc_mcg_dl = tibc_unit.to_mcg_dl(tibc)?;

    let tsat_pct = (iron_mcg_dl / tibc_mcg_dl) * 100.0;
    let high_cutoff = match sex {
        Some(ExtSex::Female) => 40.0,
        Some(ExtSex::Male) | None => 45.0,
    };

    let (cat, guidance) = if tsat_pct < 20.0 {
        (
            TsatCategory::LowIronDeficiency,
            "Low TSAT (< 20%): สอดคล้องกับภาวะขาดธาตุเหล็ก (Iron Deficiency) — แนะนำประเมินร่วมกับ Serum Ferritin และ CBC",
        )
    } else if tsat_pct >= high_cutoff {
        (
            TsatCategory::HighIronOverloadSuspected,
            "High TSAT (>= 45% ชาย หรือ >= 40% หญิง): สงสัยภาวะธาตุเหล็กเกิน (Iron Overload / Hemochromatosis) — แนะนำตรวจ Serum Ferritin ซ้ำและประเมินสาเหตุ",
        )
    } else {
        (
            TsatCategory::Normal,
            "Normal TSAT (20–45%): อยู่ในช่วงปกติ ควรแปลผลร่วมกับ Serum Ferritin และบริบททางคลินิก",
        )
    };

    Ok(TsatResult {
        serum_iron_mcg_dl: iron_mcg_dl,
        tibc_mcg_dl,
        tsat_percent: tsat_pct,
        category: cat,
        clinical_guidance: guidance,
    })
}
