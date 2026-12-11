#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NaranjoAnswer {
    Yes,
    No,
    DoNotKnow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NaranjoCategory {
    Definite,
    Probable,
    Possible,
    Doubtful,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NaranjoInput {
    pub q1_previous_conclusive_reports: NaranjoAnswer,
    pub q2_appeared_after_drug: NaranjoAnswer,
    pub q3_improved_on_discontinuation: NaranjoAnswer,
    pub q4_reappeared_on_readministration: NaranjoAnswer,
    pub q5_alternative_causes_present: NaranjoAnswer,
    pub q6_reappeared_on_placebo: NaranjoAnswer,
    pub q7_toxic_drug_concentration: NaranjoAnswer,
    pub q8_dose_response_relationship: NaranjoAnswer,
    pub q9_similar_previous_reaction: NaranjoAnswer,
    pub q10_confirmed_by_objective_evidence: NaranjoAnswer,
}

impl Default for NaranjoInput {
    fn default() -> Self {
        Self {
            q1_previous_conclusive_reports: NaranjoAnswer::DoNotKnow,
            q2_appeared_after_drug: NaranjoAnswer::DoNotKnow,
            q3_improved_on_discontinuation: NaranjoAnswer::DoNotKnow,
            q4_reappeared_on_readministration: NaranjoAnswer::DoNotKnow,
            q5_alternative_causes_present: NaranjoAnswer::DoNotKnow,
            q6_reappeared_on_placebo: NaranjoAnswer::DoNotKnow,
            q7_toxic_drug_concentration: NaranjoAnswer::DoNotKnow,
            q8_dose_response_relationship: NaranjoAnswer::DoNotKnow,
            q9_similar_previous_reaction: NaranjoAnswer::DoNotKnow,
            q10_confirmed_by_objective_evidence: NaranjoAnswer::DoNotKnow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NaranjoResult {
    pub total_score: i8,
    pub category: NaranjoCategory,
    pub clinical_interpretation: &'static str,
}

fn score_q(ans: NaranjoAnswer, yes_pts: i8, no_pts: i8) -> i8 {
    match ans {
        NaranjoAnswer::Yes => yes_pts,
        NaranjoAnswer::No => no_pts,
        NaranjoAnswer::DoNotKnow => 0,
    }
}

#[must_use]
pub fn evaluate_naranjo_adr(input: &NaranjoInput) -> NaranjoResult {
    let total = score_q(input.q1_previous_conclusive_reports, 1, 0)
        + score_q(input.q2_appeared_after_drug, 2, -1)
        + score_q(input.q3_improved_on_discontinuation, 1, 0)
        + score_q(input.q4_reappeared_on_readministration, 2, -1)
        + score_q(input.q5_alternative_causes_present, -1, 2)
        + score_q(input.q6_reappeared_on_placebo, -1, 1)
        + score_q(input.q7_toxic_drug_concentration, 1, 0)
        + score_q(input.q8_dose_response_relationship, 1, 0)
        + score_q(input.q9_similar_previous_reaction, 1, 0)
        + score_q(input.q10_confirmed_by_objective_evidence, 1, 0);

    let (category, interp) = if total >= 9 {
        (
            NaranjoCategory::Definite,
            "Definite (>= 9): ใช่แน่นอน — มีหลักฐานชัดเจนว่าอาการเกิดจากยาที่สงสัย ควรออกบัตรแพ้ยาและบันทึกในระบบ HIS",
        )
    } else if total >= 5 {
        (
            NaranjoCategory::Probable,
            "Probable (5–8): น่าจะใช่ — มีความเป็นไปได้สูงที่เกิดจากยา ควรออกบัตรแพ้ยา/หลีกเลี่ยงยาซ้ำ และรายงาน Thai Vigibase",
        )
    } else if total >= 1 {
        (
            NaranjoCategory::Possible,
            "Possible (1–4): อาจจะใช่ — อาจเกิดจากยาหรือโรคร่วมอื่นได้ ควรติดตามอาการและประเมินซ้ำหากมีข้อมูลเพิ่ม",
        )
    } else {
        (
            NaranjoCategory::Doubtful,
            "Doubtful (<= 0): ไม่น่าจะใช่ — อาการน่าจะสัมพันธ์กับสาเหตุอื่นมากกว่ายาที่สงสัย",
        )
    };

    NaranjoResult {
        total_score: total,
        category,
        clinical_interpretation: interp,
    }
}
