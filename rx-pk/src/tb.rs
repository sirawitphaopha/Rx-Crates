//! # Tuberculosis (TB) Dosing Module (`tb`)
//!
//! โมดูลคำนวณขนาดยาวัณโรคครบวงจร อ้างอิงแนวทาง WHO และแนวทางเวชปฏิบัติการควบคุมวัณโรคประเทศไทย (NTBP):
//! 1. **First-Line Anti-TB (`first_line`):** แยกตัวยาเดี่ยว (ผู้ใหญ่/เด็ก/ไต) และ Adult FDC Weight-Band
//! 2. **Second-Line & MDR-TB Drugs (`second_line`):** Levofloxacin, Moxifloxacin, Bedaquiline,
//!    Linezolid, Clofazimine, Cycloserine, Ethionamide, Delamanid, Amikacin และ Streptomycin

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & SHARED TYPES
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum TbError {
    NonPositiveValue { field: &'static str, value: f64 },
    ContraindicatedOrUnsupported { reason: &'static str },
}

impl fmt::Display for TbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
            Self::ContraindicatedOrUnsupported { reason } => {
                write!(f, "ไม่สามารถใช้สูตรยานี้ได้: {reason}")
            }
        }
    }
}

impl std::error::Error for TbError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, TbError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(TbError::NonPositiveValue { field, value });
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TbPatientGroup {
    Adult,
    Pediatric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TbRenalStatus {
    CrClAtLeast30,
    CrClBelow30OrDialysis,
}

impl TbRenalStatus {
    #[must_use]
    pub fn from_crcl(crcl_ml_min: f64, is_hemodialysis: bool) -> Self {
        if is_hemodialysis || crcl_ml_min < 30.0 {
            Self::CrClBelow30OrDialysis
        } else {
            Self::CrClAtLeast30
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TbFrequency {
    OnceDaily,
    ThreeTimesWeekly,
    TwiceDaily,
    BedaquilineSchedule,
}

// ============================================================================
// 2. FIRST-LINE ANTI-TB (INDIVIDUAL & FDC)
// ============================================================================
pub mod first_line {
    use super::{check_positive, TbError, TbFrequency, TbPatientGroup, TbRenalStatus};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum FirstLineTbDrug {
        Isoniazid,
        Rifampicin,
        Pyrazinamide,
        Ethambutol,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct FirstLineDosePlan {
        pub drug: FirstLineTbDrug,
        pub frequency: TbFrequency,
        pub target_mg_per_kg_range: (f64, f64),
        pub calculated_dose_mg: f64,
        pub practical_dose_mg: f64,
        pub delivered_mg_per_kg: f64,
        pub max_single_dose_mg: f64,
        pub clinical_note: &'static str,
    }

    fn round_to_thai_tablet(
        drug: FirstLineTbDrug,
        raw_mg: f64,
        min_safe_mg: f64,
        max_cap_mg: f64,
    ) -> f64 {
        match drug {
            FirstLineTbDrug::Isoniazid => {
                let step = if raw_mg < 150.0 { 50.0 } else { 100.0 };
                ((raw_mg / step).round() * step).clamp(step, max_cap_mg)
            }
            FirstLineTbDrug::Rifampicin => {
                let step = 150.0;
                ((raw_mg / step).round() * step).clamp(150.0, max_cap_mg)
            }
            FirstLineTbDrug::Pyrazinamide => {
                let step = if raw_mg < 750.0 { 250.0 } else { 500.0 };
                let rounded = (raw_mg / step).round() * step;
                if rounded < min_safe_mg && (rounded + step) <= max_cap_mg {
                    rounded + step
                } else {
                    rounded.clamp(step, max_cap_mg)
                }
            }
            FirstLineTbDrug::Ethambutol => {
                let step = 400.0;
                let lower = (raw_mg / step).floor() * step;
                let upper = (raw_mg / step).ceil() * step;
                if lower >= min_safe_mg {
                    if (raw_mg - lower).abs() <= (upper - raw_mg).abs() {
                        lower.clamp(step, max_cap_mg)
                    } else {
                        upper.clamp(step, max_cap_mg)
                    }
                } else {
                    upper.clamp(step, max_cap_mg)
                }
            }
        }
    }

    pub fn first_line_individual_dose(
        drug: FirstLineTbDrug,
        weight_kg: f64,
        group: TbPatientGroup,
        renal: TbRenalStatus,
    ) -> Result<FirstLineDosePlan, TbError> {
        let w = check_positive("weight_kg", weight_kg)?;
        let severe_renal = renal == TbRenalStatus::CrClBelow30OrDialysis;

        let (min_mk, target_mk, max_mk, max_cap, freq, note) = match (drug, group, severe_renal) {
            (FirstLineTbDrug::Isoniazid, TbPatientGroup::Adult, false) => (
                4.0,
                5.0,
                6.0,
                300.0,
                TbFrequency::OnceDaily,
                "ให้วันละ 1 ครั้ง (มาตรฐานผู้ใหญ่ 300 mg/day) แนะนำให้ Vitamin B6 (Pyridoxine) 25–50 mg/day ในกลุ่มเสี่ยงปลายประสาทอักเสบ",
            ),
            (FirstLineTbDrug::Isoniazid, TbPatientGroup::Adult, true) => (
                4.0,
                5.0,
                6.0,
                300.0,
                TbFrequency::OnceDaily,
                "CrCl < 30 mL/min หรือ HD: ไม่ต้องลดขนาดยา Isoniazid (ให้วันละ 1 ครั้งตามปกติ; หากฟอกไตให้รับประทานหลังฟอกไต) และควรเสริม Vitamin B6",
            ),
            (FirstLineTbDrug::Isoniazid, TbPatientGroup::Pediatric, _) => (
                7.0,
                10.0,
                15.0,
                300.0,
                TbFrequency::OnceDaily,
                "เกณฑ์เด็ก WHO: 10 mg/kg/day (ช่วง 7–15 mg/kg, สูงสุด 300 mg/day)",
            ),
            (FirstLineTbDrug::Rifampicin, TbPatientGroup::Adult, false) => (
                8.0,
                10.0,
                12.0,
                600.0,
                TbFrequency::OnceDaily,
                "ให้วันละ 1 ครั้งตอนท้องว่าง (น้ำหนัก < 50 kg มักใช้ 450 mg, >= 50 kg ใช้ 600 mg) ระวัง Drug Interaction ผ่าน CYP450",
            ),
            (FirstLineTbDrug::Rifampicin, TbPatientGroup::Adult, true) => (
                8.0,
                10.0,
                12.0,
                600.0,
                TbFrequency::OnceDaily,
                "CrCl < 30 mL/min หรือ HD: ไม่ต้องลดขนาดยา Rifampicin (ขจัดทางตับเป็นหลัก; หากฟอกไตให้หลังฟอกไต)",
            ),
            (FirstLineTbDrug::Rifampicin, TbPatientGroup::Pediatric, _) => (
                10.0,
                15.0,
                20.0,
                600.0,
                TbFrequency::OnceDaily,
                "เกณฑ์เด็ก WHO: 15 mg/kg/day (ช่วง 10–20 mg/kg, สูงสุด 600 mg/day)",
            ),
            (FirstLineTbDrug::Pyrazinamide, TbPatientGroup::Adult, false) => (
                20.0,
                25.0,
                30.0,
                2000.0,
                TbFrequency::OnceDaily,
                "ให้วันละ 1 ครั้ง (สูงสุด 2,000 mg/day) ติดตามค่าเอนไซม์ตับและระดับกรดยูริก (เสี่ยงเกาต์กำเริบ)",
            ),
            (FirstLineTbDrug::Pyrazinamide, TbPatientGroup::Adult, true) => (
                25.0,
                30.0,
                35.0,
                2000.0,
                TbFrequency::ThreeTimesWeekly,
                "CrCl < 30 mL/min หรือ HD: ต้องปรับเป็น 25–35 mg/kg สัปดาห์ละ 3 ครั้ง (ห้ามให้ทุกวันและห้ามใช้ FDC เพราะเมแทบอไลต์สะสมในไต; ให้หลังฟอกไต)",
            ),
            (FirstLineTbDrug::Pyrazinamide, TbPatientGroup::Pediatric, false) => (
                30.0,
                35.0,
                40.0,
                2000.0,
                TbFrequency::OnceDaily,
                "เกณฑ์เด็ก WHO: 35 mg/kg/day (ช่วง 30–40 mg/kg, สูงสุด 2,000 mg/day)",
            ),
            (FirstLineTbDrug::Pyrazinamide, TbPatientGroup::Pediatric, true) => (
                25.0,
                35.0,
                40.0,
                2000.0,
                TbFrequency::ThreeTimesWeekly,
                "เด็กที่มีภาวะไตวายรุนแรง (CrCl < 30): ปรับ Pyrazinamide เป็นสัปดาห์ละ 3 ครั้งและปรึกษากุมารแพทย์โรคไต",
            ),
            (FirstLineTbDrug::Ethambutol, TbPatientGroup::Adult, false) => (
                15.0,
                18.0,
                20.0,
                1600.0,
                TbFrequency::OnceDaily,
                "ให้วันละ 1 ครั้ง (ช่วง 15–20 mg/kg/day, สูงสุด 1,600 mg/day) คัดกรองตาบอดสีและลานสายตา (Optic Neuritis)",
            ),
            (FirstLineTbDrug::Ethambutol, TbPatientGroup::Adult, true) => (
                15.0,
                20.0,
                25.0,
                1600.0,
                TbFrequency::ThreeTimesWeekly,
                "CrCl < 30 mL/min หรือ HD: ต้องปรับเป็น 15–25 mg/kg สัปดาห์ละ 3 ครั้ง (ห้ามใช้ FDC เพราะ Ethambutol สะสมจนเสี่ยงพิษต่อจอประสาทตา; ให้หลังฟอกไต)",
            ),
            (FirstLineTbDrug::Ethambutol, TbPatientGroup::Pediatric, false) => (
                15.0,
                20.0,
                25.0,
                1200.0,
                TbFrequency::OnceDaily,
                "เกณฑ์เด็ก WHO: 20 mg/kg/day (ช่วง 15–25 mg/kg, สูงสุด 1,200 mg/day)",
            ),
            (FirstLineTbDrug::Ethambutol, TbPatientGroup::Pediatric, true) => (
                15.0,
                20.0,
                25.0,
                1200.0,
                TbFrequency::ThreeTimesWeekly,
                "เด็กที่มีภาวะไตวายรุนแรง (CrCl < 30): ปรับ Ethambutol เป็นสัปดาห์ละ 3 ครั้งและเฝ้าระวังพิษทางตาอย่างใกล้ชิด",
            ),
        };

        let calc_mg = (w * target_mk).min(max_cap);
        let min_safe_mg = (w * min_mk).min(max_cap);
        let practical_mg = round_to_thai_tablet(drug, calc_mg, min_safe_mg, max_cap);

        Ok(FirstLineDosePlan {
            drug,
            frequency: freq,
            target_mg_per_kg_range: (min_mk, max_mk),
            calculated_dose_mg: calc_mg,
            practical_dose_mg: practical_mg,
            delivered_mg_per_kg: practical_mg / w,
            max_single_dose_mg: max_cap,
            clinical_note: note,
        })
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum FdcPhase {
        Intensive4FdcHrze,
        Continuation2FdcHr,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct AdultFdcPlan {
        pub phase: FdcPhase,
        pub tablets_per_day: u8,
        pub weight_band_label: &'static str,
        pub isoniazid_mg: f64,
        pub rifampicin_mg: f64,
        pub pyrazinamide_mg: Option<f64>,
        pub ethambutol_mg: Option<f64>,
    }

    pub fn adult_fdc_dosing(
        weight_kg: f64,
        phase: FdcPhase,
        renal: TbRenalStatus,
    ) -> Result<AdultFdcPlan, TbError> {
        let w = check_positive("weight_kg", weight_kg)?;

        if renal == TbRenalStatus::CrClBelow30OrDialysis && phase == FdcPhase::Intensive4FdcHrze {
            return Err(TbError::ContraindicatedOrUnsupported {
                reason: "ห้ามใช้ 4-FDC (HRZE) ในผู้ป่วย CrCl < 30 mL/min หรือฟอกไต ต้องแยกจ่ายยาเดี่ยว (H, R ทุกวัน และ Z, E สัปดาห์ละ 3 ครั้ง)",
            });
        }

        if w < 25.0 {
            return Err(TbError::ContraindicatedOrUnsupported {
                reason: "น้ำหนักต่ำกว่า 25 kg ไม่เหมาะกับสูตร Adult FDC แนะนำใช้สูตรแยกเม็ดหรือ Pediatric Dispersible FDC",
            });
        }

        let (tabs, band) = if w < 38.0 {
            (2_u8, "25–37 kg")
        } else if w < 55.0 {
            (3_u8, "38–54 kg")
        } else if w <= 70.0 {
            (4_u8, "55–70 kg")
        } else {
            (5_u8, "> 70 kg")
        };

        let t = f64::from(tabs);
        let (z_mg, e_mg) = match phase {
            FdcPhase::Intensive4FdcHrze => (Some(t * 400.0), Some(t * 275.0)),
            FdcPhase::Continuation2FdcHr => (None, None),
        };

        Ok(AdultFdcPlan {
            phase,
            tablets_per_day: tabs,
            weight_band_label: band,
            isoniazid_mg: t * 75.0,
            rifampicin_mg: t * 150.0,
            pyrazinamide_mg: z_mg,
            ethambutol_mg: e_mg,
        })
    }
}

// ============================================================================
// 3. SECOND-LINE & MDR-TB DRUGS
// ============================================================================
pub mod second_line {
    use super::{check_positive, TbError, TbFrequency, TbRenalStatus};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum SecondLineTbDrug {
        Levofloxacin,
        Moxifloxacin,
        Bedaquiline,
        Linezolid,
        Clofazimine,
        Cycloserine,
        Ethionamide,
        Delamanid,
        Amikacin,
        Streptomycin,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct SecondLineDosePlan {
        pub drug: SecondLineTbDrug,
        pub dose_per_administration_mg: f64,
        pub total_daily_dose_mg: f64,
        pub frequency: TbFrequency,
        pub renal_adjusted: bool,
        pub monitoring_and_notes: &'static str,
    }

    pub fn second_line_adult_dose(
        drug: SecondLineTbDrug,
        weight_kg: f64,
        renal: TbRenalStatus,
    ) -> Result<SecondLineDosePlan, TbError> {
        let w = check_positive("weight_kg", weight_kg)?;
        let severe_renal = renal == TbRenalStatus::CrClBelow30OrDialysis;

        let plan = match drug {
            SecondLineTbDrug::Levofloxacin => {
                let dose = if w < 46.0 { 750.0 } else { 1000.0 };
                let (freq, adj, note) = if severe_renal {
                    (
                        TbFrequency::ThreeTimesWeekly,
                        true,
                        "CrCl < 30 mL/min: ปรับ Levofloxacin เป็น 750–1,000 mg สัปดาห์ละ 3 ครั้ง (ไม่ลดขนาดต่อมื้อแต่ยืดระยะห่าง) ระวัง QTc และเอ็นอักเสบ",
                    )
                } else {
                    (
                        TbFrequency::OnceDaily,
                        false,
                        "ให้วันละ 1 ครั้ง (น้ำหนัก < 46 kg ใช้ 750 mg, >= 46 kg ใช้ 1,000 mg) แยกห่างจากยาลดกรด/แคลเซียม/เหล็ก อย่างน้อย 2 ชม.",
                    )
                };
                SecondLineDosePlan {
                    drug,
                    dose_per_administration_mg: dose,
                    total_daily_dose_mg: dose,
                    frequency: freq,
                    renal_adjusted: adj,
                    monitoring_and_notes: note,
                }
            }

            SecondLineTbDrug::Moxifloxacin => SecondLineDosePlan {
                drug,
                dose_per_administration_mg: 400.0,
                total_daily_dose_mg: 400.0,
                frequency: TbFrequency::OnceDaily,
                renal_adjusted: false,
                monitoring_and_notes: "ขนาดมาตรฐาน 400 mg OD (High-dose 600–800 mg ในบางสูตร MDR-TB) ไม่ต้องปรับตามไต ติดตามคลื่นไฟฟ้าหัวใจ (QTcF)",
            },

            SecondLineTbDrug::Bedaquiline => SecondLineDosePlan {
                drug,
                dose_per_administration_mg: 400.0,
                total_daily_dose_mg: 400.0,
                frequency: TbFrequency::BedaquilineSchedule,
                renal_adjusted: false,
                monitoring_and_notes: "สัปดาห์ที่ 1–2: 400 mg OD พร้อมอาหาร -> สัปดาห์ที่ 3–24: 200 mg สัปดาห์ละ 3 ครั้ง (ห่างกันอย่างน้อย 48 ชม.) ติดตาม QTcF และ LFT อย่างใกล้ชิด",
            },

            SecondLineTbDrug::Linezolid => SecondLineDosePlan {
                drug,
                dose_per_administration_mg: 600.0,
                total_daily_dose_mg: 600.0,
                frequency: TbFrequency::OnceDaily,
                renal_adjusted: false,
                monitoring_and_notes: "มาตรฐาน 600 mg OD (พิจารณา 300 mg OD หากน้ำหนักน้อยมากหรือเกิดพิษ) ติดตาม CBC (กดไขกระดูก), ปลายประสาทอักเสบ และจอประสาทตา",
            },

            SecondLineTbDrug::Clofazimine => {
                let dose = if w < 30.0 { 50.0 } else { 100.0 };
                SecondLineDosePlan {
                    drug,
                    dose_per_administration_mg: dose,
                    total_daily_dose_mg: dose,
                    frequency: TbFrequency::OnceDaily,
                    renal_adjusted: false,
                    monitoring_and_notes: "ให้พร้อมอาหาร (100 mg OD ในผู้ใหญ่) ไม่ต้องปรับตามไต เตือนผู้ป่วยเรื่องผิวคล้ำขึ้น (Skin discoloration) และติดตาม QTcF",
                }
            }

            SecondLineTbDrug::Cycloserine => {
                if severe_renal {
                    SecondLineDosePlan {
                        drug,
                        dose_per_administration_mg: 250.0,
                        total_daily_dose_mg: 250.0,
                        frequency: TbFrequency::OnceDaily,
                        renal_adjusted: true,
                        monitoring_and_notes: "CrCl < 30 mL/min: ลดเหลือ 250 mg OD หรือ 500 mg สัปดาห์ละ 3 ครั้ง (เสี่ยงพิษต่อระบบประสาทส่วนกลาง/ชัก/จิตเวช) ต้องให้ Vitamin B6 50 mg ต่อทุก 250 mg ของยา",
                    }
                } else {
                    let daily = if w < 46.0 { 500.0 } else { 750.0 };
                    SecondLineDosePlan {
                        drug,
                        dose_per_administration_mg: daily / 2.0,
                        total_daily_dose_mg: daily,
                        frequency: TbFrequency::TwiceDaily,
                        renal_adjusted: false,
                        monitoring_and_notes: "10–15 mg/kg/day (500–750 mg/day แบ่งให้ 2 มื้อ เช่น 250 mg เช้า + 500 mg เย็น) ต้องให้ Vitamin B6 50 mg ต่อทุก 250 mg ของ Cycloserine",
                    }
                }
            }

            SecondLineTbDrug::Ethionamide => {
                let daily = if w < 46.0 { 500.0 } else { 750.0 };
                SecondLineDosePlan {
                    drug,
                    dose_per_administration_mg: daily / 2.0,
                    total_daily_dose_mg: daily,
                    frequency: TbFrequency::TwiceDaily,
                    renal_adjusted: false,
                    monitoring_and_notes: "15–20 mg/kg/day (500–750 mg/day แบ่งให้เพื่อลดอาการคลื่นไส้อาเจียน) ติดตาม LFT และ TSH (เสี่ยง Hypothyroidism)",
                }
            }

            SecondLineTbDrug::Delamanid => SecondLineDosePlan {
                drug,
                dose_per_administration_mg: 100.0,
                total_daily_dose_mg: 200.0,
                frequency: TbFrequency::TwiceDaily,
                renal_adjusted: false,
                monitoring_and_notes: "ผู้ใหญ่: 100 mg BID พร้อมอาหาร นาน 24 สัปดาห์ ติดตาม QTcF และระดับ Albumin (หลีกเลี่ยงหาก Albumin < 2.8 g/dL)",
            },

            SecondLineTbDrug::Amikacin | SecondLineTbDrug::Streptomycin => {
                let raw = (w * 15.0).min(1000.0);
                let rounded = ((raw / 125.0).round() * 125.0).clamp(250.0, 1000.0);
                let (freq, adj, note) = if severe_renal {
                    (
                        TbFrequency::ThreeTimesWeekly,
                        true,
                        "CrCl < 30 mL/min หรือ HD: ปรับเป็น 12–15 mg/kg สัปดาห์ละ 2–3 ครั้ง (ให้หลังฟอกไต) ติดตาม SCr, ระดับยาในเลือด และการได้ยิน (Audiometry)",
                    )
                } else {
                    (
                        TbFrequency::OnceDaily,
                        false,
                        "15 mg/kg/day (สูงสุด 1,000 mg/day; ผู้สูงอายุ > 59 ปี ลดเหลือ 10 mg/kg สูงสุด 750 mg) ติดตามการทำงานของไตและการได้ยินทุกเดือน",
                    )
                };
                SecondLineDosePlan {
                    drug,
                    dose_per_administration_mg: rounded,
                    total_daily_dose_mg: rounded,
                    frequency: freq,
                    renal_adjusted: adj,
                    monitoring_and_notes: note,
                }
            }
        };

        Ok(plan)
    }
}

// ============================================================================
// 4. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use first_line::{
    adult_fdc_dosing, first_line_individual_dose, AdultFdcPlan, FdcPhase, FirstLineDosePlan,
    FirstLineTbDrug,
};
pub use second_line::{second_line_adult_dose, SecondLineDosePlan, SecondLineTbDrug};

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_approx(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "Expected {expected:.4} ± {tolerance}, got {actual:.4}"
        );
    }

    #[test]
    fn test_first_line_individual_normal_and_renal() {
        let h = first_line_individual_dose(
            FirstLineTbDrug::Isoniazid,
            60.0,
            TbPatientGroup::Adult,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_approx(h.practical_dose_mg, 300.0, 1e-6);
        assert_eq!(h.frequency, TbFrequency::OnceDaily);

        let r = first_line_individual_dose(
            FirstLineTbDrug::Rifampicin,
            60.0,
            TbPatientGroup::Adult,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_approx(r.practical_dose_mg, 600.0, 1e-6);

        let z = first_line_individual_dose(
            FirstLineTbDrug::Pyrazinamide,
            60.0,
            TbPatientGroup::Adult,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_approx(z.practical_dose_mg, 1500.0, 1e-6);
        assert_eq!(z.frequency, TbFrequency::OnceDaily);

        let e = first_line_individual_dose(
            FirstLineTbDrug::Ethambutol,
            60.0,
            TbPatientGroup::Adult,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_approx(e.practical_dose_mg, 1200.0, 1e-6);

        let z_renal = first_line_individual_dose(
            FirstLineTbDrug::Pyrazinamide,
            60.0,
            TbPatientGroup::Adult,
            TbRenalStatus::CrClBelow30OrDialysis,
        )
        .unwrap();
        assert_eq!(z_renal.frequency, TbFrequency::ThreeTimesWeekly);

        let e_renal = first_line_individual_dose(
            FirstLineTbDrug::Ethambutol,
            60.0,
            TbPatientGroup::Adult,
            TbRenalStatus::CrClBelow30OrDialysis,
        )
        .unwrap();
        assert_eq!(e_renal.frequency, TbFrequency::ThreeTimesWeekly);
    }

    #[test]
    fn test_adult_fdc_weight_bands_and_renal_guardrail() {
        let fdc4 = adult_fdc_dosing(
            60.0,
            FdcPhase::Intensive4FdcHrze,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_eq!(fdc4.tablets_per_day, 4);
        assert_approx(fdc4.isoniazid_mg, 300.0, 1e-6);
        assert_approx(fdc4.rifampicin_mg, 600.0, 1e-6);
        assert_approx(fdc4.pyrazinamide_mg.unwrap(), 1600.0, 1e-6);
        assert_approx(fdc4.ethambutol_mg.unwrap(), 1100.0, 1e-6);

        assert!(adult_fdc_dosing(
            60.0,
            FdcPhase::Intensive4FdcHrze,
            TbRenalStatus::CrClBelow30OrDialysis
        )
        .is_err());

        let fdc2 = adult_fdc_dosing(
            45.0,
            FdcPhase::Continuation2FdcHr,
            TbRenalStatus::CrClBelow30OrDialysis,
        )
        .unwrap();
        assert_eq!(fdc2.tablets_per_day, 3);
        assert!(fdc2.pyrazinamide_mg.is_none());
    }

    #[test]
    fn test_second_line_tb_dosing() {
        let lfx_ok = second_line_adult_dose(
            SecondLineTbDrug::Levofloxacin,
            60.0,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_approx(lfx_ok.dose_per_administration_mg, 1000.0, 1e-6);
        assert_eq!(lfx_ok.frequency, TbFrequency::OnceDaily);

        let lfx_renal = second_line_adult_dose(
            SecondLineTbDrug::Levofloxacin,
            60.0,
            TbRenalStatus::CrClBelow30OrDialysis,
        )
        .unwrap();
        assert_eq!(lfx_renal.frequency, TbFrequency::ThreeTimesWeekly);
        assert!(lfx_renal.renal_adjusted);

        let cs_renal = second_line_adult_dose(
            SecondLineTbDrug::Cycloserine,
            60.0,
            TbRenalStatus::CrClBelow30OrDialysis,
        )
        .unwrap();
        assert_approx(cs_renal.total_daily_dose_mg, 250.0, 1e-6);
        assert!(cs_renal.renal_adjusted);

        let amk = second_line_adult_dose(
            SecondLineTbDrug::Amikacin,
            50.0,
            TbRenalStatus::CrClAtLeast30,
        )
        .unwrap();
        assert_approx(amk.dose_per_administration_mg, 750.0, 1e-6);
    }
}
