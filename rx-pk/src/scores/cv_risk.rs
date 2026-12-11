use super::{check_range, ScoreError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CvSex {
    Male,
    Female,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PceRace {
    WhiteOrOther,
    AfricanAmerican,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CvRiskCategory {
    Low,
    Borderline,
    Intermediate,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AscvdPceInput {
    pub age_years: f64,
    pub sex: CvSex,
    pub race: PceRace,
    pub total_cholesterol_mg_dl: f64,
    pub hdl_mg_dl: f64,
    pub systolic_bp_mmhg: f64,
    pub on_hypertension_treatment: bool,
    pub has_diabetes: bool,
    pub is_current_smoker: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct AscvdPceResult {
    pub risk_10_year_percent: f64,
    pub risk_category: CvRiskCategory,
    pub clinical_guidance: &'static str,
}

pub fn ascvd_pce_2013(input: &AscvdPceInput) -> Result<AscvdPceResult, ScoreError> {
    let age = check_range("age_years (PCE 2013)", input.age_years, 40.0, 79.0)?;
    let tc = check_range(
        "total_cholesterol_mg_dl",
        input.total_cholesterol_mg_dl,
        130.0,
        320.0,
    )?;
    let hdl = check_range("hdl_mg_dl", input.hdl_mg_dl, 20.0, 100.0)?;
    let sbp = check_range("systolic_bp_mmhg", input.systolic_bp_mmhg, 90.0, 200.0)?;

    if hdl >= tc {
        return Err(ScoreError::InvalidClinicalInput {
            reason: "ค่า HDL Cholesterol ต้องน้อยกว่า Total Cholesterol",
        });
    }

    let ln_age = age.ln();
    let ln_tc = tc.ln();
    let ln_hdl = hdl.ln();
    let ln_sbp = sbp.ln();
    let smk = if input.is_current_smoker { 1.0 } else { 0.0 };
    let dm = if input.has_diabetes { 1.0 } else { 0.0 };

    let (sum, mean, s0): (f64, f64, f64) = match (input.sex, input.race) {
        (CvSex::Male, PceRace::WhiteOrOther) => {
            let sbp_term = if input.on_hypertension_treatment {
                1.797 * ln_sbp
            } else {
                1.764 * ln_sbp
            };
            let s = (12.344 * ln_age)
                + (11.853 * ln_tc)
                + (-2.664 * ln_age * ln_tc)
                + (-7.990 * ln_hdl)
                + (1.769 * ln_age * ln_hdl)
                + sbp_term
                + (7.837 * smk)
                + (-1.795 * ln_age * smk)
                + (0.658 * dm);
            (s, 61.18, 0.9144)
        }
        (CvSex::Female, PceRace::WhiteOrOther) => {
            let sbp_term = if input.on_hypertension_treatment {
                2.019 * ln_sbp
            } else {
                1.957 * ln_sbp
            };
            let s = (-29.799 * ln_age)
                + (4.884 * ln_age * ln_age)
                + (13.540 * ln_tc)
                + (-3.114 * ln_age * ln_tc)
                + (-13.578 * ln_hdl)
                + (3.149 * ln_age * ln_hdl)
                + sbp_term
                + (7.574 * smk)
                + (-1.665 * ln_age * smk)
                + (0.661 * dm);
            (s, -29.18, 0.9665)
        }
        (CvSex::Male, PceRace::AfricanAmerican) => {
            let sbp_term = if input.on_hypertension_treatment {
                1.916 * ln_sbp
            } else {
                1.809 * ln_sbp
            };
            let s = (2.469 * ln_age)
                + (0.302 * ln_tc)
                + (-0.307 * ln_hdl)
                + sbp_term
                + (0.549 * smk)
                + (0.645 * dm);
            (s, 19.54, 0.8954)
        }
        (CvSex::Female, PceRace::AfricanAmerican) => {
            let sbp_term = if input.on_hypertension_treatment {
                (29.291 * ln_sbp) + (-6.432 * ln_age * ln_sbp)
            } else {
                (27.820 * ln_sbp) + (-6.087 * ln_age * ln_sbp)
            };
            let s = (17.114 * ln_age)
                + (0.940 * ln_tc)
                + (-18.920 * ln_hdl)
                + (4.475 * ln_age * ln_hdl)
                + sbp_term
                + (0.691 * smk)
                + (0.874 * dm);
            (s, 86.61, 0.9533)
        }
    };

    let risk_pct = (1.0 - s0.powf((sum - mean).exp())) * 100.0;
    let risk_clamped = risk_pct.clamp(0.0, 100.0);

    let (cat, guidance) = if risk_clamped < 5.0 {
        (
            CvRiskCategory::Low,
            "Low Risk (< 5%): เน้นการปรับพฤติกรรมสุขภาพ (ควบคุมอาหาร ออกกำลังกาย งดบุหรี่)",
        )
    } else if risk_clamped < 7.5 {
        (
            CvRiskCategory::Borderline,
            "Borderline Risk (5%–7.4%): พิจารณาปัจจัยเสริมความเสี่ยง (Risk Enhancers) เพื่อตัดสินใจเริ่ม Moderate-intensity Statin",
        )
    } else if risk_clamped < 20.0 {
        (
            CvRiskCategory::Intermediate,
            "Intermediate Risk (7.5%–19.9%): แนะนำเริ่ม Moderate-intensity Statin (ลด LDL-C >= 30%–49%) ร่วมกับควบคุมความดันโลหิต",
        )
    } else {
        (
            CvRiskCategory::High,
            "High Risk (>= 20%): แนะนำเริ่ม High-intensity Statin ทันที (เป้าลด LDL-C >= 50%) และคุมความดันโลหิตเข้มงวด",
        )
    };

    Ok(AscvdPceResult {
        risk_10_year_percent: risk_clamped,
        risk_category: cat,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PreventInput {
    pub age_years: f64,
    pub sex: CvSex,
    pub total_cholesterol_mg_dl: f64,
    pub hdl_mg_dl: f64,
    pub systolic_bp_mmhg: f64,
    pub egfr_ml_min_173m2: f64,
    pub has_diabetes: bool,
    pub is_current_smoker: bool,
    pub on_antihypertensive: bool,
    pub on_statin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Prevent10YearResult {
    pub total_cvd_10yr_percent: f64,
    pub ascvd_10yr_percent: f64,
    pub ascvd_category_2026: CvRiskCategory,
    pub elevated_total_cvd_for_htn_guideline: bool,
    pub clinical_guidance: &'static str,
}

struct PreventCoeffs {
    c0_age: f64,
    c2_nhdl: f64,
    c3_hdl: f64,
    c4_sbp_low: f64,
    c5_sbp_high: f64,
    c6_dm: f64,
    c7_smk: f64,
    c10_egfr_low: f64,
    c11_egfr_high: f64,
    c12_htn_med: f64,
    c13_statin: f64,
    c14_htn_sbp: f64,
    c15_statin_nhdl: f64,
    c16_age_nhdl: f64,
    c17_age_hdl: f64,
    c18_age_sbp: f64,
    c19_age_dm: f64,
    c20_age_smk: f64,
    c22_age_egfr: f64,
    c31_intercept: f64,
}

fn eval_prevent_logit(input: &PreventInput, c: &PreventCoeffs) -> f64 {
    let cage = (input.age_years - 55.0) / 10.0;
    let non_hdl_mmol = (input.total_cholesterol_mg_dl - input.hdl_mg_dl) * 0.02586;
    let hdl_mmol = input.hdl_mg_dl * 0.02586;
    let cnhdl = non_hdl_mmol - 3.5;
    let chdl = (hdl_mmol - 1.3) / 0.3;

    let csbp1 = (input.systolic_bp_mmhg.min(110.0) - 110.0) / 20.0;
    let csbp2 = (input.systolic_bp_mmhg.max(110.0) - 130.0) / 20.0;

    let cegfr1 = (input.egfr_ml_min_173m2.min(60.0) - 60.0) / -15.0;
    let cegfr2 = (input.egfr_ml_min_173m2.max(60.0) - 90.0) / -15.0;

    let dm = if input.has_diabetes { 1.0 } else { 0.0 };
    let smk = if input.is_current_smoker { 1.0 } else { 0.0 };
    let htn = if input.on_antihypertensive { 1.0 } else { 0.0 };
    let statin = if input.on_statin { 1.0 } else { 0.0 };

    let logit = c.c31_intercept
        + c.c0_age * cage
        + c.c2_nhdl * cnhdl
        + c.c3_hdl * chdl
        + c.c4_sbp_low * csbp1
        + c.c5_sbp_high * csbp2
        + c.c6_dm * dm
        + c.c7_smk * smk
        + c.c10_egfr_low * cegfr1
        + c.c11_egfr_high * cegfr2
        + c.c12_htn_med * htn
        + c.c13_statin * statin
        + c.c14_htn_sbp * htn * csbp2
        + c.c15_statin_nhdl * statin * cnhdl
        + c.c16_age_nhdl * cage * cnhdl
        + c.c17_age_hdl * cage * chdl
        + c.c18_age_sbp * cage * csbp2
        + c.c19_age_dm * cage * dm
        + c.c20_age_smk * cage * smk
        + c.c22_age_egfr * cage * cegfr1;

    let exp_x = logit.exp();
    (exp_x / (1.0 + exp_x)) * 100.0
}

pub fn prevent_10yr_base(input: &PreventInput) -> Result<Prevent10YearResult, ScoreError> {
    check_range("age_years (PREVENT)", input.age_years, 30.0, 79.0)?;
    check_range(
        "total_cholesterol_mg_dl",
        input.total_cholesterol_mg_dl,
        130.0,
        320.0,
    )?;
    check_range("hdl_mg_dl", input.hdl_mg_dl, 20.0, 100.0)?;
    check_range("systolic_bp_mmhg", input.systolic_bp_mmhg, 90.0, 200.0)?;
    check_range("egfr_ml_min_173m2", input.egfr_ml_min_173m2, 15.0, 140.0)?;

    if input.hdl_mg_dl >= input.total_cholesterol_mg_dl {
        return Err(ScoreError::InvalidClinicalInput {
            reason: "ค่า HDL Cholesterol ต้องน้อยกว่า Total Cholesterol",
        });
    }

    const TOTAL_CVD_FEMALE: PreventCoeffs = PreventCoeffs {
        c0_age: 0.7939329,
        c2_nhdl: 0.0305239,
        c3_hdl: -0.1606857,
        c4_sbp_low: -0.2394003,
        c5_sbp_high: 0.3600781,
        c6_dm: 0.8667604,
        c7_smk: 0.5360739,
        c10_egfr_low: 0.6045917,
        c11_egfr_high: 0.0433769,
        c12_htn_med: 0.3151672,
        c13_statin: -0.1477655,
        c14_htn_sbp: -0.0663612,
        c15_statin_nhdl: 0.1197879,
        c16_age_nhdl: -0.0819715,
        c17_age_hdl: 0.0306769,
        c18_age_sbp: -0.0946348,
        c19_age_dm: -0.27057,
        c20_age_smk: -0.078715,
        c22_age_egfr: -0.1637806,
        c31_intercept: -3.307728,
    };

    const TOTAL_CVD_MALE: PreventCoeffs = PreventCoeffs {
        c0_age: 0.7688528,
        c2_nhdl: 0.0736174,
        c3_hdl: -0.0954431,
        c4_sbp_low: -0.4347345,
        c5_sbp_high: 0.3362658,
        c6_dm: 0.7692857,
        c7_smk: 0.4386871,
        c10_egfr_low: 0.5378979,
        c11_egfr_high: 0.0164827,
        c12_htn_med: 0.288879,
        c13_statin: -0.1337349,
        c14_htn_sbp: -0.0475924,
        c15_statin_nhdl: 0.150273,
        c16_age_nhdl: -0.0517874,
        c17_age_hdl: 0.0191169,
        c18_age_sbp: -0.1049477,
        c19_age_dm: -0.2251948,
        c20_age_smk: -0.0895067,
        c22_age_egfr: -0.1543702,
        c31_intercept: -3.031168,
    };

    const ASCVD_FEMALE: PreventCoeffs = PreventCoeffs {
        c0_age: 0.719883,
        c2_nhdl: 0.1176967,
        c3_hdl: -0.151185,
        c4_sbp_low: -0.0835358,
        c5_sbp_high: 0.3592852,
        c6_dm: 0.8348585,
        c7_smk: 0.4831078,
        c10_egfr_low: 0.4864619,
        c11_egfr_high: 0.0397779,
        c12_htn_med: 0.2265309,
        c13_statin: -0.0592374,
        c14_htn_sbp: -0.0395762,
        c15_statin_nhdl: 0.0844423,
        c16_age_nhdl: -0.0567839,
        c17_age_hdl: 0.0325692,
        c18_age_sbp: -0.1035985,
        c19_age_dm: -0.2417542,
        c20_age_smk: -0.0791142,
        c22_age_egfr: -0.1671492,
        c31_intercept: -3.819975,
    };

    const ASCVD_MALE: PreventCoeffs = PreventCoeffs {
        c0_age: 0.7099847,
        c2_nhdl: 0.1658663,
        c3_hdl: -0.1144285,
        c4_sbp_low: -0.2837212,
        c5_sbp_high: 0.3239977,
        c6_dm: 0.7189597,
        c7_smk: 0.3956973,
        c10_egfr_low: 0.3690075,
        c11_egfr_high: 0.0203619,
        c12_htn_med: 0.2036522,
        c13_statin: -0.0865581,
        c14_htn_sbp: -0.0322916,
        c15_statin_nhdl: 0.114563,
        c16_age_nhdl: -0.0300005,
        c17_age_hdl: 0.0232747,
        c18_age_sbp: -0.0927024,
        c19_age_dm: -0.2018525,
        c20_age_smk: -0.0970527,
        c22_age_egfr: -0.1217081,
        c31_intercept: -3.500655,
    };

    let (total_cvd, ascvd) = match input.sex {
        CvSex::Female => (
            eval_prevent_logit(input, &TOTAL_CVD_FEMALE),
            eval_prevent_logit(input, &ASCVD_FEMALE),
        ),
        CvSex::Male => (
            eval_prevent_logit(input, &TOTAL_CVD_MALE),
            eval_prevent_logit(input, &ASCVD_MALE),
        ),
    };

    let elevated_htn = total_cvd >= 7.5;
    let (cat, guidance) = if ascvd < 3.0 {
        (
            CvRiskCategory::Low,
            "PREVENT-ASCVD Low Risk (< 3%): เน้นปรับพฤติกรรมสุขภาพ (2026 ACC/AHA) และประเมินซ้ำเป็นระยะ",
        )
    } else if ascvd < 5.0 {
        (
            CvRiskCategory::Borderline,
            "PREVENT-ASCVD Borderline Risk (3%–<5%): พิจารณา Risk Enhancers หรือ CAC Score เพื่อตัดสินใจเริ่ม Statin",
        )
    } else if ascvd < 10.0 {
        (
            CvRiskCategory::Intermediate,
            "PREVENT-ASCVD Intermediate Risk (5%–<10%): แนะนำพิจารณาเริ่มยาลดไขมัน Statin ร่วมกับการควบคุมความดันโลหิต",
        )
    } else {
        (
            CvRiskCategory::High,
            "PREVENT-ASCVD High Risk (>= 10%): แนะนำลด LDL-C อย่างเข้มข้น (High-intensity Statin) และควบคุมความดันโลหิต (< 130/80 mmHg)",
        )
    };

    Ok(Prevent10YearResult {
        total_cvd_10yr_percent: total_cvd,
        ascvd_10yr_percent: ascvd,
        ascvd_category_2026: cat,
        elevated_total_cvd_for_htn_guideline: elevated_htn,
        clinical_guidance: guidance,
    })
}
