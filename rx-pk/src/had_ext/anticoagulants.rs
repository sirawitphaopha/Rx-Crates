use super::{check_non_negative, check_positive, HadExtError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EnoxaparinIndication {
    VteTreatment,
    AcsTreatment,
    VteProphylaxis,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct EnoxaparinPlan {
    pub indication: EnoxaparinIndication,
    pub raw_dose_mg: f64,
    pub practical_dose_mg: f64,
    pub interval_hours: u8,
    pub renal_adjusted: bool,
    pub anti_xa_monitoring_recommended: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_enoxaparin(
    indication: EnoxaparinIndication,
    actual_weight_kg: f64,
    crcl_ml_min: f64,
    bmi_kg_m2: Option<f64>,
) -> Result<EnoxaparinPlan, HadExtError> {
    let w = check_positive("actual_weight_kg", actual_weight_kg)?;
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;
    let severe_renal = crcl < 30.0;
    let morbid_obese = w >= 120.0 || bmi_kg_m2.is_some_and(|b| b >= 40.0);

    match indication {
        EnoxaparinIndication::VteTreatment | EnoxaparinIndication::AcsTreatment => {
            let raw = w * 1.0;
            let practical = ((raw / 10.0).round() * 10.0).clamp(20.0, 180.0);
            let interval = if severe_renal { 24 } else { 12 };
            let guidance = if crcl < 15.0 {
                "CrCl < 15 mL/min / ESRD: หลีกเลี่ยง Enoxaparin (แนะนำ Unfractionated Heparin แทน) หากจำเป็นต้องใช้ให้ 1 mg/kg q24h และติดตาม Peak Anti-Xa (4 ชม. หลังฉีด)"
            } else if severe_renal {
                "CrCl 15–29 mL/min: ต้องปรับ Enoxaparin เป็น 1 mg/kg SC q24h (วันละ 1 ครั้ง!) และแนะนำติดตาม Anti-Xa หรือพิจารณาเปลี่ยนเป็น UFH"
            } else if morbid_obese {
                "น้ำหนัก >= 120 kg หรือ BMI >= 40: ใช้ 1 mg/kg (Actual BW) SC q12h ไม่ควรตัดเพดานขนาดยา และพิจารณาตรวจ Peak Anti-Xa (เป้า 0.6–1.0 IU/mL)"
            } else {
                "Enoxaparin 1 mg/kg SC q12h: ฉีดเข้าชั้นใต้ผิวหนังบริเวณหน้าท้อง (ห้ามไล่ฟองอากาศใน Prefilled syringe และห้ามคลึงหลังฉีด) ติดตาม CBC/Platelet และ SCr"
            };

            Ok(EnoxaparinPlan {
                indication,
                raw_dose_mg: raw,
                practical_dose_mg: practical,
                interval_hours: interval,
                renal_adjusted: severe_renal,
                anti_xa_monitoring_recommended: severe_renal || morbid_obese,
                clinical_guidance: guidance,
            })
        }
        EnoxaparinIndication::VteProphylaxis => {
            let (dose, interval, guidance) = if severe_renal {
                (
                    30.0,
                    24_u8,
                    "CrCl < 30 mL/min: ลดขนาดป้องกัน VTE เหลือ 30 mg SC q24h (หรือพิจารณา UFH 5,000 units SC q8–12h แทน)",
                )
            } else if morbid_obese {
                (
                    40.0,
                    12_u8,
                    "BMI >= 40 หรือน้ำหนัก >= 120 kg: พิจารณาเพิ่มขนาดป้องกัน VTE เป็น 40 mg SC q12h เพื่อความเพียงพอในการป้องกันลิ่มเลือด",
                )
            } else {
                (
                    40.0,
                    24_u8,
                    "ขนาดป้องกัน VTE มาตรฐาน: Enoxaparin 40 mg SC q24h ติดตามอาการเลือดออกและเกล็ดเลือด",
                )
            };

            Ok(EnoxaparinPlan {
                indication,
                raw_dose_mg: dose,
                practical_dose_mg: dose,
                interval_hours: interval,
                renal_adjusted: severe_renal,
                anti_xa_monitoring_recommended: false,
                clinical_guidance: guidance,
            })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FondaparinuxIndication {
    VteTreatment,
    ProphylaxisOrAcs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct FondaparinuxPlan {
    pub indication: FondaparinuxIndication,
    pub dose_mg_once_daily: f64,
    pub moderate_renal_caution: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_fondaparinux(
    indication: FondaparinuxIndication,
    actual_weight_kg: f64,
    crcl_ml_min: f64,
) -> Result<FondaparinuxPlan, HadExtError> {
    let w = check_positive("actual_weight_kg", actual_weight_kg)?;
    let crcl = check_non_negative("crcl_ml_min", crcl_ml_min)?;

    if crcl < 30.0 {
        return Err(HadExtError::ContraindicatedByOrganFunction {
            drug_name: "Fondaparinux",
            reason: "CrCl < 30 mL/min: ห้ามใช้ Fondaparinux เด็ดขาด! (ขจัดทางไต 100%, ค่าครึ่งชีวิตยาวมาก และไม่มียาต้านเฉพาะ)",
        });
    }

    if indication == FondaparinuxIndication::ProphylaxisOrAcs && w < 50.0 {
        return Err(HadExtError::ContraindicatedByOrganFunction {
            drug_name: "Fondaparinux (Prophylaxis)",
            reason: "น้ำหนัก < 50 kg: ห้ามใช้ Fondaparinux 2.5 mg สำหรับป้องกัน VTE หลังผ่าตัด (เสี่ยงเลือดออกรุนแรงสูงมาก)",
        });
    }

    let dose = match indication {
        FondaparinuxIndication::ProphylaxisOrAcs => 2.5,
        FondaparinuxIndication::VteTreatment => {
            if w < 50.0 {
                5.0
            } else if w <= 100.0 {
                7.5
            } else {
                10.0
            }
        }
    };

    let mod_renal = crcl < 50.0;
    let guidance = if mod_renal {
        "CrCl 30–49 mL/min: ใช้ Fondaparinux ด้วยความระมัดระวังสูง (ยาขจัดทางไตและค่าครึ่งชีวิต ~17–21 ชม.) ติดตาม SCr และอาการเลือดออกอย่างใกล้ชิด"
    } else {
        "Fondaparinux SC วันละ 1 ครั้ง (มีประโยชน์ในผู้ป่วยที่มีประวัติ HIT จาก Heparin/LMWH) ติดตาม CBC และ SCr"
    };

    Ok(FondaparinuxPlan {
        indication,
        dose_mg_once_daily: dose,
        moderate_renal_caution: mod_renal,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DoacAgent {
    Apixaban,
    Rivaroxaban,
    Dabigatran,
    Edoxaban,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DoacNvafInput {
    pub agent: DoacAgent,
    pub age_years: f64,
    pub weight_kg: f64,
    pub scr_mg_dl: f64,
    pub crcl_ml_min: f64,
    pub concomitant_strong_pgp_inhibitor: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct DoacNvafPlan {
    pub agent: DoacAgent,
    pub dose_mg_per_administration: f64,
    pub doses_per_day: u8,
    pub is_reduced_dose: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_doac_nvaf(input: &DoacNvafInput) -> Result<DoacNvafPlan, HadExtError> {
    let age = check_positive("age_years", input.age_years)?;
    let w = check_positive("weight_kg", input.weight_kg)?;
    let scr = check_positive("scr_mg_dl", input.scr_mg_dl)?;
    let crcl = check_non_negative("crcl_ml_min", input.crcl_ml_min)?;

    match input.agent {
        DoacAgent::Apixaban => {
            if crcl < 15.0 {
                return Err(HadExtError::ContraindicatedByOrganFunction {
                    drug_name: "Apixaban",
                    reason: "CrCl < 15 mL/min: ไม่แนะนำในผู้ป่วยที่ไม่ได้ฟอกไต (สำหรับผู้ป่วย HD แนะนำประเมินเฉพาะรายหรือพิจารณา Warfarin)",
                });
            }
            let mut criteria_count: u8 = 0;
            if age >= 80.0 {
                criteria_count += 1;
            }
            if w <= 60.0 {
                criteria_count += 1;
            }
            if scr >= 1.5 {
                criteria_count += 1;
            }

            let reduced = criteria_count >= 2 || crcl < 30.0;
            let (dose, guidance) = if reduced {
                (
                    2.5,
                    "Apixaban Reduced Dose (2.5 mg BID): เข้าเกณฑ์ลดขนาด (>= 2 ใน 3 ข้อ: อายุ >= 80, น้ำหนัก <= 60 kg, SCr >= 1.5 mg/dL หรือ CrCl 15–29 mL/min)",
                )
            } else {
                (
                    5.0,
                    "Apixaban Standard Dose (5 mg BID): ไม่เข้าเกณฑ์ลดขนาด (ห้ามลดขนาดโดยไม่ครบเกณฑ์เพราะเพิ่มความเสี่ยง Stroke!)",
                )
            };

            Ok(DoacNvafPlan {
                agent: DoacAgent::Apixaban,
                dose_mg_per_administration: dose,
                doses_per_day: 2,
                is_reduced_dose: reduced,
                clinical_guidance: guidance,
            })
        }

        DoacAgent::Rivaroxaban => {
            if crcl < 15.0 {
                return Err(HadExtError::ContraindicatedByOrganFunction {
                    drug_name: "Rivaroxaban",
                    reason: "CrCl < 15 mL/min: ห้ามใช้ Rivaroxaban",
                });
            }
            let reduced = crcl <= 50.0;
            let (dose, guidance) = if reduced {
                (
                    15.0,
                    "Rivaroxaban Reduced Dose (15 mg OD): สำหรับ CrCl 15–50 mL/min — ต้องรับประทานพร้อมอาหารมื้อเย็นเสมอเพื่อเพิ่มการดูดซึม!",
                )
            } else {
                (
                    20.0,
                    "Rivaroxaban Standard Dose (20 mg OD): สำหรับ CrCl > 50 mL/min — ต้องรับประทานพร้อมอาหารมื้อใหญ่เสมอเพื่อเพิ่ม Bioavailability!",
                )
            };

            Ok(DoacNvafPlan {
                agent: DoacAgent::Rivaroxaban,
                dose_mg_per_administration: dose,
                doses_per_day: 1,
                is_reduced_dose: reduced,
                clinical_guidance: guidance,
            })
        }

        DoacAgent::Dabigatran => {
            if crcl < 30.0 {
                return Err(HadExtError::ContraindicatedByOrganFunction {
                    drug_name: "Dabigatran",
                    reason: "CrCl < 30 mL/min: ห้ามใช้ Dabigatran ตามฉลากยาในไทย/ESC (ขจัดทางไต ~80% เสี่ยงเลือดออกรุนแรง)",
                });
            }
            let reduced = age >= 80.0 || input.concomitant_strong_pgp_inhibitor;
            let (dose, guidance) = if reduced {
                (
                    110.0,
                    "Dabigatran Reduced Dose (110 mg BID): สำหรับอายุ >= 80 ปี หรือใช้ร่วมกับ Verapamil/P-gp inhibitor (ห้ามแกะแคปซูลและต้องเก็บในแผงเดิมกันความชื้น!)",
                )
            } else {
                (
                    150.0,
                    "Dabigatran Standard Dose (150 mg BID): พิจารณา 110 mg BID หากอายุ 75–79 ปีหรือความเสี่ยงเลือดออกสูง ห้ามแกะแคปซูลเด็ดขาด (ดูดซึมพุ่ง +75%)",
                )
            };

            Ok(DoacNvafPlan {
                agent: DoacAgent::Dabigatran,
                dose_mg_per_administration: dose,
                doses_per_day: 2,
                is_reduced_dose: reduced,
                clinical_guidance: guidance,
            })
        }

        DoacAgent::Edoxaban => {
            if crcl > 95.0 {
                return Err(HadExtError::ContraindicatedByOrganFunction {
                    drug_name: "Edoxaban",
                    reason: "FDA Boxed Warning! ห้ามใช้ Edoxaban ในผู้ป่วย NVAF ที่มี CrCl > 95 mL/min เนื่องจากยาถูกขจัดเร็วเกินไปจนเพิ่มอัตราการเกิด Ischemic Stroke",
                });
            }
            if crcl < 15.0 {
                return Err(HadExtError::ContraindicatedByOrganFunction {
                    drug_name: "Edoxaban",
                    reason: "CrCl < 15 mL/min: ห้ามใช้ Edoxaban",
                });
            }
            let reduced = crcl <= 50.0 || w <= 60.0 || input.concomitant_strong_pgp_inhibitor;
            let (dose, guidance) = if reduced {
                (
                    30.0,
                    "Edoxaban Reduced Dose (30 mg OD): สำหรับ CrCl 15–50 mL/min หรือน้ำหนัก <= 60 kg หรือใช้ร่วมกับ P-gp inhibitor (Dronedarone, Cyclosporine, Erythromycin, Ketoconazole)",
                )
            } else {
                (
                    60.0,
                    "Edoxaban Standard Dose (60 mg OD): สำหรับ CrCl 51–95 mL/min และน้ำหนัก > 60 kg รับประทานเวลาใดก็ได้โดยไม่ขึ้นกับอาหาร",
                )
            };

            Ok(DoacNvafPlan {
                agent: DoacAgent::Edoxaban,
                dose_mg_per_administration: dose,
                doses_per_day: 1,
                is_reduced_dose: reduced,
                clinical_guidance: guidance,
            })
        }
    }
}
