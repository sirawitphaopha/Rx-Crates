use super::{check_positive, ExtendedPkError};

const ALBUMIN_UMOL_PER_G_DL: f64 = 144.93;
const NORMAL_FREE_FRACTION_PERCENT: f64 = 6.5;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CorrectedValproateResult {
    pub measured_total_mg_l: f64,
    pub predicted_free_fraction_percent: f64,
    pub estimated_free_mg_l: f64,
    pub normalized_total_mg_l: f64,
    pub binding_saturation_warning: bool,
    pub clinical_guidance: &'static str,
}

pub fn correct_valproate_for_albumin(
    measured_total_mg_l: f64,
    albumin_g_dl: f64,
) -> Result<CorrectedValproateResult, ExtendedPkError> {
    let total = check_positive("measured_total_mg_l", measured_total_mg_l)?;
    let alb = check_positive("albumin_g_dl", albumin_g_dl)?;

    let alb_umol_l = alb * ALBUMIN_UMOL_PER_G_DL;
    let alpha_pct = 130.69 * (-0.004_96 * alb_umol_l).exp();
    let est_free = total * (alpha_pct / 100.0);
    let norm_total = (total * alpha_pct) / NORMAL_FREE_FRACTION_PERCENT;

    let sat_warn = total >= 75.0;
    let guidance = if sat_warn {
        "เตือน Protein Binding Saturation! Total VPA >= 75 mg/L ทำให้สัดส่วนยาอิสระจริงสูงกว่าที่สูตรทำนาย — แนะนำส่งตรวจ Free Valproate โดยตรงหากทำได้ และเฝ้าระวังอาการง่วงซึม/สับสน/แอมโมเนียสูง"
    } else if alb >= 4.0 {
        "ระดับ Albumin อยู่ในเกณฑ์ปกติ (ค่า Normalized ใกล้เคียง Total เดิม) ช่วงการรักษา Total VPA = 50–100 mg/L (โรคลมชัก) หรือ 50–125 mg/L (Mania)"
    } else if est_free > 15.0 || norm_total > 125.0 {
        "เตือนระดับยาอิสระสูงกว่าช่วงการรักษา! แม้ Total VPA อาจดูปกติแต่ Albumin ต่ำทำให้ Free VPA สูง (เป้า 5–15 mg/L) ควรประเมินอาการพิษและพิจารณาลดขนาดยา"
    } else {
        "ปรับแก้ตาม Albumin เรียบร้อยแล้ว (ช่วงเป้า Free VPA: 5–15 mg/L, Normalized Total: 50–100 mg/L) — หากมีภาวะไตวาย (Uremia) หรือวิกฤต แนะนำตรวจ Free VPA โดยตรง"
    };

    Ok(CorrectedValproateResult {
        measured_total_mg_l: total,
        predicted_free_fraction_percent: alpha_pct,
        estimated_free_mg_l: est_free,
        normalized_total_mg_l: norm_total,
        binding_saturation_warning: sat_warn,
        clinical_guidance: guidance,
    })
}
