use super::{check_positive, ScoreError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LdlCategory {
    Optimal,
    NearOptimal,
    BorderlineHigh,
    High,
    VeryHigh,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LdlCalculationReport {
    pub total_cholesterol_mg_dl: f64,
    pub hdl_mg_dl: f64,
    pub triglycerides_mg_dl: Option<f64>,
    pub non_hdl_mg_dl: f64,
    pub tc_to_hdl_ratio: f64,
    pub tg_to_hdl_ratio: Option<f64>,
    pub ldl_de_cordova_tg_independent_mg_dl: f64,
    pub ldl_friedewald_mg_dl: Option<f64>,
    pub ldl_sampson_nih_2020_mg_dl: Option<f64>,
    pub ldl_hattori_mg_dl: Option<f64>,
    pub ldl_chen_mg_dl: Option<f64>,
    pub primary_recommended_ldl_mg_dl: f64,
    pub primary_formula_name: &'static str,
    pub ldl_category: LdlCategory,
    pub clinical_guidance: &'static str,
}

fn classify_ldl(ldl: f64) -> LdlCategory {
    if ldl < 100.0 {
        LdlCategory::Optimal
    } else if ldl < 130.0 {
        LdlCategory::NearOptimal
    } else if ldl < 160.0 {
        LdlCategory::BorderlineHigh
    } else if ldl < 190.0 {
        LdlCategory::High
    } else {
        LdlCategory::VeryHigh
    }
}

pub fn ldl_de_cordova(tc_mg_dl: f64, hdl_mg_dl: f64) -> Result<f64, ScoreError> {
    let tc = check_positive("tc_mg_dl", tc_mg_dl)?;
    let hdl = check_positive("hdl_mg_dl", hdl_mg_dl)?;
    if hdl >= tc {
        return Err(ScoreError::InvalidClinicalInput {
            reason: "ค่า HDL Cholesterol ต้องน้อยกว่า Total Cholesterol",
        });
    }
    Ok(0.7516 * (tc - hdl))
}

pub fn evaluate_ldl_panel(
    tc_mg_dl: f64,
    hdl_mg_dl: f64,
    triglycerides_mg_dl: Option<f64>,
) -> Result<LdlCalculationReport, ScoreError> {
    let tc = check_positive("tc_mg_dl", tc_mg_dl)?;
    let hdl = check_positive("hdl_mg_dl", hdl_mg_dl)?;
    if hdl >= tc {
        return Err(ScoreError::InvalidClinicalInput {
            reason: "ค่า HDL Cholesterol ต้องน้อยกว่า Total Cholesterol",
        });
    }

    let non_hdl = tc - hdl;
    let de_cordova = 0.7516 * non_hdl;

    let (tg_opt, tg_hdl_ratio, friedewald, sampson, hattori, chen) = match triglycerides_mg_dl {
        Some(tg_raw) => {
            let tg = check_positive("triglycerides_mg_dl", tg_raw)?;

            let f = if tg < 400.0 {
                Some((tc - hdl - (tg / 5.0)).max(0.0))
            } else {
                None
            };

            let s = if tg <= 800.0 {
                let val = (tc / 0.948)
                    - (hdl / 0.971)
                    - ((tg / 8.56) + ((tg * non_hdl) / 2140.0) - ((tg * tg) / 16_100.0))
                    - 9.44;
                Some(val.max(0.0))
            } else {
                None
            };

            let h = Some(((0.94 * tc) - (0.94 * hdl) - (0.19 * tg)).max(0.0));
            let c = Some(((0.90 * non_hdl) - (0.10 * tg)).max(0.0));

            (Some(tg), Some(tg / hdl), f, s, h, c)
        }
        None => (None, None, None, None, None, None),
    };

    let (primary_ldl, primary_name, guidance) = match (tg_opt, sampson) {
        (None, _) => (
            de_cordova,
            "De Cordova (2013 — TG-Independent)",
            "ไม่ได้ระบุค่า Triglyceride: ใช้สูตร De Cordova (0.7516 × Non-HDL) ประเมินเบื้องต้น ร่วมกับติดตามค่า Non-HDL-C",
        ),
        (Some(tg), Some(s_val)) if tg >= 400.0 => (
            s_val,
            "Sampson-NIH (2020)",
            "TG อยู่ระหว่าง 400–800 mg/dL: สูตร Friedewald ใช้ไม่ได้! แนะนำใช้ค่าจาก Sampson-NIH (2020) หรือส่งตรวจ Direct LDL-C และติดตาม Non-HDL-C เป็นหลัก",
        ),
        (Some(_), Some(s_val)) => (
            s_val,
            "Sampson-NIH (2020)",
            "แนะนำใช้ Sampson-NIH (2020) เป็นค่าหลักเนื่องจากแม่นยำกว่า Friedewald โดยเฉพาะเมื่อ TG > 150 mg/dL หรือ LDL < 70 mg/dL (สามารถเทียบกับ Friedewald และ De Cordova ได้)",
        ),
        (Some(_), None) => (
            de_cordova,
            "De Cordova (2013 — TG-Independent)",
            "TG > 800 mg/dL: สูตรที่อิง TG ทั้งหมดไม่แม่นยำ! แนะนำส่งตรวจ Direct LDL-C, ติดตาม Non-HDL-C และจัดการภาวะ Severe Hypertriglyceridemia เพื่อป้องกันตับอ่อนอักเสบเฉียบพลัน",
        ),
    };

    Ok(LdlCalculationReport {
        total_cholesterol_mg_dl: tc,
        hdl_mg_dl: hdl,
        triglycerides_mg_dl: tg_opt,
        non_hdl_mg_dl: non_hdl,
        tc_to_hdl_ratio: tc / hdl,
        tg_to_hdl_ratio: tg_hdl_ratio,
        ldl_de_cordova_tg_independent_mg_dl: de_cordova,
        ldl_friedewald_mg_dl: friedewald,
        ldl_sampson_nih_2020_mg_dl: sampson,
        ldl_hattori_mg_dl: hattori,
        ldl_chen_mg_dl: chen,
        primary_recommended_ldl_mg_dl: primary_ldl,
        primary_formula_name: primary_name,
        ldl_category: classify_ldl(primary_ldl),
        clinical_guidance: guidance,
    })
}
