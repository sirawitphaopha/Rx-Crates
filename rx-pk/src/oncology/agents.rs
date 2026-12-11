use super::core::{
    calculate_bsa_chemo_dose, calculate_mesna_uroprotection, evaluate_anthracycline_cumulative,
    AnthracyclineAgent, AnthracyclineCumulativeResult, MesnaPlan, MesnaProtocol,
};
use super::{check_non_negative, check_positive, ChemoAgent, ChemoDiluent, OncologyError};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ChemoAgentPrepPlan {
    pub agent: ChemoAgent,
    pub base_dose_mg: f64,
    pub organ_adjusted_percent: f64,
    pub final_dose_mg: f64,
    pub diluent: ChemoDiluent,
    pub volume_ml: f64,
    pub concentration_mg_per_ml: f64,
    pub infusion_duration_minutes: f64,
    pub pump_rate_ml_per_hr: f64,
    pub requires_non_pvc: bool,
    pub requires_inline_filter_022um: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_cisplatin(
    bsa_m2: f64,
    mg_per_m2: f64,
    crcl_ml_min: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if diluent != ChemoDiluent::Nss {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Cisplatin",
            reason: "ต้องผสมใน NSS (0.9% NaCl) เท่านั้น! ห้ามผสมใน D5W เพราะขาด Chloride ion ทำให้ยาเสื่อมความคงตัวและเพิ่มพิษต่อไต",
        });
    }

    if crcl < 45.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Cisplatin",
            reason: "CrCl < 45 mL/min: ห้ามใช้ Cisplatin (เสี่ยงไตวายเฉียบพลันและพิษต่อหูรุนแรง) — พิจารณาเปลี่ยนเป็น Carboplatin หรือสูตร Non-cisplatin",
        });
    }

    let (pct, organ_note) = if crcl < 60.0 {
        (
            75.0,
            "CrCl 45–59 mL/min: ลดขนาด Cisplatin เหลือ 75% (หรือแบ่งให้ 2 วัน) ร่วมกับ Pre/Post Hydration NSS 1–2 L + MgSO4 + KCl และใช้ยาต้านอาเจียน HEC ครบชุด (ห้ามใช้อุปกรณ์ที่มีอะลูมิเนียม)",
        )
    } else {
        (
            100.0,
            "CrCl >= 60 mL/min: ให้ขนาด 100% ใน NSS ร่วมกับ Pre/Post Hydration (NSS 1–2 L + MgSO4 + KCl + Mannitol หากขนาด >= 60–100 mg/m²) และยาต้านอาเจียน HEC ครบชุด ห้ามใช้อุปกรณ์ที่มีอะลูมิเนียม",
        )
    };

    let reduction = 100.0 - pct;
    let bsa_res = calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, reduction, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Cisplatin,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: organ_note,
    })
}

pub fn plan_carboplatin(
    target_auc: f64,
    gfr_ml_min: f64,
    apply_fda_gfr_cap: bool,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let auc = check_positive("target_auc", target_auc)?;
    if auc > 10.0 {
        return Err(OncologyError::OutOfRange {
            field: "target_auc",
            value: auc,
            min: 0.5,
            max: 10.0,
        });
    }
    let gfr = check_positive("gfr_ml_min", gfr_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::D5W | ChemoDiluent::Nss) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Carboplatin",
            reason: "ต้องผสมใน D5W (แนะนำ — คงตัว 24 ชม.) หรือ NSS (ควรให้หมดภายใน 8 ชม.)",
        });
    }

    let gfr_used = if apply_fda_gfr_cap {
        gfr.min(125.0)
    } else {
        gfr
    };
    let raw_dose = auc * (gfr_used + 25.0);
    let final_dose = (raw_dose / 5.0).round() * 5.0;
    let conc = final_dose / vol;

    if conc < 0.5 - 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Carboplatin",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.5,
            max_mg_per_ml: 10.0,
        });
    }

    let guidance = if diluent == ChemoDiluent::Nss {
        "Carboplatin ใน NSS คงตัวสั้นกว่า D5W (แนะนำให้หมดภายใน 8 ชม. ที่อุณหภูมิห้อง) ห้ามใช้อุปกรณ์ที่มีอะลูมิเนียม และระวังภาวะแพ้รุนแรง (Hypersensitivity) หากเคยรับยา >= 6 รอบ"
    } else if apply_fda_gfr_cap && gfr > 125.0 {
        "GFR ถูกจำกัดเพดานที่ 125 mL/min ตามแนวทาง FDA/GOG (เช่น AUC 6 <= 900 mg) ผสมใน D5W หยดนาน 30–60 นาที ห้ามใช้อุปกรณ์ที่มีอะลูมิเนียม"
    } else {
        "Carboplatin ใน D5W หยดนาน 30–60 นาที ห้ามใช้อุปกรณ์ที่มีอะลูมิเนียม (หาก AUC >= 4 แนะนำให้ยาต้านอาเจียนกลุ่ม HEC/NK1 ร่วมด้วย)"
    };

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Carboplatin,
        base_dose_mg: raw_dose,
        organ_adjusted_percent: 100.0,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: guidance,
    })
}

pub fn plan_oxaliplatin(
    bsa_m2: f64,
    mg_per_m2: f64,
    crcl_ml_min: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if diluent != ChemoDiluent::D5W {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Oxaliplatin",
            reason: "ห้ามผสมใน NSS หรือสารน้ำที่มี Chloride เด็ดขาด! ต้องผสมและ Flush สายด้วย D5W เท่านั้น (ป้องกันการตกตะกอนและสลายตัว)",
        });
    }

    let (pct, note) = if crcl < 30.0 {
        (
            75.0,
            "CrCl < 30 mL/min: ลดขนาด Oxaliplatin (เช่น จาก 85 เหลือ 65 mg/m² หรือลด 25%) ผสมและ Flush สายด้วย D5W เท่านั้น! หยดนาน 2 ชม. เตือนผู้ป่วยหลีกเลี่ยงเครื่องดื่ม/อากาศเย็น",
        )
    } else {
        (
            100.0,
            "ผสมและ Flush สายด้วย D5W เท่านั้น (ห้ามใช้อุปกรณ์ที่มีอะลูมิเนียม/ห้ามผสมรวมกับ 5-FU ในสายเดียวกันโดยไม่ใช้ Y-site ที่เหมาะสม) หยดนาน 2 ชม. (ยืดเป็น 6 ชม. หากมี Laryngopharyngeal Dysesthesia)",
        )
    };

    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;
    let conc = final_dose / vol;

    if conc < 0.2 - 1e-6 || conc > 2.0 + 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Oxaliplatin",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.2,
            max_mg_per_ml: 2.0,
        });
    }

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Oxaliplatin,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct AnthracyclinePrepPlan {
    pub prep: ChemoAgentPrepPlan,
    pub cumulative_cardiotoxicity: AnthracyclineCumulativeResult,
}

#[allow(clippy::too_many_arguments)]
pub fn plan_doxorubicin(
    bsa_m2: f64,
    mg_per_m2: f64,
    total_bilirubin_mg_dl: f64,
    prior_dox_equiv_mg_m2: f64,
    prior_mediastinal_radiation: bool,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<AnthracyclinePrepPlan, OncologyError> {
    let bili = check_positive("total_bilirubin_mg_dl", total_bilirubin_mg_dl)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Doxorubicin",
            reason: "ต้องผสมใน NSS หรือ D5W เท่านั้น (ห้ามผสมรวมกับ Heparin หรือ 5-FU เพราะตกตะกอน)",
        });
    }

    if bili > 5.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Doxorubicin",
            reason: "Total Bilirubin > 5.0 mg/dL: ห้ามให้ Doxorubicin (เสี่ยงพิษรุนแรงต่อไขกระดูกและเยื่อบุทางเดินอาหารจากการขจัดทางน้ำดีลดลง)",
        });
    }

    let (pct, note) = if bili > 3.0 {
        (
            25.0,
            "Total Bilirubin 3.1–5.0 mg/dL: ลดขนาด Doxorubicin เหลือ 25%! DNA-Binding Vesicant (ตรวจ Blood return ก่อนและระหว่างให้ยา, แจ้งเตือนปัสสาวะสีแดง)",
        )
    } else if bili >= 1.2 {
        (
            50.0,
            "Total Bilirubin 1.2–3.0 mg/dL: ลดขนาด Doxorubicin เหลือ 50%! DNA-Binding Vesicant (ห้ามประคบอุ่นหากรั่วซึม, เตรียม Dexrazoxane)",
        )
    } else {
        (
            100.0,
            "Doxorubicin 100% (DNA-Binding Vesicant): บริหารผ่านเส้นเลือดดำขนาดใหญ่หรือ Central Line, ตรวจ Blood return สม่ำเสมอ และแจ้งผู้ป่วยเรื่องปัสสาวะสีแดง 1–2 วัน",
        )
    };

    let adjusted_mg_per_m2 = mg_per_m2 * (pct / 100.0);
    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    let cum = evaluate_anthracycline_cumulative(
        &[(AnthracyclineAgent::Doxorubicin, prior_dox_equiv_mg_m2)],
        AnthracyclineAgent::Doxorubicin,
        adjusted_mg_per_m2,
        prior_mediastinal_radiation,
    )?;

    let prep = ChemoAgentPrepPlan {
        agent: ChemoAgent::Doxorubicin,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    };

    Ok(AnthracyclinePrepPlan {
        prep,
        cumulative_cardiotoxicity: cum,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn plan_epirubicin(
    bsa_m2: f64,
    mg_per_m2: f64,
    total_bilirubin_mg_dl: f64,
    ast_times_uln: f64,
    prior_dox_equiv_mg_m2: f64,
    prior_mediastinal_radiation: bool,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<AnthracyclinePrepPlan, OncologyError> {
    let bili = check_positive("total_bilirubin_mg_dl", total_bilirubin_mg_dl)?;
    let ast_x = check_positive("ast_times_uln", ast_times_uln)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Epirubicin",
            reason: "ต้องผสมใน NSS หรือ D5W เท่านั้น (ห้ามผสมรวมกับสารละลายด่างหรือ Heparin)",
        });
    }

    if bili > 5.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Epirubicin",
            reason: "Total Bilirubin > 5.0 mg/dL: ห้ามให้ Epirubicin (ภาวะตับบกพร่องรุนแรง)",
        });
    }

    let (pct, note) = if bili > 3.0 || ast_x > 4.0 {
        (
            25.0,
            "Bilirubin > 3.0 mg/dL หรือ AST > 4x ULN: ลดขนาด Epirubicin เหลือ 25%! DNA-Binding Vesicant (ประคบเย็น + Dexrazoxane หากรั่วซึม)",
        )
    } else if bili >= 1.2 || ast_x >= 2.0 {
        (
            50.0,
            "Bilirubin 1.2–3.0 mg/dL หรือ AST 2–4x ULN: ลดขนาด Epirubicin เหลือ 50%! DNA-Binding Vesicant",
        )
    } else {
        (
            100.0,
            "Epirubicin 100% (DNA-Binding Vesicant, เพดานสะสมเดี่ยว 900 mg/m²): ตรวจ Blood return สม่ำเสมอ และแจ้งผู้ป่วยเรื่องปัสสาวะสีแดง",
        )
    };

    let adjusted_mg_per_m2 = mg_per_m2 * (pct / 100.0);
    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    let cum = evaluate_anthracycline_cumulative(
        &[(AnthracyclineAgent::Doxorubicin, prior_dox_equiv_mg_m2)],
        AnthracyclineAgent::Epirubicin,
        adjusted_mg_per_m2,
        prior_mediastinal_radiation,
    )?;

    let prep = ChemoAgentPrepPlan {
        agent: ChemoAgent::Epirubicin,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    };

    Ok(AnthracyclinePrepPlan {
        prep,
        cumulative_cardiotoxicity: cum,
    })
}

pub fn plan_paclitaxel(
    bsa_m2: f64,
    mg_per_m2: f64,
    total_bilirubin_mg_dl: f64,
    ast_times_uln: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let bili = check_positive("total_bilirubin_mg_dl", total_bilirubin_mg_dl)?;
    let ast_x = check_positive("ast_times_uln", ast_times_uln)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Paclitaxel",
            reason: "ต้องผสมใน NSS หรือ D5W ในขวดแก้ว/ถุง Non-PVC เท่านั้น",
        });
    }

    if bili > 5.0 || ast_x >= 10.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Paclitaxel",
            reason: "Bilirubin > 5.0 mg/dL หรือ AST >= 10x ULN: ห้ามให้ Paclitaxel (เสี่ยงกดไขกระดูกรุนแรงและพิษต่อระบบประสาท)",
        });
    }

    let (pct, note) = if bili > 2.0 {
        (
            50.0,
            "Bilirubin > 2.0 mg/dL: ลดขนาด Paclitaxel ลง ~50%! ต้องใช้ถุง/สาย Non-PVC + In-line Filter 0.22 µm และให้ Premedication (Dexa + Antihistamine + H2) ก่อนหยดทุกครั้ง",
        )
    } else if bili > 1.5 || ast_x > 2.0 {
        (
            75.0,
            "ตับบกพร่องเล็กน้อย–ปานกลาง: ลดขนาด Paclitaxel เหลือ ~75% (อ้างอิงตารางปรับตามรอบ 3-hr vs 24-hr) ต้องใช้ Non-PVC + Filter 0.22 µm + Premedication ครบชุด",
        )
    } else {
        (
            100.0,
            "Paclitaxel 100%: ต้องใช้ขวดแก้ว/Non-PVC + In-line Filter 0.22 µm เสมอ! ให้ Premedication (Dexamethasone + CPM/Diphenhydramine + H2-blocker) และเฝ้าระวัง Hypersensitivity ช่วง 10–15 นาทีแรก",
        )
    };

    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(5.0))?;
    let final_dose = bsa_res.practical_rounded_mg;
    let conc = final_dose / vol;

    if conc < 0.3 - 1e-6 || conc > 1.2 + 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Paclitaxel",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.3,
            max_mg_per_ml: 1.2,
        });
    }

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Paclitaxel,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: true,
        requires_inline_filter_022um: true,
        clinical_guidance: note,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn plan_docetaxel(
    bsa_m2: f64,
    mg_per_m2: f64,
    bilirubin_times_uln: f64,
    transaminase_times_uln: f64,
    alp_times_uln: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let bili_x = check_positive("bilirubin_times_uln", bilirubin_times_uln)?;
    let ast_x = check_positive("transaminase_times_uln", transaminase_times_uln)?;
    let alp_x = check_positive("alp_times_uln", alp_times_uln)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Docetaxel",
            reason: "ต้องผสมใน NSS หรือ D5W ในถุง Non-PVC เท่านั้น",
        });
    }

    if bili_x > 1.0 || (ast_x > 1.5 && alp_x > 2.5) {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Docetaxel",
            reason: "FDA Boxed Warning! ห้ามใช้ Docetaxel เมื่อ Bilirubin > ULN หรือ (AST/ALT > 1.5x ULN ร่วมกับ ALP > 2.5x ULN) เพราะเสี่ยงเสียชีวิตจากพิษต่อไขกระดูกและ Sepsis สูงมาก",
        });
    }

    let bsa_res = calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 0.0, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;
    let conc = final_dose / vol;

    if conc < 0.3 - 1e-6 || conc > 0.74 + 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Docetaxel",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.3,
            max_mg_per_ml: 0.74,
        });
    }

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Docetaxel,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: 100.0,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: true,
        requires_inline_filter_022um: false,
        clinical_guidance: "Docetaxel 100%: ใช้ถุง/สาย Non-PVC เท่านั้น ความเข้มข้น 0.3–0.74 mg/mL (ไม่จำเป็นต้องใช้ Filter 0.22 µm) หยดนาน 1 ชม. และต้องให้ Oral Dexamethasone 8 mg BID นาน 3 วัน (เริ่ม 1 วันก่อนเคมีบำบัด)",
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FluorouracilMode {
    Bolus,
    ContinuousInfusion,
}

pub fn plan_fluorouracil_iv(
    bsa_m2: f64,
    mg_per_m2: f64,
    mode: FluorouracilMode,
    total_bilirubin_mg_dl: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_hours: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let bili = check_positive("total_bilirubin_mg_dl", total_bilirubin_mg_dl)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let hrs = check_positive("infusion_hours", infusion_hours)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "5-Fluorouracil (5-FU)",
            reason: "ต้องผสมใน NSS หรือ D5W เท่านั้น (ห้ามผสมในถุงเดียวกับ Doxorubicin, Cisplatin หรือ Diazepam)",
        });
    }

    if bili > 5.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "5-Fluorouracil (5-FU)",
            reason: "Total Bilirubin > 5.0 mg/dL: แนะนำงดหรือหลีกเลี่ยง 5-FU (เสี่ยงพิษรุนแรงต่อไขกระดูกและทางเดินอาหาร)",
        });
    }

    let bsa_res = calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 0.0, None, Some(50.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    let guidance = match mode {
        FluorouracilMode::Bolus => {
            "5-FU Bolus: ให้ตามหลัง Leucovorin (ตามโปรโตคอล FOLFOX/FOLFIRI) เฝ้าระวัง Neutropenia, Mucositis และภาวะ DPD Deficiency (พิษรุนแรงผิดปกติในรอบแรก)"
        }
        FluorouracilMode::ContinuousInfusion => {
            "5-FU Continuous Infusion (เช่น 46 ชม. ผ่าน Elastomeric Pump): เตรียมใน NSS หรือ D5W ป้องกันแสง และให้คำแนะนำผู้ป่วยเรื่องการสังเกตลูกโป่งปั๊มยุบตัว อาการแผลในปาก ท้องเสีย และ Hand-Foot Syndrome"
        }
    };

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Fluorouracil,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: 100.0,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: hrs * 60.0,
        pump_rate_ml_per_hr: vol / hrs,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CapecitabineOralPlan {
    pub base_dose_per_administration_mg: f64,
    pub renal_adjusted_percent: f64,
    pub target_dose_per_administration_mg: f64,
    pub tablets_500mg_per_dose: u8,
    pub tablets_150mg_per_dose: u8,
    pub actual_dose_per_administration_mg: f64,
    pub actual_daily_dose_mg: f64,
    pub deviation_percent: f64,
    pub clinical_guidance: &'static str,
}

fn solve_capecitabine_tablets(target_mg: f64) -> (u8, u8, f64) {
    let max_500 = ((target_mg / 500.0).ceil() as u8).saturating_add(1);
    let mut best: Option<(u8, u8, f64, f64)> = None;

    for n500 in 0..=max_500 {
        for n150 in 0..=3_u8 {
            if n500 == 0 && n150 == 0 {
                continue;
            }
            let achieved = (f64::from(n500) * 500.0) + (f64::from(n150) * 150.0);
            let diff = (achieved - target_mg).abs();

            let replace = match best {
                None => true,
                Some((b500, b150, _, bdiff)) => {
                    if (diff - bdiff).abs() < 1e-6 {
                        (n500 + n150) < (b500 + b150)
                    } else {
                        diff < bdiff
                    }
                }
            };
            if replace {
                best = Some((n500, n150, achieved, diff));
            }
        }
    }

    let (n500, n150, achieved, _) = best.unwrap_or((1, 0, 500.0, 0.0));
    (n500, n150, achieved)
}

pub fn plan_capecitabine_oral(
    bsa_m2: f64,
    mg_per_m2_per_dose: f64,
    crcl_ml_min: f64,
) -> Result<CapecitabineOralPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;

    if crcl < 30.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Capecitabine",
            reason: "CrCl < 30 mL/min: ห้ามใช้ Capecitabine เด็ดขาด (เสี่ยงพิษรุนแรงถึงชีวิตต่อไขกระดูกและทางเดินอาหาร)",
        });
    }

    let (pct, note) = if crcl <= 50.0 {
        (
            75.0,
            "CrCl 30–50 mL/min: ลดขนาด Capecitabine เหลือ 75% รับประทานหลังอาหารภายใน 30 นาที วันละ 2 ครั้ง (ห่างกัน 12 ชม.) เตือนอันตรกิริยารุนแรงกับ Warfarin และเฝ้าระวัง Hand-Foot Syndrome/ท้องเสีย",
        )
    } else {
        (
            100.0,
            "Capecitabine 100%: รับประทานหลังอาหารภายใน 30 นาที วันละ 2 ครั้ง (เช้า–เย็น) ห้ามบดหรือเคี้ยวเม็ดยา เตือนอันตรกิริยารุนแรงกับ Warfarin (INR พุ่งสูง) และเฝ้าระวัง Hand-Foot Syndrome",
        )
    };

    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2_per_dose, 100.0 - pct, None, None)?;
    let target_dose = bsa_res.reduced_dose_mg;
    let (n500, n150, actual_dose) = solve_capecitabine_tablets(target_dose);
    let dev_pct = ((actual_dose - target_dose) / target_dose) * 100.0;

    Ok(CapecitabineOralPlan {
        base_dose_per_administration_mg: bsa_res.full_raw_dose_mg,
        renal_adjusted_percent: pct,
        target_dose_per_administration_mg: target_dose,
        tablets_500mg_per_dose: n500,
        tablets_150mg_per_dose: n150,
        actual_dose_per_administration_mg: actual_dose,
        actual_daily_dose_mg: actual_dose * 2.0,
        deviation_percent: dev_pct,
        clinical_guidance: note,
    })
}

pub fn plan_gemcitabine(
    bsa_m2: f64,
    mg_per_m2: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Gemcitabine",
            reason: "ต้องผสมใน NSS (แนะนำเป็นหลัก) หรือ D5W เท่านั้น (ความเข้มข้นขั้นต่ำ >= 0.1 mg/mL)",
        });
    }

    if mins > 60.0 {
        return Err(OncologyError::SafetyViolation {
            drug_name: "Gemcitabine",
            reason: "ห้ามหยด Gemcitabine นานเกิน 60 นาที (มาตรฐานต้องหยด 30 นาที)! การหยดนานขึ้นจะเพิ่มพิษกดไขกระดูกและ Flu-like toxicity อย่างรุนแรง",
        });
    }

    let bsa_res = calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 0.0, None, Some(50.0))?;
    let final_dose = bsa_res.practical_rounded_mg;
    let conc = final_dose / vol;

    if conc < 0.1 - 1e-6 || conc > 40.0 + 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Gemcitabine",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.1,
            max_mg_per_ml: 40.0,
        });
    }

    let guidance = if mins > 35.0 {
        "หมายเหตุ: ระยะเวลาหยดมาตรฐานของ Gemcitabine คือ 30 นาที (ไม่ควรเกิน 60 นาที) ห้ามแช่ตู้เย็นหลังผสมเพราะยาจะตกผลึก!"
    } else {
        "Gemcitabine หยด 30 นาทีใน NSS (ห้ามแช่ตู้เย็นหลังละลาย/ผสมเพราะตกผลึก เก็บที่อุณหภูมิห้องใช้ภายใน 24 ชม.)"
    };

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Gemcitabine,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: 100.0,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MethotrexatePrepPlan {
    pub prep: ChemoAgentPrepPlan,
    pub is_high_dose_mtx: bool,
    pub leucovorin_rescue_start_hours: Option<u8>,
    pub requires_urine_alkalinization: bool,
    pub third_space_fluid_warning: bool,
}

pub fn plan_methotrexate_iv(
    bsa_m2: f64,
    mg_per_m2: f64,
    crcl_ml_min: f64,
    has_third_space_fluid: bool,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_hours: f64,
) -> Result<MethotrexatePrepPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let hrs = check_positive("infusion_hours", infusion_hours)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Methotrexate IV",
            reason: "ต้องผสมใน D5W หรือ NSS เท่านั้น (สำหรับ High-Dose นิยมใช้สารน้ำที่มี NaHCO3 ร่วมแยกสาย/ตามโปรโตคอล)",
        });
    }

    let is_high_dose = mg_per_m2 >= 500.0;

    if is_high_dose && crcl < 50.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "High-Dose Methotrexate",
            reason: "CrCl < 50 mL/min: ห้ามให้ High-Dose MTX (>= 500 mg/m²) เพราะการขจัดยาช้ามากจนเกิดไตวายและกดไขกระดูกถึงชีวิต",
        });
    }
    if is_high_dose && has_third_space_fluid {
        return Err(OncologyError::SafetyViolation {
            drug_name: "High-Dose Methotrexate",
            reason: "พบ Third-Space Fluid (Ascites / Pleural Effusion)! ห้ามเริ่ม High-Dose MTX จนกว่าจะระบายน้ำออกก่อน เพราะยาจะสะสมและปล่อยกลับเข้ากระแสเลือดช้าจนเป็นพิษรุนแรง",
        });
    }
    if !is_high_dose && crcl < 10.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Methotrexate IV",
            reason: "CrCl < 10 mL/min: ห้ามใช้ Methotrexate (เสี่ยงพิษรุนแรงจากการคั่งของยา)",
        });
    }

    let (pct, note) = if is_high_dose {
        (
            100.0,
            "High-Dose MTX: 1) ต้องทำ Hydration + Urine Alkalinization (คุม Urine pH >= 7.0 ก่อนเริ่มและตลอดการรักษา) 2) หยุด NSAIDs, PPI, Bactrim, Penicillins 3) เริ่ม Leucovorin Rescue ที่ 24 ชม. และเจาะระดับ MTX ที่ 24, 48, 72 ชม. (จนกว่า < 0.05–0.1 µmol/L)",
        )
    } else if crcl <= 50.0 {
        (
            50.0,
            "Standard-Dose MTX (CrCl 10–50 mL/min): ลดขนาดยาเหลือ 50% หลีกเลี่ยง NSAIDs/Bactrim/PPI และติดตาม CBC + SCr",
        )
    } else {
        (
            100.0,
            "Standard-Dose MTX 100%: หลีกเลี่ยงการใช้ร่วมกับ NSAIDs, Bactrim (TMP-SMX) และติดตาม CBC, LFT, SCr",
        )
    };

    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(5.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    let prep = ChemoAgentPrepPlan {
        agent: ChemoAgent::Methotrexate,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: hrs * 60.0,
        pump_rate_ml_per_hr: vol / hrs,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    };

    Ok(MethotrexatePrepPlan {
        prep,
        is_high_dose_mtx: is_high_dose,
        leucovorin_rescue_start_hours: if is_high_dose { Some(24) } else { None },
        requires_urine_alkalinization: is_high_dose,
        third_space_fluid_warning: has_third_space_fluid,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct AlkylatorPrepPlan {
    pub prep: ChemoAgentPrepPlan,
    pub mesna_plan: Option<MesnaPlan>,
}

pub fn plan_cyclophosphamide(
    bsa_m2: f64,
    mg_per_m2: f64,
    crcl_ml_min: f64,
    mesna_protocol: MesnaProtocol,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<AlkylatorPrepPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Cyclophosphamide",
            reason: "ต้องผสมใน NSS หรือ D5W เท่านั้น (ละลายผงยาด้วย NSS หรือ SWI ก่อนเจือจาง)",
        });
    }

    let pct = if crcl < 10.0 { 75.0 } else { 100.0 };
    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(10.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    let needs_mesna = mg_per_m2 >= 1_000.0;
    let mesna_plan = if needs_mesna {
        Some(calculate_mesna_uroprotection(final_dose, mesna_protocol)?)
    } else {
        None
    };

    let guidance = if needs_mesna {
        "High-Dose Cyclophosphamide (>= 1,000 mg/m²): แนะนำให้ Mesna ร่วมกับ IV Hydration ปริมาณมากเพื่อป้องกัน Hemorrhagic Cystitis และตรวจ Urinalysis หาเลือดในปัสสาวะ"
    } else if crcl < 10.0 {
        "CrCl < 10 mL/min: ลดขนาด Cyclophosphamide เหลือ 75% แนะนำดื่มน้ำมากและปัสสาวะบ่อย (ควรให้ยาช่วงเช้าเพื่อลดการคั่งค้างในกระเพาะปัสสาวะตอนกลางคืน)"
    } else {
        "Cyclophosphamide 100%: แนะนำให้ยาช่วงเช้า ดื่มน้ำมากๆ และปัสสาวะบ่อยทุก 2–3 ชม. เพื่อป้องกันกระเพาะปัสสาวะอักเสบ (หากใช้ร่วมกับ Doxorubicin จัดเป็น HEC)"
    };

    let prep = ChemoAgentPrepPlan {
        agent: ChemoAgent::Cyclophosphamide,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: guidance,
    };

    Ok(AlkylatorPrepPlan { prep, mesna_plan })
}

pub fn plan_ifosfamide(
    bsa_m2: f64,
    mg_per_m2_per_day: f64,
    crcl_ml_min: f64,
    mesna_protocol: MesnaProtocol,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<AlkylatorPrepPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W | ChemoDiluent::Lrs) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Ifosfamide",
            reason: "ต้องผสมใน NSS, D5W หรือ LRS เท่านั้น",
        });
    }

    let pct = if crcl < 10.0 { 75.0 } else { 100.0 };
    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2_per_day, 100.0 - pct, None, Some(50.0))?;
    let final_dose = bsa_res.practical_rounded_mg;

    let mesna = calculate_mesna_uroprotection(final_dose, mesna_protocol)?;

    let guidance = "Ifosfamide (บังคับให้ Mesna + Hydration >= 2 L/day ทุกครั้ง!): ตรวจ UA หา Hematuria ก่อนให้ยาทุกวัน และเฝ้าระวัง Ifosfamide Encephalopathy (สับสน/ง่วงซึม/ประสาทหลอน — หากเกิดให้หยุดยาและพิจารณา Methylene Blue 50 mg IV q4–6h)";

    let prep = ChemoAgentPrepPlan {
        agent: ChemoAgent::Ifosfamide,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: guidance,
    };

    Ok(AlkylatorPrepPlan {
        prep,
        mesna_plan: Some(mesna),
    })
}

pub fn plan_vincristine(
    bsa_m2: f64,
    mg_per_m2: f64,
    total_bilirubin_mg_dl: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    is_minibag: bool,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let bili = check_positive("total_bilirubin_mg_dl", total_bilirubin_mg_dl)?;
    let vol = check_positive("volume_ml", volume_ml)?;

    if !is_minibag || vol < 25.0 {
        return Err(OncologyError::SafetyViolation {
            drug_name: "Vincristine",
            reason: "FATAL IF GIVEN INTRATHECALLY! ตามมาตรฐาน WHO/ISMP ห้ามเตรียม Vincristine ใส่ Syringe เด็ดขาด — ต้องผสมใน Minibag ปริมาตร 25–50 mL (มาตรฐาน 50 mL NSS) เท่านั้น!",
        });
    }

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Vincristine",
            reason: "ต้องผสมใน Minibag NSS (แนะนำ) หรือ D5W เท่านั้น",
        });
    }

    if bili > 3.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Vincristine",
            reason: "Total Bilirubin > 3.0 mg/dL: ห้ามให้ Vincristine (เสี่ยงพิษต่อระบบประสาทรุนแรงและลำไส้อืดเฉียบพลัน)",
        });
    }

    let (pct, note) = if bili >= 1.5 {
        (
            50.0,
            "Total Bilirubin 1.5–3.0 mg/dL: ลดขนาด Vincristine เหลือ 50%! ติดฉลาก 'FOR IV USE ONLY — FATAL IF GIVEN BY OTHER ROUTES' ใน Minibag หยด 5–10 นาที (Vesicant: ประคบอุ่น + Hyaluronidase หากรั่วซึม)",
        )
    } else {
        (
            100.0,
            "Vincristine (Hard Cap 2.0 mg/dose): เตรียมใน Minibag 50 mL NSS หยด 5–10 นาที ติดฉลาก 'FOR IV USE ONLY — FATAL IF GIVEN BY OTHER ROUTES' เฝ้าระวังชาปลายมือปลายเท้าและท้องผูก",
        )
    };

    let capped_full = calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 0.0, Some(2.0), None)?;
    let final_dose = ((capped_full.capped_dose_mg * (pct / 100.0)) * 10.0).round() / 10.0;
    let mins = 10.0;

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Vincristine,
        base_dose_mg: capped_full.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: final_dose / vol,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    })
}

pub fn plan_irinotecan(
    bsa_m2: f64,
    mg_per_m2: f64,
    total_bilirubin_mg_dl: f64,
    ugt1a1_poor_metabolizer: bool,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let bili = check_positive("total_bilirubin_mg_dl", total_bilirubin_mg_dl)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::D5W | ChemoDiluent::Nss) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Irinotecan",
            reason: "ต้องผสมใน D5W (แนะนำ) หรือ NSS เท่านั้น",
        });
    }

    if bili > 2.0 {
        return Err(OncologyError::ContraindicatedByOrganFunction {
            drug_name: "Irinotecan",
            reason: "Total Bilirubin > 2.0 mg/dL: ห้ามใช้ Irinotecan (เสี่ยง Severe Neutropenia และท้องเสียรุนแรงถึงชีวิตจากการขจัด SN-38 ลดลง)",
        });
    }

    let (pct, note) = if ugt1a1_poor_metabolizer {
        (
            70.0,
            "UGT1A1 Poor Metabolizer (*28/*28 หรือ *6/*6): ลดขนาด Irinotecan เริ่มต้นเหลือ 70% (-30%) เพื่อลดความเสี่ยง Febrile Neutropenia และท้องเสียรุนแรง (เตรียม Atropine สำหรับ Early และ Loperamide สำหรับ Late Diarrhea)",
        )
    } else if bili > 1.5 {
        (
            75.0,
            "Total Bilirubin 1.5–2.0 mg/dL: พิจารณาลดขนาด Irinotecan เริ่มต้นลง ~25% และติดตาม CBC/อาการท้องเสียใกล้ชิด",
        )
    } else {
        (
            100.0,
            "Irinotecan 100% ใน D5W/NSS หยดนาน 90 นาที: เตรียม Atropine 0.25–1 mg IV/SC สำหรับ Early Cholinergic Diarrhea (< 24h) และจ่าย Loperamide กลับบ้านสำหรับ Late Diarrhea (> 24h)",
        )
    };

    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;
    let conc = final_dose / vol;

    if conc < 0.12 - 1e-6 || conc > 2.8 + 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Irinotecan",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.12,
            max_mg_per_ml: 2.8,
        });
    }

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Irinotecan,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    })
}

pub fn plan_etoposide(
    bsa_m2: f64,
    mg_per_m2: f64,
    crcl_ml_min: f64,
    diluent: ChemoDiluent,
    volume_ml: f64,
    infusion_minutes: f64,
) -> Result<ChemoAgentPrepPlan, OncologyError> {
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let vol = check_positive("volume_ml", volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, ChemoDiluent::Nss | ChemoDiluent::D5W) {
        return Err(OncologyError::IncompatibleDiluent {
            drug_name: "Etoposide",
            reason: "ต้องผสมใน NSS หรือ D5W เท่านั้น",
        });
    }

    if mins < 30.0 {
        return Err(OncologyError::SafetyViolation {
            drug_name: "Etoposide",
            reason: "ห้ามหยด Etoposide เร็วกว่า 30 นาที (เสี่ยงภาวะความดันโลหิตตกเฉียบพลัน — Severe Hypotension)! แนะนำหยดนาน 30–60 นาที",
        });
    }

    let (pct, note) = if crcl < 15.0 {
        (
            50.0,
            "CrCl < 15 mL/min: ลดขนาด Etoposide เหลือ 50%! ความเข้มข้นต้อง <= 0.4 mg/mL (ห้ามแช่ตู้เย็นเพราะตกตะกอน) หยดนาน 30–60 นาที",
        )
    } else if crcl <= 50.0 {
        (
            75.0,
            "CrCl 15–50 mL/min: ลดขนาด Etoposide เหลือ 75%! ความเข้มข้นต้อง <= 0.4 mg/mL (เก็บที่อุณหภูมิห้อง ห้ามแช่ตู้เย็น) หยดนาน 30–60 นาที",
        )
    } else {
        (
            100.0,
            "Etoposide 100%: ความเข้มข้นต้อง <= 0.4 mg/mL (0.2 mg/mL คงตัว 96 ชม., 0.4 mg/mL คงตัว 24 ชม. ที่อุณหภูมิห้อง ห้ามแช่ตู้เย็น!) หยดนาน 30–60 นาทีและติดตาม BP",
        )
    };

    let bsa_res =
        calculate_bsa_chemo_dose(bsa_m2, mg_per_m2, 100.0 - pct, None, Some(1.0))?;
    let final_dose = bsa_res.practical_rounded_mg;
    let conc = final_dose / vol;

    if conc > 0.4 + 1e-6 {
        return Err(OncologyError::ConcentrationOutOfRange {
            drug_name: "Etoposide",
            actual_mg_per_ml: conc,
            min_mg_per_ml: 0.05,
            max_mg_per_ml: 0.4,
        });
    }

    Ok(ChemoAgentPrepPlan {
        agent: ChemoAgent::Etoposide,
        base_dose_mg: bsa_res.full_raw_dose_mg,
        organ_adjusted_percent: pct,
        final_dose_mg: final_dose,
        diluent,
        volume_ml: vol,
        concentration_mg_per_ml: conc,
        infusion_duration_minutes: mins,
        pump_rate_ml_per_hr: (vol / mins) * 60.0,
        requires_non_pvc: false,
        requires_inline_filter_022um: false,
        clinical_guidance: note,
    })
}
