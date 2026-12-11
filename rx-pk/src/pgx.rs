//! # Pharmacogenomics (PGx) Clinical Dosing Module (`pgx`)
//!
//! โมดูลประเมินและปรับขนาดยาตามลักษณะทางพันธุกรรม (อ้างอิงแนวทาง CPIC, DPWG และแนวทางเภสัชพันธุศาสตร์ในประเทศไทย):
//! 1. **Isoniazid (`nat2`):** แปลผล Diplotype ของยีน *NAT2* (`*4`, `*5`, `*6`, `*7`, `*14`)
//!    และคำนวณปรับขนาดยา Isoniazid (`2.5` / `5.0` / `7.5 mg/kg/day`)
//! 2. **Warfarin (`warfarin_pgx`):** ประเมินช่วงขนาดยาเริ่มต้น (`mg/day` และ `mg/week`)
//!    จากยีน *CYP2C9* ร่วมกับ *VKORC1 (-1639G>A)*
//! 3. **Clopidogrel (`cyp2c19`):** ประเมินความเสี่ยงการดื้อยา/ลิ่มเลือดอุดตันตามยีน *CYP2C19*
//! 4. **Thiopurines — Azathioprine / 6-MP (`thiopurine`):** ประเมินร่วมกันทั้งยีน *TPMT* และ *NUDT15*
//! 5. **HLA Hypersensitivity Screening (`hla`):** คัดกรองความเสี่ยงผื่นแพ้ยารุนแรง (SCARs / SJS / TEN / HSR)
//!    สำหรับ **Allopurinol (*HLA-B\*58:01*)**, **Carbamazepine/Oxcarbazepine (*HLA-B\*15:02*)**
//!    และ **Abacavir (*HLA-B\*57:01*)**

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & SHARED TYPES
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum PgxError {
    NonPositiveValue { field: &'static str, value: f64 },
}

impl fmt::Display for PgxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveValue { field, value } => {
                write!(f, "ค่าของ '{field}' ต้องมากกว่า 0 (ได้รับค่า: {value})")
            }
        }
    }
}

impl std::error::Error for PgxError {}

fn check_positive(field: &'static str, value: f64) -> Result<f64, PgxError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(PgxError::NonPositiveValue { field, value });
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PgxActionLevel {
    StandardDosing,
    AdjustDose,
    AvoidAndUseAlternative,
    Contraindicated,
}

// ============================================================================
// 2. ISONIAZID & NAT2 ACETYLATOR STATUS
// ============================================================================
pub mod nat2 {
    use super::{check_positive, PgxActionLevel, PgxError};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum Nat2Allele {
        Star4,
        Star12,
        Star13,
        Star5,
        Star6,
        Star7,
        Star14,
    }

    impl Nat2Allele {
        #[must_use]
        pub fn is_rapid(self) -> bool {
            matches!(self, Self::Star4 | Self::Star12 | Self::Star13)
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum Nat2Phenotype {
        RapidAcetylator,
        IntermediateAcetylator,
        SlowAcetylator,
    }

    impl Nat2Phenotype {
        #[must_use]
        pub fn from_diplotype(allele_1: Nat2Allele, allele_2: Nat2Allele) -> Self {
            match (allele_1.is_rapid(), allele_2.is_rapid()) {
                (true, true) => Self::RapidAcetylator,
                (true, false) | (false, true) => Self::IntermediateAcetylator,
                (false, false) => Self::SlowAcetylator,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct IsoniazidNat2Plan {
        pub phenotype: Nat2Phenotype,
        pub action: PgxActionLevel,
        pub target_mg_per_kg_day: f64,
        pub calculated_daily_dose_mg: f64,
        pub practical_daily_dose_mg: f64,
        pub clinical_guidance: &'static str,
    }

    pub fn isoniazid_nat2_dosing(
        weight_kg: f64,
        phenotype: Nat2Phenotype,
    ) -> Result<IsoniazidNat2Plan, PgxError> {
        let w = check_positive("weight_kg", weight_kg)?;

        let (mg_per_kg, cap_mg, action, guidance) = match phenotype {
            Nat2Phenotype::RapidAcetylator => (
                7.5,
                450.0,
                PgxActionLevel::AdjustDose,
                "Rapid Acetylator: มีความเสี่ยงระดับยา Isoniazid ต่ำกว่าเกณฑ์ พิจารณาเพิ่มขนาดยาเป็น ~7.5 mg/kg/day (สูงสุด 450 mg/day) ร่วมกับ Vitamin B6 และติดตามอาการทางคลินิก",
            ),
            Nat2Phenotype::IntermediateAcetylator => (
                5.0,
                300.0,
                PgxActionLevel::StandardDosing,
                "Intermediate Acetylator: ใช้ขนาดยามาตรฐาน ~5 mg/kg/day (สูงสุด 300 mg/day) และติดตามค่าเอนไซม์ตับตามปกติ",
            ),
            Nat2Phenotype::SlowAcetylator => (
                2.5,
                150.0,
                PgxActionLevel::AdjustDose,
                "Slow Acetylator: มีความเสี่ยงสูงต่อภาวะตับอักเสบจากยา (DILI) พิจารณาลดขนาดยาเหลือ ~2.5 mg/kg/day (สูงสุด 150 mg/day) และติดตามค่า LFT อย่างใกล้ชิด",
            ),
        };

        let calc_mg = (w * mg_per_kg).min(cap_mg);
        let practical_mg = ((calc_mg / 50.0).round() * 50.0).max(50.0).min(cap_mg);

        Ok(IsoniazidNat2Plan {
            phenotype,
            action,
            target_mg_per_kg_day: mg_per_kg,
            calculated_daily_dose_mg: calc_mg,
            practical_daily_dose_mg: practical_mg,
            clinical_guidance: guidance,
        })
    }
}

// ============================================================================
// 3. WARFARIN PHARMACOGENOMICS (CYP2C9 + VKORC1 -1639G>A)
// ============================================================================
pub mod warfarin_pgx {
    use super::PgxActionLevel;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum Cyp2c9Genotype {
        Star1Star1,
        Star1Star2,
        Star1Star3,
        Star2Star2,
        Star2Star3,
        Star3Star3,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum Vkorc1Genotype {
        GG,
        GA,
        AA,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct WarfarinPgxEstimate {
        pub action: PgxActionLevel,
        pub expected_daily_dose_mg: (f64, f64),
        pub expected_weekly_dose_mg: (f64, f64),
        pub midpoint_weekly_mg: f64,
        pub clinical_guidance: &'static str,
    }

    #[must_use]
    pub fn warfarin_pgx_dose_range(
        cyp2c9: Cyp2c9Genotype,
        vkorc1: Vkorc1Genotype,
    ) -> WarfarinPgxEstimate {
        use Cyp2c9Genotype::{
            Star1Star1, Star1Star2, Star1Star3, Star2Star2, Star2Star3, Star3Star3,
        };
        use Vkorc1Genotype::{AA, GA, GG};

        let (min_d, max_d) = match (vkorc1, cyp2c9) {
            (GG, Star1Star1) => (5.0, 7.0),
            (GG, Star1Star2) => (5.0, 7.0),
            (GG, Star1Star3) => (3.0, 4.0),
            (GG, Star2Star2) => (3.0, 4.0),
            (GG, Star2Star3) => (3.0, 4.0),
            (GG, Star3Star3) => (0.5, 2.0),

            (GA, Star1Star1) => (5.0, 7.0),
            (GA, Star1Star2) => (3.0, 4.0),
            (GA, Star1Star3) => (3.0, 4.0),
            (GA, Star2Star2) => (3.0, 4.0),
            (GA, Star2Star3) => (0.5, 2.0),
            (GA, Star3Star3) => (0.5, 2.0),

            (AA, Star1Star1) => (3.0, 4.0),
            (AA, Star1Star2) => (3.0, 4.0),
            (AA, Star1Star3) => (0.5, 2.0),
            (AA, Star2Star2) => (0.5, 2.0),
            (AA, Star2Star3) => (0.5, 2.0),
            (AA, Star3Star3) => (0.5, 2.0),
        };

        let (action, guidance) = if max_d <= 2.0 {
            (
                PgxActionLevel::AdjustDose,
                "ไวต่อ Warfarin สูงมาก (Very High Sensitivity): เริ่มขนาดยาต่ำมาก (0.5–2 mg/day) และติดตาม INR ถี่เป็นพิเศษเพื่อป้องกันภาวะเลือดออก",
            )
        } else if max_d <= 4.0 {
            (
                PgxActionLevel::AdjustDose,
                "ไวต่อ Warfarin ปานกลาง–สูง: แนะนำลดขนาดยาเริ่มต้นเหลือ 3–4 mg/day และปรับตามค่า INR",
            )
        } else {
            (
                PgxActionLevel::StandardDosing,
                "ความไวต่อ Warfarin อยู่ในเกณฑ์ปกติ: เริ่มขนาดยามาตรฐาน 5–7 mg/day (พิจารณาปัจจัยอายุ/น้ำหนัก/ยาร่วมด้วย)",
            )
        };

        let min_w = min_d * 7.0;
        let max_w = max_d * 7.0;

        WarfarinPgxEstimate {
            action,
            expected_daily_dose_mg: (min_d, max_d),
            expected_weekly_dose_mg: (min_w, max_w),
            midpoint_weekly_mg: (min_w + max_w) / 2.0,
            clinical_guidance: guidance,
        }
    }
}

// ============================================================================
// 4. CLOPIDOGREL & CYP2C19 (CPIC)
// ============================================================================
pub mod cyp2c19 {
    use super::PgxActionLevel;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum Cyp2c19Phenotype {
        UltrarapidMetabolizer,
        RapidMetabolizer,
        NormalMetabolizer,
        IntermediateMetabolizer,
        PoorMetabolizer,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct ClopidogrelPgxRecommendation {
        pub phenotype: Cyp2c19Phenotype,
        pub action: PgxActionLevel,
        pub clinical_guidance: &'static str,
    }

    #[must_use]
    pub fn clopidogrel_cyp2c19_guidance(
        phenotype: Cyp2c19Phenotype,
    ) -> ClopidogrelPgxRecommendation {
        match phenotype {
            Cyp2c19Phenotype::UltrarapidMetabolizer
            | Cyp2c19Phenotype::RapidMetabolizer
            | Cyp2c19Phenotype::NormalMetabolizer => ClopidogrelPgxRecommendation {
                phenotype,
                action: PgxActionLevel::StandardDosing,
                clinical_guidance: "ใช้ Clopidogrel ขนาดมาตรฐานได้ตามปกติ (75 mg/day)",
            },
            Cyp2c19Phenotype::IntermediateMetabolizer => ClopidogrelPgxRecommendation {
                phenotype,
                action: PgxActionLevel::AvoidAndUseAlternative,
                clinical_guidance: "Intermediate Metabolizer: การสร้าง Active Metabolite ลดลง เสี่ยงเกิดลิ่มเลือดอุดตัน (โดยเฉพาะใน ACS/PCI) — แนะนำเปลี่ยนไปใช้ Prasugrel หรือ Ticagrelor หากไม่มีข้อห้าม",
            },
            Cyp2c19Phenotype::PoorMetabolizer => ClopidogrelPgxRecommendation {
                phenotype,
                action: PgxActionLevel::AvoidAndUseAlternative,
                clinical_guidance: "Poor Metabolizer: ประสิทธิภาพ Clopidogrel ลดลงอย่างมาก เสี่ยง Stent Thrombosis สูง — หลีกเลี่ยง Clopidogrel และเปลี่ยนไปใช้ Prasugrel หรือ Ticagrelor",
            },
        }
    }
}

// ============================================================================
// 5. THIOPURINES (AZATHIOPRINE / 6-MP) & TPMT / NUDT15 (CPIC)
// ============================================================================
pub mod thiopurine {
    use super::PgxActionLevel;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum ThiopurineEnzymePhenotype {
        NormalMetabolizer,
        IntermediateMetabolizer,
        PoorMetabolizer,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct ThiopurinePgxPlan {
        pub tpmt: ThiopurineEnzymePhenotype,
        pub nudt15: ThiopurineEnzymePhenotype,
        pub action: PgxActionLevel,
        pub starting_dose_percent_range: (f64, f64),
        pub clinical_guidance: &'static str,
    }

    #[must_use]
    pub fn thiopurine_pgx_guidance(
        tpmt: ThiopurineEnzymePhenotype,
        nudt15: ThiopurineEnzymePhenotype,
    ) -> ThiopurinePgxPlan {
        use ThiopurineEnzymePhenotype::{
            IntermediateMetabolizer as IM, NormalMetabolizer as NM, PoorMetabolizer as PM,
        };

        let (action, pct_range, guidance) = match (tpmt, nudt15) {
            (PM, _) | (_, PM) => (
                PgxActionLevel::AvoidAndUseAlternative,
                (0.0, 10.0),
                "Poor Metabolizer (TPMT หรือ NUDT15): เสี่ยงกดไขกระดูกรุนแรงถึงชีวิต — แนะนำหลีกเลี่ยงในโรคที่ไม่ใช่มะเร็ง หรือลดขนาดยาเหลือ 10% (สัปดาห์ละ 3 ครั้ง) หากจำเป็นต้องใช้ในโรคมะเร็ง",
            ),
            (IM, IM) => (
                PgxActionLevel::AdjustDose,
                (20.0, 50.0),
                "Compound Intermediate Metabolizer (ทั้ง TPMT และ NUDT15): ความเสี่ยงกดไขกระดูกสูงกว่าปกติ พิจารณาลดขนาดยาเริ่มต้นลงอย่างมาก (เหลือ 20%–50%) และติดตาม CBC ใกล้ชิด",
            ),
            (IM, NM) | (NM, IM) => (
                PgxActionLevel::AdjustDose,
                (30.0, 80.0),
                "Intermediate Metabolizer: ลดขนาดยาเริ่มต้นเหลือ 30%–80% ของขนาดมาตรฐาน (สำหรับ NUDT15 IM แนะนำเริ่มที่ ~50%) และค่อยๆ ปรับเพิ่มตามผล CBC",
            ),
            (NM, NM) => (
                PgxActionLevel::StandardDosing,
                (100.0, 100.0),
                "Normal Metabolizer ทั้ง TPMT และ NUDT15: เริ่มขนาดยามาตรฐาน 100% และติดตาม CBC ตามปกติ",
            ),
        };

        ThiopurinePgxPlan {
            tpmt,
            nudt15,
            action,
            starting_dose_percent_range: pct_range,
            clinical_guidance: guidance,
        }
    }
}

// ============================================================================
// 6. HLA HYPERSENSITIVITY SCREENING (THAI / CPIC ESSENTIAL PANEL)
// ============================================================================
pub mod hla {
    use super::PgxActionLevel;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum HlaDrug {
        Allopurinol,
        Carbamazepine,
        Oxcarbazepine,
        Abacavir,
    }

    impl HlaDrug {
        #[must_use]
        pub fn risk_allele_name(self) -> &'static str {
            match self {
                Self::Allopurinol => "HLA-B*58:01",
                Self::Carbamazepine | Self::Oxcarbazepine => "HLA-B*15:02",
                Self::Abacavir => "HLA-B*57:01",
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    pub struct HlaScreeningResult {
        pub drug: HlaDrug,
        pub risk_allele: &'static str,
        pub is_positive: bool,
        pub action: PgxActionLevel,
        pub clinical_guidance: &'static str,
    }

    #[must_use]
    pub fn evaluate_hla_screening(drug: HlaDrug, is_positive: bool) -> HlaScreeningResult {
        let (action, guidance) = if is_positive {
            let msg = match drug {
                HlaDrug::Allopurinol => {
                    "พบ HLA-B*58:01: ห้ามใช้ Allopurinol (เสี่ยง SJS/TEN/DRESS สูงมาก) — พิจารณาเปลี่ยนไปใช้ยาทางเลือกอื่น เช่น Febuxostat หรือ Benzbromarone"
                }
                HlaDrug::Carbamazepine => {
                    "พบ HLA-B*15:02: ห้ามใช้ Carbamazepine (เสี่ยง SJS/TEN สูงมากในประชากรไทย/เอเชีย) — หลีกเลี่ยงและระวังการใช้ยากันชักกลุ่ม Aromatic อื่น เช่น Oxcarbazepine/Phenytoin"
                }
                HlaDrug::Oxcarbazepine => {
                    "พบ HLA-B*15:02: ห้ามใช้ Oxcarbazepine (เสี่ยง SJS/TEN สูง) — เปลี่ยนไปใช้ยากันชักกลุ่ม Non-aromatic ทางเลือกอื่น"
                }
                HlaDrug::Abacavir => {
                    "พบ HLA-B*57:01: ห้ามใช้ Abacavir เด็ดขาด (เสี่ยง Abacavir Hypersensitivity Reaction รุนแรงถึงชีวิต) — บันทึกประวัติแพ้ยาและเลือกสูตร ARV อื่น"
                }
            };
            (PgxActionLevel::Contraindicated, msg)
        } else {
            (
                PgxActionLevel::StandardDosing,
                "ไม่พบอัลลีลเสี่ยง: สามารถเริ่มใช้ยาตามขนาดมาตรฐานได้ แต่ยังคงต้องเฝ้าระวังอาการผื่นแพ้ยาทางคลินิกตามปกติ",
            )
        };

        HlaScreeningResult {
            drug,
            risk_allele: drug.risk_allele_name(),
            is_positive,
            action,
            clinical_guidance: guidance,
        }
    }
}

// ============================================================================
// 7. RE-EXPORTS & UNIT TESTS
// ============================================================================
pub use cyp2c19::{clopidogrel_cyp2c19_guidance, ClopidogrelPgxRecommendation, Cyp2c19Phenotype};
pub use hla::{evaluate_hla_screening, HlaDrug, HlaScreeningResult};
pub use nat2::{isoniazid_nat2_dosing, IsoniazidNat2Plan, Nat2Allele, Nat2Phenotype};
pub use thiopurine::{thiopurine_pgx_guidance, ThiopurineEnzymePhenotype, ThiopurinePgxPlan};
pub use warfarin_pgx::{
    warfarin_pgx_dose_range, Cyp2c9Genotype, Vkorc1Genotype, WarfarinPgxEstimate,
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
    fn test_isoniazid_nat2_diplotype_and_dosing() {
        let rapid_pheno = Nat2Phenotype::from_diplotype(Nat2Allele::Star4, Nat2Allele::Star4);
        assert_eq!(rapid_pheno, Nat2Phenotype::RapidAcetylator);
        let rapid_plan = isoniazid_nat2_dosing(60.0, rapid_pheno).unwrap();
        assert_eq!(rapid_plan.action, PgxActionLevel::AdjustDose);
        assert_approx(rapid_plan.practical_daily_dose_mg, 450.0, 1e-6);

        let inter_pheno = Nat2Phenotype::from_diplotype(Nat2Allele::Star4, Nat2Allele::Star6);
        assert_eq!(inter_pheno, Nat2Phenotype::IntermediateAcetylator);
        let inter_plan = isoniazid_nat2_dosing(60.0, inter_pheno).unwrap();
        assert_eq!(inter_plan.action, PgxActionLevel::StandardDosing);
        assert_approx(inter_plan.practical_daily_dose_mg, 300.0, 1e-6);

        let slow_pheno = Nat2Phenotype::from_diplotype(Nat2Allele::Star6, Nat2Allele::Star7);
        assert_eq!(slow_pheno, Nat2Phenotype::SlowAcetylator);
        let slow_plan = isoniazid_nat2_dosing(60.0, slow_pheno).unwrap();
        assert_eq!(slow_plan.action, PgxActionLevel::AdjustDose);
        assert_approx(slow_plan.practical_daily_dose_mg, 150.0, 1e-6);

        assert!(isoniazid_nat2_dosing(0.0, slow_pheno).is_err());
    }

    #[test]
    fn test_warfarin_pgx_table() {
        let est = warfarin_pgx_dose_range(Cyp2c9Genotype::Star1Star1, Vkorc1Genotype::AA);
        assert_eq!(est.action, PgxActionLevel::AdjustDose);
        assert_approx(est.expected_daily_dose_mg.0, 3.0, 1e-6);
        assert_approx(est.expected_daily_dose_mg.1, 4.0, 1e-6);
        assert_approx(est.expected_weekly_dose_mg.0, 21.0, 1e-6);
        assert_approx(est.expected_weekly_dose_mg.1, 28.0, 1e-6);

        let sens = warfarin_pgx_dose_range(Cyp2c9Genotype::Star1Star3, Vkorc1Genotype::AA);
        assert_approx(sens.expected_daily_dose_mg.1, 2.0, 1e-6);
    }

    #[test]
    fn test_clopidogrel_thiopurine_and_hla() {
        let clop_pm = clopidogrel_cyp2c19_guidance(Cyp2c19Phenotype::PoorMetabolizer);
        assert_eq!(clop_pm.action, PgxActionLevel::AvoidAndUseAlternative);

        let aza_nudt15_im = thiopurine_pgx_guidance(
            ThiopurineEnzymePhenotype::NormalMetabolizer,
            ThiopurineEnzymePhenotype::IntermediateMetabolizer,
        );
        assert_eq!(aza_nudt15_im.action, PgxActionLevel::AdjustDose);
        assert_approx(aza_nudt15_im.starting_dose_percent_range.0, 30.0, 1e-6);

        let aza_pm = thiopurine_pgx_guidance(
            ThiopurineEnzymePhenotype::NormalMetabolizer,
            ThiopurineEnzymePhenotype::PoorMetabolizer,
        );
        assert_eq!(aza_pm.action, PgxActionLevel::AvoidAndUseAlternative);

        let cbz_pos = evaluate_hla_screening(HlaDrug::Carbamazepine, true);
        assert_eq!(cbz_pos.risk_allele, "HLA-B*15:02");
        assert_eq!(cbz_pos.action, PgxActionLevel::Contraindicated);

        let allo_neg = evaluate_hla_screening(HlaDrug::Allopurinol, false);
        assert_eq!(allo_neg.risk_allele, "HLA-B*58:01");
        assert_eq!(allo_neg.action, PgxActionLevel::StandardDosing);
    }
}
