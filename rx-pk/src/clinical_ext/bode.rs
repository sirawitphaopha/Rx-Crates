use super::{check_non_negative, check_positive, ClinicalExtError, LengthUnit, WeightUnit};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BodeInput {
    pub weight: f64,
    pub weight_unit: WeightUnit,
    pub height: f64,
    pub height_unit: LengthUnit,
    pub fev1_percent_predicted: f64,
    pub mmrc_dyspnea_grade: u8,
    pub walk_distance_6min: f64,
    pub walk_distance_unit: LengthUnit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BodeResult {
    pub bmi_kg_m2: f64,
    pub walk_distance_meters: f64,
    pub component_points: (u8, u8, u8, u8),
    pub total_score: u8,
    pub approximate_4yr_survival_percent: u8,
    pub clinical_guidance: &'static str,
}

pub fn calculate_bode_index(input: &BodeInput) -> Result<BodeResult, ClinicalExtError> {
    let w_kg = input.weight_unit.to_kg(input.weight)?;
    let h_m = input.height_unit.to_meters(input.height)?;
    let fev1 = check_positive("fev1_percent_predicted", input.fev1_percent_predicted)?;
    if fev1 > 200.0 {
        return Err(ClinicalExtError::OutOfRange {
            field: "fev1_percent_predicted",
            value: fev1,
            min: 1.0,
            max: 200.0,
        });
    }
    if input.mmrc_dyspnea_grade > 4 {
        return Err(ClinicalExtError::OutOfRange {
            field: "mmrc_dyspnea_grade (0–4)",
            value: f64::from(input.mmrc_dyspnea_grade),
            min: 0.0,
            max: 4.0,
        });
    }
    let walk_raw = check_non_negative("walk_distance_6min", input.walk_distance_6min)?;
    let walk_m = if walk_raw == 0.0 {
        0.0
    } else {
        input.walk_distance_unit.to_meters(walk_raw)?
    };

    let bmi = w_kg / (h_m * h_m);

    let bmi_pts: u8 = if bmi > 21.0 { 0 } else { 1 };
    let fev1_pts: u8 = if fev1 >= 65.0 {
        0
    } else if fev1 >= 50.0 {
        1
    } else if fev1 >= 36.0 {
        2
    } else {
        3
    };
    let mmrc_pts: u8 = match input.mmrc_dyspnea_grade {
        0 | 1 => 0,
        2 => 1,
        3 => 2,
        _ => 3,
    };
    let walk_pts: u8 = if walk_m >= 350.0 {
        0
    } else if walk_m >= 250.0 {
        1
    } else if walk_m >= 150.0 {
        2
    } else {
        3
    };

    let total = bmi_pts + fev1_pts + mmrc_pts + walk_pts;
    let (surv_4yr, guidance) = match total {
        0..=2 => (
            80,
            "Quartile 1 (0–2 คะแนน, รอดชีวิต 4 ปี ~80%): พยากรณ์โรคดี เน้นเลิกบุหรี่ วัคซีน และยาพ่นขยายหลอดลมตามแนวทาง GOLD",
        ),
        3..=4 => (
            67,
            "Quartile 2 (3–4 คะแนน, รอดชีวิต 4 ปี ~67%): ปรับสูตรยาพ่นให้เหมาะสม ส่งฟื้นฟูสมรรถภาพปอด (Pulmonary Rehab) และประเมินโภชนาการ",
        ),
        5..=6 => (
            57,
            "Quartile 3 (5–6 คะแนน, รอดชีวิต 4 ปี ~57%): ความเสี่ยงสูง ควรทำ Pulmonary Rehab ประเมินความจำเป็นของออกซิเจนระยะยาว และติดตามใกล้ชิด",
        ),
        _ => (
            18,
            "Quartile 4 (7–10 คะแนน, รอดชีวิต 4 ปี ~18%): ความรุนแรงสูงมาก พิจารณาประเมิน Lung Transplantation (เกณฑ์ BODE >= 5–7) และ Palliative Care ร่วม",
        ),
    };

    Ok(BodeResult {
        bmi_kg_m2: bmi,
        walk_distance_meters: walk_m,
        component_points: (bmi_pts, fev1_pts, mmrc_pts, walk_pts),
        total_score: total,
        approximate_4yr_survival_percent: surv_4yr,
        clinical_guidance: guidance,
    })
}
