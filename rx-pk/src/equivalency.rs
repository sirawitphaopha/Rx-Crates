//! # Clinical Drug Equivalency Module (`equivalency`)
//!
//! โมดูลเทียบขนาดยาข้ามตัวยาสำหรับงานเภสัชกรรมคลินิก (Roadmap v0.2.0 — Item 1A):
//! 1. **Corticosteroid Equivalency (`steroid`):** แปลงขนาดยาตามฤทธิ์ต้านการอักเสบ
//!    พร้อมข้อมูล Mineralocorticoid potency และ Biological half-life
//! 2. **Opioid Equianalgesia & MME (`opioid`):** คำนวณ Morphine Milligram Equivalents (MME/day)
//!    ทั้งแบบเดี่ยวและแบบรวมหลายรายการ (Multi-regimen) พร้อมระบบหมุนเวียนยา (Opioid Rotation)
//!    ที่รองรับการหักลดขนาดยาเพื่อป้องกัน Incomplete Cross-Tolerance (25%–50%)

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING (พร้อมเชื่อมเข้ากับ ClinicalError ของ rx-pk)
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบข้อมูลนำเข้าในโมดูลเทียบขนาดยา
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum EquivalencyError {
    /// ค่าตัวเลขต้องมากกว่า 0 (เช่น ขนาดยา)
    NonPositiveValue { field: &'static str, value: f64 },
    /// ค่าอยู่นอกช่วงที่ยอมรับได้ (เช่น เปอร์เซ็นต์การหักลด Cross-Tolerance ต้องอยู่ในช่วง 0..=75%)
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    /// รายการยาว่างเปล่าเมื่อคำนวณ MME รวม
    EmptyRegimenList,
}

impl fmt::Display for EquivalencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
            Self::OutOfRange {
                field,
                value,
                min,
                max,
            } => {
                write!(
                    f,
                    "ค่าของ '{field}' ({value}) อยู่นอกช่วงที่ยอมรับได้ [{min}..={max}]"
                )
            }
            Self::EmptyRegimenList => {
                write!(f, "ต้องระบุรายการยาอย่างน้อย 1 รายการเพื่อคำนวณ MME รวม")
            }
        }
    }
}

impl std::error::Error for EquivalencyError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, EquivalencyError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(EquivalencyError::NonPositiveValue { field, value });
    }
    Ok(value)
}

// ============================================================================
// 2. CORTICOSTEROID EQUIVALENCY
// ============================================================================
pub mod steroid {
    use super::{check_positive, EquivalencyError};

    /// ระยะเวลาออกฤทธิ์ทางชีวภาพ (Biological Half-Life) ของยากลุ่ม Corticosteroids
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum DurationClass {
        /// Short-acting (8–12 ชั่วโมง): Hydrocortisone, Cortisone
        ShortActing,
        /// Intermediate-acting (12–36 ชั่วโมง): Prednisone, Prednisolone, Methylprednisolone, Triamcinolone
        IntermediateActing,
        /// Long-acting (36–72 ชั่วโมง): Dexamethasone, Betamethasone
        LongActing,
    }

    /// รายการยา Systemic Corticosteroids มาตรฐานสำหรับเทียบขนาดยาต้านการอักเสบ
    ///
    /// *หมายเหตุ: ไม่รวม Fludrocortisone เนื่องจากใช้เพื่อฤทธิ์ Mineralocorticoid เป็นหลัก*
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum Corticosteroid {
        Hydrocortisone,
        Cortisone,
        Prednisone,
        Prednisolone,
        Methylprednisolone,
        Triamcinolone,
        Dexamethasone,
        Betamethasone,
    }

    /// ข้อมูลเภสัชวิทยาอ้างอิงของ Corticosteroid แต่ละชนิด (เทียบกับ Hydrocortisone = 1.0)
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct SteroidProfile {
        /// ขนาดยาเทียบเท่ามาตรฐาน (mg) ที่ให้ฤทธิ์ต้านการอักเสบเท่ากับ Hydrocortisone 20 mg
        pub equivalent_dose_mg: f64,
        /// ความแรงฤทธิ์ต้านการอักเสบ (Glucocorticoid potency)
        pub anti_inflammatory_potency: f64,
        /// ความแรงฤทธิ์กักเก็บน้ำและเกลือ (Mineralocorticoid potency)
        pub mineralocorticoid_potency: f64,
        /// ช่วงค่าครึ่งชีวิตทางชีวภาพ (ชั่วโมง) `(min, max)`
        pub biological_half_life_hr: (u8, u8),
        /// กลุ่มระยะเวลาออกฤทธิ์
        pub duration_class: DurationClass,
    }

    impl Corticosteroid {
        /// ดึงข้อมูลเภสัชวิทยามาตรฐานของ Corticosteroid แต่ละตัว
        #[must_use]
        pub fn profile(self) -> SteroidProfile {
            match self {
                Self::Hydrocortisone => SteroidProfile {
                    equivalent_dose_mg: 20.0,
                    anti_inflammatory_potency: 1.0,
                    mineralocorticoid_potency: 1.0,
                    biological_half_life_hr: (8, 12),
                    duration_class: DurationClass::ShortActing,
                },
                Self::Cortisone => SteroidProfile {
                    equivalent_dose_mg: 25.0,
                    anti_inflammatory_potency: 0.8,
                    mineralocorticoid_potency: 0.8,
                    biological_half_life_hr: (8, 12),
                    duration_class: DurationClass::ShortActing,
                },
                Self::Prednisone | Self::Prednisolone => SteroidProfile {
                    equivalent_dose_mg: 5.0,
                    anti_inflammatory_potency: 4.0,
                    mineralocorticoid_potency: 0.8,
                    biological_half_life_hr: (12, 36),
                    duration_class: DurationClass::IntermediateActing,
                },
                Self::Methylprednisolone => SteroidProfile {
                    equivalent_dose_mg: 4.0,
                    anti_inflammatory_potency: 5.0,
                    mineralocorticoid_potency: 0.5,
                    biological_half_life_hr: (12, 36),
                    duration_class: DurationClass::IntermediateActing,
                },
                Self::Triamcinolone => SteroidProfile {
                    equivalent_dose_mg: 4.0,
                    anti_inflammatory_potency: 5.0,
                    mineralocorticoid_potency: 0.0,
                    biological_half_life_hr: (12, 36),
                    duration_class: DurationClass::IntermediateActing,
                },
                Self::Dexamethasone => SteroidProfile {
                    equivalent_dose_mg: 0.75,
                    anti_inflammatory_potency: 25.0,
                    mineralocorticoid_potency: 0.0,
                    biological_half_life_hr: (36, 72),
                    duration_class: DurationClass::LongActing,
                },
                Self::Betamethasone => SteroidProfile {
                    equivalent_dose_mg: 0.6,
                    anti_inflammatory_potency: 30.0,
                    mineralocorticoid_potency: 0.0,
                    biological_half_life_hr: (36, 72),
                    duration_class: DurationClass::LongActing,
                },
            }
        }
    }

    /// ผลลัพธ์การแปลงขนาดยา Corticosteroid พร้อมข้อมูลเปรียบเทียบ
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct SteroidConversionResult {
        pub from_drug: Corticosteroid,
        pub from_dose_mg: f64,
        pub to_drug: Corticosteroid,
        /// ขนาดยาเทียบเท่าของยาปลายทาง (mg)
        pub equivalent_dose_mg: f64,
        /// ข้อมูลเภสัชวิทยาของยาปลายทาง (เพื่อดู Mineralocorticoid activity & Half-life)
        pub target_profile: SteroidProfile,
    }

    /// แปลงขนาดยา Systemic Corticosteroid ตามฤทธิ์ต้านการอักเสบ (Anti-inflammatory Equivalency)
    ///
    /// สูตร: `Target Dose = Source Dose × (Target Eq. Dose / Source Eq. Dose)`
    pub fn convert_corticosteroid(
        from_drug: Corticosteroid,
        from_dose_mg: f64,
        to_drug: Corticosteroid,
    ) -> Result<SteroidConversionResult, EquivalencyError> {
        let dose = check_positive("from_dose_mg", from_dose_mg)?;
        let from_prof = from_drug.profile();
        let to_prof = to_drug.profile();

        let eq_dose = dose * (to_prof.equivalent_dose_mg / from_prof.equivalent_dose_mg);

        Ok(SteroidConversionResult {
            from_drug,
            from_dose_mg: dose,
            to_drug,
            equivalent_dose_mg: eq_dose,
            target_profile: to_prof,
        })
    }
}

// ============================================================================
// 3. OPIOID EQUIANALGESIA & MME (MORPHINE MILLIGRAM EQUIVALENTS)
// ============================================================================
pub mod opioid {
    use super::{check_positive, EquivalencyError};

    /// ชนิดยาและเส้นทางการบริหารของ Opioid (แยก Route ชัดเจนเพื่อป้องกันความคลาดเคลื่อน)
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum OpioidAgent {
        /// Morphine รับประทาน (หน่วย: `mg/day`; 30 mg = 30 MME -> factor `1.0`)
        MorphineOral,
        /// Morphine ฉีดเข้าหลอดเลือดดำ/ใต้ผิวหนัง (หน่วย: `mg/day`; 10 mg IV = 30 mg PO -> factor `3.0`)
        MorphineIv,
        /// Hydromorphone รับประทาน (หน่วย: `mg/day`; 7.5 mg PO = 30 mg PO Morphine -> factor `4.0`)
        HydromorphoneOral,
        /// Hydromorphone ฉีด IV (หน่วย: `mg/day`; 1.5 mg IV = 30 mg PO Morphine -> factor `20.0`)
        HydromorphoneIv,
        /// Oxycodone รับประทาน (หน่วย: `mg/day`; 20 mg PO = 30 mg PO Morphine -> factor `1.5`)
        OxycodoneOral,
        /// Codeine รับประทาน (หน่วย: `mg/day`; 200 mg PO = 30 mg PO Morphine -> factor `0.15`)
        CodeineOral,
        /// Tramadol รับประทาน (หน่วย: `mg/day`; อ้างอิงตาราง Equianalgesic 300 mg PO ≈ 30 mg PO Morphine -> factor `0.1`)
        TramadolOral,
        /// Fentanyl ฉีด IV (หน่วย: `mcg/day`; 100 mcg IV ≈ 30 mg PO Morphine -> factor `0.3` ต่อ mcg)
        FentanylIvMcg,
        /// Fentanyl แผ่นแปะผิวหนัง (หน่วย: `mcg/hr`; 25 mcg/hr ≈ 60 mg/day PO Morphine -> factor `2.4` MME/day ต่อ mcg/hr)
        FentanylTransdermalMcgPerHr,
    }

    impl OpioidAgent {
        /// ตัวคูณสำหรับแปลงเป็น Oral Morphine Milligram Equivalents ต่อวัน (`MME/day`)
        #[must_use]
        pub fn mme_factor_per_unit(self) -> f64 {
            match self {
                Self::MorphineOral => 1.0,
                Self::MorphineIv => 3.0,
                Self::HydromorphoneOral => 4.0,
                Self::HydromorphoneIv => 20.0,
                Self::OxycodoneOral => 1.5,
                Self::CodeineOral => 0.15,
                Self::TramadolOral => 0.1,
                Self::FentanylIvMcg => 0.3,
                Self::FentanylTransdermalMcgPerHr => 2.4,
            }
        }

        /// หน่วยมาตรฐานของขนาดยาสำหรับยาและเส้นทางนั้นๆ
        #[must_use]
        pub fn daily_unit_label(self) -> &'static str {
            match self {
                Self::FentanylIvMcg => "mcg/day",
                Self::FentanylTransdermalMcgPerHr => "mcg/hr patch",
                _ => "mg/day",
            }
        }

        /// ระบุกลุ่มตัวยาหลัก (Parent Molecule) เพื่อตรวจว่าเป็นการเปลี่ยนตัวยาหรือไม่
        #[must_use]
        fn parent_molecule(self) -> &'static str {
            match self {
                Self::MorphineOral | Self::MorphineIv => "morphine",
                Self::HydromorphoneOral | Self::HydromorphoneIv => "hydromorphone",
                Self::OxycodoneOral => "oxycodone",
                Self::CodeineOral => "codeine",
                Self::TramadolOral => "tramadol",
                Self::FentanylIvMcg | Self::FentanylTransdermalMcgPerHr => "fentanyl",
            }
        }
    }

    /// ข้อมูลขนาดยา Opioid ต่อวันของผู้ป่วย 1 รายการ
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct OpioidDailyDose {
        pub agent: OpioidAgent,
        /// ปริมาณยารวมต่อวันในหน่วยมาตรฐานของ `agent` (`mg/day`, `mcg/day`, หรือ `mcg/hr` สำหรับแผ่นแปะ)
        pub daily_amount: f64,
    }

    impl OpioidDailyDose {
        pub fn new(agent: OpioidAgent, daily_amount: f64) -> Result<Self, EquivalencyError> {
            Ok(Self {
                agent,
                daily_amount: check_positive("daily_amount", daily_amount)?,
            })
        }

        /// แปลงรายการยานี้เป็นค่า Oral Morphine Milligram Equivalents ต่อวัน (`MME/day`)
        #[must_use]
        pub fn mme_per_day(self) -> f64 {
            self.daily_amount * self.agent.mme_factor_per_unit()
        }
    }

    /// ระดับความเสี่ยงของปริมาณ Opioid ต่อวัน (อ้างอิงแนวทาง CDC)
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum MmeRiskLevel {
        /// `< 50 MME/day`: ความเสี่ยงมาตรฐาน
        Standard,
        /// `50..90 MME/day`: ควรเพิ่มความระมัดระวังและประเมินความจำเป็น
        ElevatedCaution,
        /// `>= 90 MME/day`: ความเสี่ยงสูงต่อการกดการหายใจ (ควรพิจารณา Naloxone & ติดตามใกล้ชิด)
        HighRisk,
    }

    /// ผลลัพธ์การคำนวณ MME รวมจากยา Opioid หลายรายการ
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct TotalMmeResult {
        pub total_mme_per_day: f64,
        pub risk_level: MmeRiskLevel,
    }

    /// คำนวณปริมาณ MME รวมต่อวันจากยา Opioid หลายรายการพร้อมกัน (เช่น Around-the-clock + Breakthrough)
    pub fn total_daily_mme(regimens: &[OpioidDailyDose]) -> Result<TotalMmeResult, EquivalencyError> {
        if regimens.is_empty() {
            return Err(EquivalencyError::EmptyRegimenList);
        }

        let mut total = 0.0;
        for item in regimens {
            check_positive("daily_amount", item.daily_amount)?;
            total += item.mme_per_day();
        }

        let risk_level = classify_mme_risk(total);

        Ok(TotalMmeResult {
            total_mme_per_day: total,
            risk_level,
        })
    }

    /// จำแนกระดับความเสี่ยงจากค่า MME/day
    #[must_use]
    pub fn classify_mme_risk(mme_per_day: f64) -> MmeRiskLevel {
        if mme_per_day >= 90.0 {
            MmeRiskLevel::HighRisk
        } else if mme_per_day >= 50.0 {
            MmeRiskLevel::ElevatedCaution
        } else {
            MmeRiskLevel::Standard
        }
    }

    /// ผลลัพธ์จากการหมุนเวียนยา Opioid (Opioid Rotation)
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct OpioidRotationResult {
        pub source_mme_per_day: f64,
        pub target_agent: OpioidAgent,
        pub target_unit: &'static str,
        /// ขนาดยาเทียบเท่า 100% ก่อนหักลด Cross-Tolerance
        pub raw_equianalgesic_daily_dose: f64,
        /// เปอร์เซ็นต์ที่หักลดสำหรับ Incomplete Cross-Tolerance
        pub cross_tolerance_reduction_percent: f64,
        /// ขนาดยาแนะนำหลังหักลด Cross-Tolerance
        pub recommended_daily_dose: f64,
        /// ระดับความเสี่ยงตามค่า MME/day
        pub risk_level: MmeRiskLevel,
        /// คำเตือนทางคลินิก (เช่น เปลี่ยนชนิดยาแต่ยังไม่ได้หักลด Cross-Tolerance 25–50%)
        pub clinical_warning: Option<&'static str>,
    }

    /// หมุนเวียนยา Opioid (Opioid Rotation) พร้อมตัวเลือกหักลด Incomplete Cross-Tolerance
    ///
    /// - `cross_tolerance_reduction_percent`: แนะนำ `25.0` ถึง `50.0` เมื่อเปลี่ยนไปใช้ตัวยา Opioid ชนิดใหม่
    ///   (รับค่าได้ตั้งแต่ `0.0` ถึง `75.0`)
    pub fn rotate_opioid(
        source: OpioidDailyDose,
        target: OpioidAgent,
        cross_tolerance_reduction_percent: f64,
    ) -> Result<OpioidRotationResult, EquivalencyError> {
        check_positive("source.daily_amount", source.daily_amount)?;
        if !cross_tolerance_reduction_percent.is_finite()
            || !(0.0..=75.0).contains(&cross_tolerance_reduction_percent)
        {
            return Err(EquivalencyError::OutOfRange {
                field: "cross_tolerance_reduction_percent",
                value: cross_tolerance_reduction_percent,
                min: 0.0,
                max: 75.0,
            });
        }

        let mme = source.mme_per_day();
        let raw_target = mme / target.mme_factor_per_unit();
        let retention_factor = 1.0 - (cross_tolerance_reduction_percent / 100.0);
        let recommended = raw_target * retention_factor;

        let is_different_molecule = source.agent.parent_molecule() != target.parent_molecule();
        let clinical_warning = if is_different_molecule && cross_tolerance_reduction_percent < 25.0
        {
            Some("กำลังเปลี่ยนชนิดยา Opioid แต่หักลด Cross-Tolerance น้อยกว่า 25% — แนะนำให้พิจารณาลดขนาดยา 25%–50% เพื่อความปลอดภัย")
        } else if target == OpioidAgent::FentanylTransdermalMcgPerHr && mme < 60.0 {
            Some("Fentanyl Transdermal Patch เหมาะสำหรับผู้ป่วยที่ทนต่อ Opioid แล้ว (>= 60 MME/day) และต้องเลือกความแรงแผ่นแปะมาตรฐาน (12, 25, 50, 75, 100 mcg/hr)")
        } else {
            None
        };

        Ok(OpioidRotationResult {
            source_mme_per_day: mme,
            target_agent: target,
            target_unit: target.daily_unit_label(),
            raw_equianalgesic_daily_dose: raw_target,
            cross_tolerance_reduction_percent,
            recommended_daily_dose: recommended,
            risk_level: classify_mme_risk(mme),
            clinical_warning,
        })
    }
}

// ============================================================================
// 4. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use opioid::{
    classify_mme_risk, rotate_opioid, total_daily_mme, MmeRiskLevel, OpioidAgent, OpioidDailyDose,
    OpioidRotationResult, TotalMmeResult,
};
pub use steroid::{
    convert_corticosteroid, Corticosteroid, DurationClass, SteroidConversionResult, SteroidProfile,
};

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
    fn test_corticosteroid_equivalency() {
        let pred_to_mp = convert_corticosteroid(
            Corticosteroid::Prednisolone,
            20.0,
            Corticosteroid::Methylprednisolone,
        )
        .unwrap();
        assert_approx(pred_to_mp.equivalent_dose_mg, 16.0, 1e-6);
        assert_eq!(
            pred_to_mp.target_profile.duration_class,
            DurationClass::IntermediateActing
        );

        let pred_to_dex = convert_corticosteroid(
            Corticosteroid::Prednisolone,
            20.0,
            Corticosteroid::Dexamethasone,
        )
        .unwrap();
        assert_approx(pred_to_dex.equivalent_dose_mg, 3.0, 1e-6);
        assert_approx(pred_to_dex.target_profile.mineralocorticoid_potency, 0.0, 1e-6);
        assert_eq!(
            pred_to_dex.target_profile.duration_class,
            DurationClass::LongActing
        );

        let hydro_to_pred = convert_corticosteroid(
            Corticosteroid::Hydrocortisone,
            100.0,
            Corticosteroid::Prednisolone,
        )
        .unwrap();
        assert_approx(hydro_to_pred.equivalent_dose_mg, 25.0, 1e-6);

        assert!(
            convert_corticosteroid(Corticosteroid::Prednisone, 0.0, Corticosteroid::Dexamethasone)
                .is_err()
        );
    }

    #[test]
    fn test_opioid_mme_and_rotation_with_cross_tolerance() {
        let mo_iv = OpioidDailyDose::new(OpioidAgent::MorphineIv, 20.0).unwrap();
        let rot = rotate_opioid(mo_iv, OpioidAgent::OxycodoneOral, 25.0).unwrap();

        assert_approx(rot.source_mme_per_day, 60.0, 1e-6);
        assert_approx(rot.raw_equianalgesic_daily_dose, 40.0, 1e-6);
        assert_approx(rot.recommended_daily_dose, 30.0, 1e-6);
        assert_eq!(rot.target_unit, "mg/day");
        assert_eq!(rot.risk_level, MmeRiskLevel::ElevatedCaution);
        assert!(rot.clinical_warning.is_none());

        let rot_no_cut = rotate_opioid(mo_iv, OpioidAgent::HydromorphoneOral, 0.0).unwrap();
        assert_approx(rot_no_cut.recommended_daily_dose, 15.0, 1e-6);
        assert!(rot_no_cut.clinical_warning.is_some());

        let mo_po = OpioidDailyDose::new(OpioidAgent::MorphineOral, 60.0).unwrap();
        let rot_patch =
            rotate_opioid(mo_po, OpioidAgent::FentanylTransdermalMcgPerHr, 25.0).unwrap();
        assert_approx(rot_patch.raw_equianalgesic_daily_dose, 25.0, 1e-6);
        assert_approx(rot_patch.recommended_daily_dose, 18.75, 1e-6);
        assert_eq!(rot_patch.target_unit, "mcg/hr patch");
    }

    #[test]
    fn test_opioid_total_daily_mme_multi_regimen() {
        let regimens = [
            OpioidDailyDose::new(OpioidAgent::MorphineOral, 60.0).unwrap(),
            OpioidDailyDose::new(OpioidAgent::OxycodoneOral, 20.0).unwrap(),
        ];
        let total = total_daily_mme(&regimens).unwrap();
        assert_approx(total.total_mme_per_day, 90.0, 1e-6);
        assert_eq!(total.risk_level, MmeRiskLevel::HighRisk);

        let fent = OpioidDailyDose::new(OpioidAgent::FentanylIvMcg, 300.0).unwrap();
        assert_approx(fent.mme_per_day(), 90.0, 1e-6);

        assert!(total_daily_mme(&[]).is_err());
    }
}
