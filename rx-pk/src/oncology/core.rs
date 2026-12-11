use super::{check_non_negative, check_positive, OncologyError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NeutropeniaGrade {
    Normal,
    Grade1,
    Grade2,
    Grade3,
    Grade4Severe,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AncResult {
    pub anc_cells_per_ul: f64,
    pub grade: NeutropeniaGrade,
    pub is_severe_neutropenia: bool,
}

pub fn calculate_anc(
    wbc_cells_per_ul: f64,
    neutrophils_percent: f64,
    bands_percent: f64,
) -> Result<AncResult, OncologyError> {
    let wbc = check_positive("wbc_cells_per_ul", wbc_cells_per_ul)?;
    let segs = check_non_negative("neutrophils_percent", neutrophils_percent)?;
    let bands = check_non_negative("bands_percent", bands_percent)?;

    if segs + bands > 100.0 + 1e-6 {
        return Err(OncologyError::OutOfRange {
            field: "neutrophils_percent + bands_percent",
            value: segs + bands,
            min: 0.0,
            max: 100.0,
        });
    }

    let anc = wbc * ((segs + bands) / 100.0);
    let grade = if anc >= 2_000.0 {
        NeutropeniaGrade::Normal
    } else if anc >= 1_500.0 {
        NeutropeniaGrade::Grade1
    } else if anc >= 1_000.0 {
        NeutropeniaGrade::Grade2
    } else if anc >= 500.0 {
        NeutropeniaGrade::Grade3
    } else {
        NeutropeniaGrade::Grade4Severe
    };

    Ok(AncResult {
        anc_cells_per_ul: anc,
        grade,
        is_severe_neutropenia: anc < 500.0,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PreChemoGateResult {
    pub anc_passed: bool,
    pub platelets_passed: bool,
    pub cleared_for_chemo: bool,
    pub min_anc_required: f64,
    pub min_platelets_required: f64,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_pre_chemo_gate(
    anc_cells_per_ul: f64,
    platelets_per_ul: f64,
    min_anc_override: Option<f64>,
    min_platelets_override: Option<f64>,
) -> Result<PreChemoGateResult, OncologyError> {
    let anc = check_non_negative("anc_cells_per_ul", anc_cells_per_ul)?;
    let plt = check_non_negative("platelets_per_ul", platelets_per_ul)?;
    let min_anc = match min_anc_override {
        Some(v) => check_positive("min_anc_override", v)?,
        None => 1_500.0,
    };
    let min_plt = match min_platelets_override {
        Some(v) => check_positive("min_platelets_override", v)?,
        None => 100_000.0,
    };

    let anc_ok = anc >= min_anc;
    let plt_ok = plt >= min_plt;
    let cleared = anc_ok && plt_ok;

    let guidance = if cleared {
        "ผ่านเกณฑ์โลหิตวิทยา (ANC และ Platelets อยู่ในเกณฑ์ปลอดภัย): สามารถดำเนินการเตรียมและบริหารยาเคมีบำบัดรอบนี้ได้"
    } else if !anc_ok && !plt_ok {
        "ชะลอรอบยา (HOLD CHEMO)! ทั้ง ANC และ Platelets ต่ำกว่าเกณฑ์ — ปรึกษาอายุรแพทย์มะเร็งวิทยาเพื่อเลื่อนรอบยา ลดขนาดยา หรือให้ G-CSF"
    } else if !anc_ok {
        "ชะลอรอบยา (HOLD CHEMO)! ANC ต่ำกว่าเกณฑ์ — เสี่ยง Febrile Neutropenia แนะนำเลื่อนรอบยา 1 สัปดาห์และตรวจ CBC ซ้ำ (พิจารณา G-CSF)"
    } else {
        "ชะลอรอบยา (HOLD CHEMO)! เกล็ดเลือด (Platelets) ต่ำกว่าเกณฑ์ — เสี่ยงภาวะเลือดออก แนะนำเลื่อนรอบยาและตรวจ CBC ซ้ำ"
    };

    Ok(PreChemoGateResult {
        anc_passed: anc_ok,
        platelets_passed: plt_ok,
        cleared_for_chemo: cleared,
        min_anc_required: min_anc,
        min_platelets_required: min_plt,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BsaChemoDoseResult {
    pub full_raw_dose_mg: f64,
    pub reduced_dose_mg: f64,
    pub capped_dose_mg: f64,
    pub practical_rounded_mg: f64,
    pub was_capped: bool,
    pub rounding_deviation_percent: f64,
    pub within_5_percent_band: bool,
}

pub fn calculate_bsa_chemo_dose(
    bsa_m2: f64,
    mg_per_m2: f64,
    reduction_percent: f64,
    hard_cap_mg: Option<f64>,
    rounding_step_mg: Option<f64>,
) -> Result<BsaChemoDoseResult, OncologyError> {
    let bsa = check_positive("bsa_m2", bsa_m2)?;
    if bsa > 4.0 {
        return Err(OncologyError::OutOfRange {
            field: "bsa_m2",
            value: bsa,
            min: 0.1,
            max: 4.0,
        });
    }
    let dose_m2 = check_positive("mg_per_m2", mg_per_m2)?;
    if !reduction_percent.is_finite() || !(0.0..=90.0).contains(&reduction_percent) {
        return Err(OncologyError::OutOfRange {
            field: "reduction_percent",
            value: reduction_percent,
            min: 0.0,
            max: 90.0,
        });
    }

    let full_raw = bsa * dose_m2;
    let reduced = full_raw * (1.0 - (reduction_percent / 100.0));

    let (capped, was_capped) = match hard_cap_mg {
        Some(cap_raw) => {
            let cap = check_positive("hard_cap_mg", cap_raw)?;
            if reduced > cap {
                (cap, true)
            } else {
                (reduced, false)
            }
        }
        None => (reduced, false),
    };

    let practical = match rounding_step_mg {
        Some(step_raw) => {
            let step = check_positive("rounding_step_mg", step_raw)?;
            let r = ((capped / step).round() * step).max(step);
            if let Some(cap) = hard_cap_mg {
                r.min(cap)
            } else {
                r
            }
        }
        None => capped,
    };

    let dev_pct = ((practical - capped) / capped) * 100.0;
    let within_5 = dev_pct.abs() <= 5.0 + 1e-6;

    Ok(BsaChemoDoseResult {
        full_raw_dose_mg: full_raw,
        reduced_dose_mg: reduced,
        capped_dose_mg: capped,
        practical_rounded_mg: practical,
        was_capped,
        rounding_deviation_percent: dev_pct,
        within_5_percent_band: within_5,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AnthracyclineAgent {
    Doxorubicin,
    Daunorubicin,
    Epirubicin,
    Idarubicin,
    Mitoxantrone,
}

impl AnthracyclineAgent {
    #[must_use]
    pub fn doxorubicin_equivalence_factor(self) -> f64 {
        match self {
            Self::Doxorubicin => 1.0,
            Self::Daunorubicin => 0.83,
            Self::Epirubicin => 0.67,
            Self::Idarubicin => 5.0,
            Self::Mitoxantrone => 4.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CardiotoxicityRiskLevel {
    WithinLimit,
    ApproachingLimit,
    ExceedsLifetimeLimit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct AnthracyclineCumulativeResult {
    pub prior_dox_equiv_mg_m2: f64,
    pub planned_dox_equiv_mg_m2: f64,
    pub total_dox_equiv_mg_m2: f64,
    pub lifetime_limit_mg_m2: f64,
    pub remaining_dox_equiv_mg_m2: f64,
    pub risk_level: CardiotoxicityRiskLevel,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_anthracycline_cumulative(
    prior_exposures: &[(AnthracyclineAgent, f64)],
    planned_agent: AnthracyclineAgent,
    planned_dose_mg_m2: f64,
    prior_mediastinal_radiation: bool,
) -> Result<AnthracyclineCumulativeResult, OncologyError> {
    let planned_raw = check_non_negative("planned_dose_mg_m2", planned_dose_mg_m2)?;

    let mut prior_eq = 0.0;
    for &(agent, dose) in prior_exposures {
        let valid = check_non_negative("prior_exposure_mg_m2", dose)?;
        prior_eq += valid * agent.doxorubicin_equivalence_factor();
    }

    let planned_eq = planned_raw * planned_agent.doxorubicin_equivalence_factor();
    let total_eq = prior_eq + planned_eq;
    let limit = if prior_mediastinal_radiation {
        400.0
    } else {
        450.0
    };
    let remaining = (limit - total_eq).max(0.0);

    let (risk_level, guidance) = if total_eq > limit + 1e-6 {
        (
            CardiotoxicityRiskLevel::ExceedsLifetimeLimit,
            "เตือน Cardiotoxicity สูงมาก! ยอดสะสมเกินเพดานตลอดชีวิต (450 mg/m² หรือ 400 mg/m² หากเคยฉายแสงทรวงอก) — พิจารณาหยุดยา เปลี่ยนสูตร หรือใช้ Liposomal Doxorubicin / Dexrazoxane ร่วมกับตรวจ LVEF",
        )
    } else if total_eq >= limit * 0.85 {
        (
            CardiotoxicityRiskLevel::ApproachingLimit,
            "ใกล้ถึงเพดานสะสมตลอดชีวิต (>= 85%): ต้องตรวจประเมิน LVEF (Echocardiogram/MUGA) ก่อนให้ยาและพิจารณา Dexrazoxane หากจำเป็นต้องให้ต่อ",
        )
    } else {
        (
            CardiotoxicityRiskLevel::WithinLimit,
            "ยอดสะสม Anthracycline อยู่ในขอบเขตปลอดภัย ติดตามอาการหัวใจล้มเหลวและ LVEF ตามรอบมาตรฐาน",
        )
    };

    Ok(AnthracyclineCumulativeResult {
        prior_dox_equiv_mg_m2: prior_eq,
        planned_dox_equiv_mg_m2: planned_eq,
        total_dox_equiv_mg_m2: total_eq,
        lifetime_limit_mg_m2: limit,
        remaining_dox_equiv_mg_m2: remaining,
        risk_level,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BleomycinCumulativeResult {
    pub prior_units: f64,
    pub planned_units: f64,
    pub total_units: f64,
    pub lifetime_limit_units: f64,
    pub remaining_units: f64,
    pub exceeds_pulmonary_cap: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_bleomycin_cumulative(
    prior_units: f64,
    planned_units: f64,
) -> Result<BleomycinCumulativeResult, OncologyError> {
    let prior = check_non_negative("prior_units", prior_units)?;
    let planned = check_non_negative("planned_units", planned_units)?;
    let total = prior + planned;
    let limit = 400.0;
    let exceeds = total > limit + 1e-6;

    let guidance = if exceeds {
        "เตือน Pulmonary Fibrosis! ยอดสะสม Bleomycin เกินเพดานตลอดชีวิต 400 units — ควรหยุด Bleomycin และพิจารณาสูตรทดแทน (และระวังการให้ High FiO₂ ในห้องผ่าตัด)"
    } else if total >= 300.0 {
        "ยอดสะสม Bleomycin >= 300 units: ใกล้ถึงเพดาน 400 units ควรตรวจสมรรถภาพปอด (DLCO/PFT) และเฝ้าระวังอาการไอแห้ง/เหนื่อยอย่างใกล้ชิด"
    } else {
        "ยอดสะสม Bleomycin อยู่ในเกณฑ์ปลอดภัย (<= 400 units) ติดตามอาการระบบทางเดินหายใจและค่า CrCl ก่อนทุกรอบ"
    };

    Ok(BleomycinCumulativeResult {
        prior_units: prior,
        planned_units: planned,
        total_units: total,
        lifetime_limit_units: limit,
        remaining_units: (limit - total).max(0.0),
        exceeds_pulmonary_cap: exceeds,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MesnaProtocol {
    StandardIvBolus0_4_8Hr,
    IvPlusOral0_2_6Hr,
    ContinuousIv100Percent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MesnaPlan {
    pub protocol: MesnaProtocol,
    pub alkylator_dose_mg: f64,
    pub initial_iv_dose_mg: f64,
    pub followup_dose_mg: Option<f64>,
    pub total_daily_mesna_mg: f64,
    pub schedule_instructions: &'static str,
}

pub fn calculate_mesna_uroprotection(
    alkylator_dose_mg: f64,
    protocol: MesnaProtocol,
) -> Result<MesnaPlan, OncologyError> {
    let dose = check_positive("alkylator_dose_mg", alkylator_dose_mg)?;

    let plan = match protocol {
        MesnaProtocol::StandardIvBolus0_4_8Hr => {
            let d20 = dose * 0.20;
            MesnaPlan {
                protocol,
                alkylator_dose_mg: dose,
                initial_iv_dose_mg: d20,
                followup_dose_mg: Some(d20),
                total_daily_mesna_mg: d20 * 3.0,
                schedule_instructions: "ให้ Mesna IV 20% ก่อน/พร้อมเริ่มยา (0 ชม.) และซ้ำ 20% IV ที่ชั่วโมงที่ 4 และ 8 (รวม 60% ของขนาด Alkylator)",
            }
        }
        MesnaProtocol::IvPlusOral0_2_6Hr => {
            let d20 = dose * 0.20;
            let d40 = dose * 0.40;
            MesnaPlan {
                protocol,
                alkylator_dose_mg: dose,
                initial_iv_dose_mg: d20,
                followup_dose_mg: Some(d40),
                total_daily_mesna_mg: d20 + (d40 * 2.0),
                schedule_instructions: "ให้ Mesna IV 20% ที่ชั่วโมงที่ 0 ตามด้วย Mesna แบบรับประทาน (PO) 40% ที่ชั่วโมงที่ 2 และ 6 (รวม 100% — หากอาเจียนภายใน 2 ชม. ต้องให้ซ้ำหรือสลับเป็น IV)",
            }
        }
        MesnaProtocol::ContinuousIv100Percent => MesnaPlan {
            protocol,
            alkylator_dose_mg: dose,
            initial_iv_dose_mg: dose,
            followup_dose_mg: None,
            total_daily_mesna_mg: dose,
            schedule_instructions: "หยด Mesna IV ต่อเนื่อง 100% ของขนาดยา Alkylator (นิยมให้ Loading 20% ก่อน แล้วหยดต่อจนครบ 12–24 ชม. หลังจบ Alkylator)",
        },
    };

    Ok(plan)
}
