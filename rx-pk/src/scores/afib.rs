#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cha2ds2VascInput {
    pub chf: bool,
    pub hypertension: bool,
    pub age_years: u8,
    pub diabetes: bool,
    pub prior_stroke_tia_te: bool,
    pub vascular_disease: bool,
    pub is_female: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Cha2ds2VascResult {
    pub score: u8,
    pub estimated_annual_stroke_risk_percent: f64,
    pub anticoagulation_recommended: bool,
    pub clinical_guidance: &'static str,
}

#[must_use]
pub fn evaluate_cha2ds2_vasc(input: &Cha2ds2VascInput) -> Cha2ds2VascResult {
    let mut score: u8 = 0;
    if input.chf {
        score += 1;
    }
    if input.hypertension {
        score += 1;
    }
    if input.age_years >= 75 {
        score += 2;
    } else if input.age_years >= 65 {
        score += 1;
    }
    if input.diabetes {
        score += 1;
    }
    if input.prior_stroke_tia_te {
        score += 2;
    }
    if input.vascular_disease {
        score += 1;
    }
    if input.is_female {
        score += 1;
    }

    let annual_risk = match score {
        0 => 0.2,
        1 => 0.6,
        2 => 2.2,
        3 => 3.2,
        4 => 4.8,
        5 => 7.2,
        6 => 9.7,
        7 => 11.2,
        8 => 10.8,
        _ => 12.2,
    };

    let non_sex_score = if input.is_female {
        score.saturating_sub(1)
    } else {
        score
    };

    let (rec, guidance) = if non_sex_score >= 2 {
        (
            true,
            "ความเสี่ยงสูง (ชาย >= 2, หญิง >= 3): แนะนำให้เริ่มยาต้านการแข็งตัวของเลือด (DOAC หรือ Warfarin คุม INR 2.0–3.0) หากไม่มีข้อห้าม",
        )
    } else if non_sex_score == 1 {
        (
            false,
            "ความเสี่ยงปานกลาง (ชาย 1, หญิง 2): พิจารณาเริ่ม OAC เป็นรายบุคคลโดยชั่งน้ำหนักร่วมกับความเสี่ยงเลือดออก (HAS-BLED) และความต้องการผู้ป่วย",
        )
    } else {
        (
            false,
            "ความเสี่ยงต่ำ (ชาย 0, หญิง 1 จากเพศอย่างเดียว): ยังไม่แนะนำให้ยาต้านการแข็งตัวของเลือด และประเมินซ้ำเมื่ออายุเพิ่มขึ้นหรือมีโรคร่วมใหม่",
        )
    };

    Cha2ds2VascResult {
        score,
        estimated_annual_stroke_risk_percent: annual_risk,
        anticoagulation_recommended: rec,
        clinical_guidance: guidance,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HasBledInput {
    pub uncontrolled_hypertension: bool,
    pub abnormal_renal_function: bool,
    pub abnormal_liver_function: bool,
    pub prior_stroke: bool,
    pub bleeding_history_or_predisposition: bool,
    pub labile_inr: bool,
    pub elderly_over_65: bool,
    pub concomitant_antiplatelet_or_nsaid: bool,
    pub alcohol_excess: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HasBledResult {
    pub score: u8,
    pub high_bleeding_risk: bool,
    pub clinical_guidance: &'static str,
}

#[must_use]
pub fn evaluate_has_bled(input: &HasBledInput) -> HasBledResult {
    let flags = [
        input.uncontrolled_hypertension,
        input.abnormal_renal_function,
        input.abnormal_liver_function,
        input.prior_stroke,
        input.bleeding_history_or_predisposition,
        input.labile_inr,
        input.elderly_over_65,
        input.concomitant_antiplatelet_or_nsaid,
        input.alcohol_excess,
    ];
    let score = flags.into_iter().filter(|&b| b).count() as u8;
    let high = score >= 3;

    let guidance = if high {
        "HAS-BLED >= 3 (ความเสี่ยงเลือดออกสูง): ไม่ใช่ข้อห้ามในการให้ OAC แต่ต้องแก้ไขปัจจัยที่ปรับได้ทันที (คุม BP, หยุด NSAID/Antiplatelet ที่ไม่จำเป็น, เพิ่ม TTR หรือพิจารณา DOAC/PPI) และนัดติดตามถี่ขึ้น"
    } else {
        "HAS-BLED 0–2 (ความเสี่ยงเลือดออกต่ำ–ปานกลาง): ติดตามอาการเลือดออกและค่าไต/INR ตามรอบปกติ"
    };

    HasBledResult {
        score,
        high_bleeding_risk: high,
        clinical_guidance: guidance,
    }
}
