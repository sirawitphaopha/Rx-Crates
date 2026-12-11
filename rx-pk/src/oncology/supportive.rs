use super::ChemoAgent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ExtravasationClass {
    VesicantDnaBinding,
    VesicantNonDnaBinding,
    Irritant,
    NonVesicant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CompressType {
    ColdCompress,
    WarmCompress,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EmetogenicRisk {
    High,
    Moderate,
    Low,
    Minimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SupportiveCareProfile {
    pub agent: ChemoAgent,
    pub extravasation_class: ExtravasationClass,
    pub compress: CompressType,
    pub extravasation_antidote: Option<&'static str>,
    pub emetogenic_risk: EmetogenicRisk,
    pub antiemetic_guidance: &'static str,
}

#[must_use]
pub fn get_supportive_profile(agent: ChemoAgent) -> SupportiveCareProfile {
    match agent {
        ChemoAgent::Doxorubicin
        | ChemoAgent::Epirubicin
        | ChemoAgent::Daunorubicin
        | ChemoAgent::Idarubicin => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::VesicantDnaBinding,
            compress: CompressType::ColdCompress,
            extravasation_antidote: Some(
                "Dexrazoxane IV (เริ่มภายใน 6 ชม.: Day 1-2 = 1,000 mg/m², Day 3 = 500 mg/m²) หรือ Topical DMSO 99% (ห้ามใช้ร่วมกับ Dexrazoxane) และประคบเย็น",
            ),
            emetogenic_risk: EmetogenicRisk::High,
            antiemetic_guidance: "HEC (โดยเฉพาะสูตร AC/EC): แนะนำ 4-drug regimen (NK1 + 5-HT3 + Dexamethasone + Olanzapine)",
        },
        ChemoAgent::Vincristine | ChemoAgent::Vinblastine | ChemoAgent::Vinorelbine => {
            SupportiveCareProfile {
                agent,
                extravasation_class: ExtravasationClass::VesicantNonDnaBinding,
                compress: CompressType::WarmCompress,
                extravasation_antidote: Some(
                    "Hyaluronidase (150–250 units/mL ฉีด SC รอบรอยรั่วซึม) ร่วมกับประคบอุ่น (ห้ามประคบเย็นเพราะจะทำให้เนื้อตายแย่ลง!)",
                ),
                emetogenic_risk: EmetogenicRisk::Minimal,
                antiemetic_guidance: "Minimal (< 10%): ไม่จำเป็นต้องให้ยาต้านอาเจียนป้องกันเป็นประจำ",
            }
        }
        ChemoAgent::Paclitaxel | ChemoAgent::Docetaxel => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::VesicantNonDnaBinding,
            compress: CompressType::ColdCompress,
            extravasation_antidote: Some(
                "พิจารณา Hyaluronidase SC รอบรอยรั่วซึม ร่วมกับประคบเย็น (Cold Compress)",
            ),
            emetogenic_risk: EmetogenicRisk::Low,
            antiemetic_guidance: "LEC (10–30%): มักได้รับ Dexamethasone จาก Premedication อยู่แล้ว (พิจารณาเพิ่ม 5-HT3 หากจำเป็น)",
        },
        ChemoAgent::Cisplatin => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::Irritant,
            compress: CompressType::ColdCompress,
            extravasation_antidote: Some(
                "Sodium Thiosulfate (กรณีรั่วซึมความเข้มข้น > 0.4 mg/mL หรือปริมาตรมาก > 20 mL) ร่วมกับประคบเย็น",
            ),
            emetogenic_risk: EmetogenicRisk::High,
            antiemetic_guidance: "HEC (> 90%): บังคับใช้สูตร 3–4 ตัว (NK1 + 5-HT3 + Dexamethasone + Olanzapine)",
        },
        ChemoAgent::Carboplatin => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::Irritant,
            compress: CompressType::ColdCompress,
            extravasation_antidote: None,
            emetogenic_risk: EmetogenicRisk::High,
            antiemetic_guidance: "Carboplatin AUC >= 4 จัดเป็น HEC (ใช้ NK1 + 5-HT3 + Dexa); หาก AUC < 4 จัดเป็น MEC",
        },
        ChemoAgent::Oxaliplatin => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::Irritant,
            compress: CompressType::WarmCompress,
            extravasation_antidote: Some(
                "ประคบอุ่นเท่านั้น! (ห้ามประคบเย็นเด็ดขาดเพราะความเย็นกระตุ้น Cold-induced Neuropathy / Laryngospasm)",
            ),
            emetogenic_risk: EmetogenicRisk::Moderate,
            antiemetic_guidance: "MEC (30–90%): แนะนำ 5-HT3 antagonist + Dexamethasone (± NK1 ในกลุ่มเสี่ยงสูง)",
        },
        ChemoAgent::Ifosfamide => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::Irritant,
            compress: CompressType::ColdCompress,
            extravasation_antidote: None,
            emetogenic_risk: EmetogenicRisk::Moderate,
            antiemetic_guidance: "MEC (หรือ HEC หากขนาด >= 2 g/m²/dose): แนะนำ 5-HT3 + Dexamethasone (± NK1)",
        },
        ChemoAgent::Cyclophosphamide => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::NonVesicant,
            compress: CompressType::None,
            extravasation_antidote: None,
            emetogenic_risk: EmetogenicRisk::Moderate,
            antiemetic_guidance: "MEC (แต่จัดเป็น HEC หากขนาด >= 1,500 mg/m² หรือใช้ร่วมกับ Anthracycline ในสูตร AC/EC)",
        },
        ChemoAgent::Irinotecan => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::Irritant,
            compress: CompressType::ColdCompress,
            extravasation_antidote: None,
            emetogenic_risk: EmetogenicRisk::Moderate,
            antiemetic_guidance: "MEC: แนะนำ 5-HT3 antagonist + Dexamethasone",
        },
        ChemoAgent::Etoposide | ChemoAgent::Fluorouracil => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::Irritant,
            compress: CompressType::ColdCompress,
            extravasation_antidote: None,
            emetogenic_risk: EmetogenicRisk::Low,
            antiemetic_guidance: "LEC (10–30%): พิจารณา Dexamethasone หรือ 5-HT3 หรือ Metoclopramide",
        },
        ChemoAgent::Gemcitabine | ChemoAgent::Methotrexate | ChemoAgent::Capecitabine => {
            SupportiveCareProfile {
                agent,
                extravasation_class: ExtravasationClass::NonVesicant,
                compress: CompressType::None,
                extravasation_antidote: None,
                emetogenic_risk: EmetogenicRisk::Low,
                antiemetic_guidance: "LEC (หมายเหตุ: High-Dose MTX >= 250–1,000 mg/m² ขยับเป็น MEC)",
            }
        }
        ChemoAgent::Bleomycin => SupportiveCareProfile {
            agent,
            extravasation_class: ExtravasationClass::NonVesicant,
            compress: CompressType::None,
            extravasation_antidote: None,
            emetogenic_risk: EmetogenicRisk::Minimal,
            antiemetic_guidance: "Minimal (< 10%): ไม่จำเป็นต้องให้ยาต้านอาเจียนป้องกัน (แต่เฝ้าระวังไข้หนาวสั่น/ปฏิกิริยาแพ้หลังฉีด)",
        },
    }
}
