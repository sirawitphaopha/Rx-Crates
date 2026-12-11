use super::{check_non_negative, check_positive, ExtendedPkError};

pub const IU_PER_MG_CBA: f64 = 30_000.0;
pub const IU_PER_MG_CMS: f64 = 12_500.0;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ColistinTripleUnit {
    pub mg_cba: f64,
    pub million_iu: f64,
    pub mg_cms: f64,
}

impl ColistinTripleUnit {
    #[must_use]
    pub fn from_cba_mg(mg_cba: f64) -> Self {
        let iu = mg_cba * IU_PER_MG_CBA;
        Self {
            mg_cba,
            million_iu: iu / 1_000_000.0,
            mg_cms: iu / IU_PER_MG_CMS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ColistinRenalMode {
    CrCl(f64),
    IntermittentHemodialysis { session_hours: f64 },
    Crrt,
    Sled { session_hours: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ColistinDosingPlan {
    pub loading_dose: ColistinTripleUnit,
    pub start_maintenance_after_hours: u8,
    pub maintenance_daily_dose: ColistinTripleUnit,
    pub maintenance_q12h_dose: ColistinTripleUnit,
    pub dialysis_supplement_dose: Option<ColistinTripleUnit>,
    pub arc_subtherapeutic_warning: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_colistin_iv_dosing(
    renal_mode: ColistinRenalMode,
) -> Result<ColistinDosingPlan, ExtendedPkError> {
    let loading = ColistinTripleUnit::from_cba_mg(300.0);

    match renal_mode {
        ColistinRenalMode::CrCl(crcl_raw) => {
            let crcl = check_non_negative("crcl_ml_min", crcl_raw)?;
            let (daily_cba, arc_warn, note) = if crcl < 5.0 {
                (
                    130.0,
                    false,
                    "CrCl 0–4 mL/min (ไม่ฟอกไต): Loading 300 mg CBA -> เริ่ม 65 mg CBA q12h (130 mg/day) หลัง Loading 12–24 ชม. ติดตามการทำงานของไตและพิษต่อระบบประสาท",
                )
            } else if crcl < 10.0 {
                (
                    145.0,
                    false,
                    "CrCl 5–9 mL/min: Loading 300 mg CBA -> 145 mg CBA/day (แบ่ง ~72.5 mg q12h) เริ่มหลัง Loading 12–24 ชม.",
                )
            } else if crcl < 20.0 {
                (
                    160.0,
                    false,
                    "CrCl 10–19 mL/min: Loading 300 mg CBA -> 160 mg CBA/day (80 mg q12h) เริ่มหลัง Loading 12–24 ชม.",
                )
            } else if crcl < 30.0 {
                (
                    175.0,
                    false,
                    "CrCl 20–29 mL/min: Loading 300 mg CBA -> 175 mg CBA/day (แบ่ง ~87.5 mg q12h) เริ่มหลัง Loading 12–24 ชม.",
                )
            } else if crcl < 40.0 {
                (
                    195.0,
                    false,
                    "CrCl 30–39 mL/min: Loading 300 mg CBA -> 195 mg CBA/day (แบ่ง ~97.5 mg q12h) เริ่มหลัง Loading 12–24 ชม.",
                )
            } else if crcl < 50.0 {
                (
                    220.0,
                    false,
                    "CrCl 40–49 mL/min: Loading 300 mg CBA -> 220 mg CBA/day (110 mg q12h) เริ่มหลัง Loading 12 ชม.",
                )
            } else if crcl < 60.0 {
                (
                    245.0,
                    false,
                    "CrCl 50–59 mL/min: Loading 300 mg CBA -> 245 mg CBA/day (แบ่ง ~122.5 mg q12h) เริ่มหลัง Loading 12 ชม.",
                )
            } else if crcl < 70.0 {
                (
                    275.0,
                    false,
                    "CrCl 60–69 mL/min: Loading 300 mg CBA -> 275 mg CBA/day (แบ่ง ~137.5 mg q12h) เริ่มหลัง Loading 12 ชม.",
                )
            } else if crcl < 80.0 {
                (
                    300.0,
                    false,
                    "CrCl 70–79 mL/min: Loading 300 mg CBA -> 300 mg CBA/day (150 mg q12h) เริ่มหลัง Loading 12 ชม.",
                )
            } else if crcl < 90.0 {
                (
                    340.0,
                    false,
                    "CrCl 80–89 mL/min: Loading 300 mg CBA -> 340 mg CBA/day (170 mg q12h) เริ่มหลัง Loading 12 ชม.",
                )
            } else {
                (
                    360.0,
                    true,
                    "CrCl >= 90 mL/min: Loading 300 mg CBA -> สูงสุด 360 mg CBA/day (180 mg q12h) — เตือน! ผู้ป่วยที่มีการทำงานของไตดีมาก (ARC) อาจได้ระดับยา Colistin ต่ำกว่าเป้า 2 mg/L ควรพิจารณา Polymyxin B หรือยาต้านจุลชีพร่วม",
                )
            };

            let daily = ColistinTripleUnit::from_cba_mg(daily_cba);
            let q12h = ColistinTripleUnit::from_cba_mg(daily_cba / 2.0);
            let wait_hr = 12;

            Ok(ColistinDosingPlan {
                loading_dose: loading,
                start_maintenance_after_hours: wait_hr,
                maintenance_daily_dose: daily,
                maintenance_q12h_dose: q12h,
                dialysis_supplement_dose: None,
                arc_subtherapeutic_warning: arc_warn,
                clinical_guidance: note,
            })
        }

        ColistinRenalMode::IntermittentHemodialysis { session_hours } => {
            let hrs = check_positive("session_hours", session_hours)?;
            let supp_cba = if hrs <= 3.0 { 40.0 } else { 50.0 };
            let daily = ColistinTripleUnit::from_cba_mg(130.0);
            let q12h = ColistinTripleUnit::from_cba_mg(65.0);

            Ok(ColistinDosingPlan {
                loading_dose: loading,
                start_maintenance_after_hours: 12,
                maintenance_daily_dose: daily,
                maintenance_q12h_dose: q12h,
                dialysis_supplement_dose: Some(ColistinTripleUnit::from_cba_mg(supp_cba)),
                arc_subtherapeutic_warning: false,
                clinical_guidance: "IHD: Loading 300 mg CBA -> วันไม่ฟอกไตให้ 130 mg CBA/day (65 mg q12h) และในวันฟอกไตให้เสริมเพิ่ม 40 mg (ฟอก 3 ชม.) หรือ 50 mg CBA (ฟอก 4 ชม.) หลังฟอกไตเสร็จ",
            })
        }

        ColistinRenalMode::Crrt => {
            let daily = ColistinTripleUnit::from_cba_mg(440.0);
            let q12h = ColistinTripleUnit::from_cba_mg(220.0);

            Ok(ColistinDosingPlan {
                loading_dose: loading,
                start_maintenance_after_hours: 12,
                maintenance_daily_dose: daily,
                maintenance_q12h_dose: q12h,
                dialysis_supplement_dose: None,
                arc_subtherapeutic_warning: false,
                clinical_guidance: "CRRT: Loading 300 mg CBA -> 440 mg CBA/day (220 mg CBA q12h) เริ่มหลัง Loading 12 ชม. เนื่องจาก CRRT ขจัดทั้ง CMS และ Colistin ได้สูง",
            })
        }

        ColistinRenalMode::Sled { session_hours } => {
            let hrs = check_positive("session_hours", session_hours)?;
            let baseline_cba = 130.0;
            let supp_cba = baseline_cba * 0.10 * hrs;
            let daily = ColistinTripleUnit::from_cba_mg(baseline_cba);
            let q12h = ColistinTripleUnit::from_cba_mg(baseline_cba / 2.0);

            Ok(ColistinDosingPlan {
                loading_dose: loading,
                start_maintenance_after_hours: 12,
                maintenance_daily_dose: daily,
                maintenance_q12h_dose: q12h,
                dialysis_supplement_dose: Some(ColistinTripleUnit::from_cba_mg(supp_cba)),
                arc_subtherapeutic_warning: false,
                clinical_guidance: "SLED: Loading 300 mg CBA -> Baseline 130 mg CBA/day + ให้ยาเสริม 10% ของ Baseline ต่อชั่วโมงที่ทำ SLED (เช่น ฟอก 10 ชม. เสริม 130 mg CBA หลังฟอกเสร็จ)",
            })
        }
    }
}
