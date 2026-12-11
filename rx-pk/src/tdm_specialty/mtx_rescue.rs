use super::{check_non_negative, check_positive, SpecialtyTdmError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MtxEliminationStatus {
    ClearedStopLeucovorin,
    NormalStandardRescue,
    DelayedModerateIntensifyLeucovorin,
    DelayedSevereCritical,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MtxRescuePlan {
    pub hours_post_mtx_start: f64,
    pub mtx_level_umol_l: f64,
    pub elimination_status: MtxEliminationStatus,
    pub leucovorin_mg_per_m2_per_dose: f64,
    pub leucovorin_mg_per_dose: f64,
    pub leucovorin_interval_hours: u8,
    pub glucarpidase_indicated: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_hd_mtx_level(
    hours_post_mtx_start: f64,
    mtx_level_umol_l: f64,
    bsa_m2: f64,
    has_acute_kidney_injury: bool,
) -> Result<MtxRescuePlan, SpecialtyTdmError> {
    let hrs = check_positive("hours_post_mtx_start", hours_post_mtx_start)?;
    if !(20.0..=168.0).contains(&hrs) {
        return Err(SpecialtyTdmError::OutOfRange {
            field: "hours_post_mtx_start (HD-MTX TDM typically 24–168 hr)",
            value: hrs,
            min: 20.0,
            max: 168.0,
        });
    }
    let lvl = check_non_negative("mtx_level_umol_l", mtx_level_umol_l)?;
    let bsa = check_positive("bsa_m2", bsa_m2)?;

    if lvl < 0.05 || (hrs >= 48.0 && lvl < 0.1 && !has_acute_kidney_injury) {
        return Ok(MtxRescuePlan {
            hours_post_mtx_start: hrs,
            mtx_level_umol_l: lvl,
            elimination_status: MtxEliminationStatus::ClearedStopLeucovorin,
            leucovorin_mg_per_m2_per_dose: 0.0,
            leucovorin_mg_per_dose: 0.0,
            leucovorin_interval_hours: 0,
            glucarpidase_indicated: false,
            clinical_guidance: "ระดับ MTX ลดลงต่ำกว่าเกณฑ์ปลอดภัย (< 0.05–0.1 µmol/L): สามารถหยุด Leucovorin Rescue และหยุด Urine Alkalinization ได้ตามโปรโตคอล",
        });
    }

    let glucarpidase = (hrs >= 36.0 && lvl > 30.0)
        || (hrs >= 42.0 && lvl > 10.0)
        || (hrs >= 42.0 && lvl > 1.0 && has_acute_kidney_injury)
        || (hrs >= 48.0 && lvl > 5.0);

    let (status, lv_mg_m2, interval_hr, guidance) = if hrs < 36.0 {
        if lvl <= 20.0 {
            (
                MtxEliminationStatus::NormalStandardRescue,
                15.0,
                6,
                "24 ชม. (ระดับยาปกติ <= 20 µmol/L): เริ่ม Standard Leucovorin 15 mg/m² IV/PO q6h คง Hydration + Urine pH >= 7.0 และเจาะ MTX + SCr ซ้ำที่ 48 ชม.",
            )
        } else {
            (
                MtxEliminationStatus::DelayedModerateIntensifyLeucovorin,
                30.0,
                6,
                "24 ชม. (ระดับยา > 20 µmol/L — สงสัย Delayed Elimination): เพิ่ม Hydration เป็น 3 L/m²/day, คุม Urine pH >= 7.0–7.5, เพิ่ม Leucovorin 30 mg/m² IV q6h และเจาะ MTX + SCr ซ้ำที่ 36–42 ชม.",
            )
        }
    } else if lvl <= 0.5 {
        (
            MtxEliminationStatus::NormalStandardRescue,
            15.0,
            6,
            "ระดับ MTX <= 0.5 µmol/L: ให้ Standard Leucovorin 15 mg/m² IV/PO q6h ต่อเนื่อง และเจาะ MTX ซ้ำทุก 24 ชม. จนกว่า < 0.05–0.1 µmol/L",
        )
    } else if lvl <= 1.0 {
        (
            MtxEliminationStatus::DelayedModerateIntensifyLeucovorin,
            30.0,
            6,
            "ระดับ MTX 0.5–1.0 µmol/L (>= 42–48 ชม.): เพิ่ม Leucovorin เป็น 30 mg/m² IV q6h ร่วมกับ Hydration + Urine Alkalinization และติดตาม SCr + MTX ทุก 24 ชม.",
        )
    } else if lvl <= 5.0 {
        (
            MtxEliminationStatus::DelayedModerateIntensifyLeucovorin,
            50.0,
            6,
            "ระดับ MTX > 1.0–5.0 µmol/L (>= 42–48 ชม.): เพิ่ม Leucovorin เป็น 50 mg/m² IV q6h! หากมี AKI ร่วมด้วยต้องพิจารณา Glucarpidase 50 units/kg IV ด่วน (หมายเหตุ: ห้ามให้ Leucovorin ภายใน 2 ชม. ก่อนและหลัง Glucarpidase)",
        )
    } else {
        (
            MtxEliminationStatus::DelayedSevereCritical,
            100.0,
            3,
            "วิกฤต! ระดับ MTX > 5.0 µmol/L (>= 42–48 ชม.): ให้ High-Dose Leucovorin 100 mg/m² IV q3h ทันที (ขนาด > 25 mg ต้องให้ทาง IV เท่านั้น!) + พิจารณา Glucarpidase 50 units/kg IV ด่วน (แยกห่างจาก Leucovorin >= 2 ชม.) และวัดระดับ MTX ด้วย HPLC หลังให้ Glucarpidase",
        )
    };

    let lv_dose_mg = ((lv_mg_m2 * bsa) / 5.0).round() * 5.0;

    Ok(MtxRescuePlan {
        hours_post_mtx_start: hrs,
        mtx_level_umol_l: lvl,
        elimination_status: status,
        leucovorin_mg_per_m2_per_dose: lv_mg_m2,
        leucovorin_mg_per_dose: lv_dose_mg.max(15.0),
        leucovorin_interval_hours: interval_hr,
        glucarpidase_indicated: glucarpidase,
        clinical_guidance: guidance,
    })
}
