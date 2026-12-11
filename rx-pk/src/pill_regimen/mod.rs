//! # Weekly Pill Regimen Optimizer (`pill_regimen`)
//!
//! โมดูลจัดตารางเม็ดยารายสัปดาห์แบบคณิตศาสตร์เชิงการจัด (Combinatorial Dose Solver)
//! สำหรับยาที่ต้องปรับขนาดยารวมต่อสัปดาห์อย่างละเอียด เช่น **Warfarin (6–50 mg/week)**
//!
//! ## หลักการคัดกรองทางคลินิก (Clinical Heuristics)
//! 1. **ความแม่นยำของขนาดยารายสัปดาห์:** เข้าใกล้ Target Weekly Dose มากที่สุด
//! 2. **ใช้ความแรงเดียวเป็นหลัก (Single-Strength Preference):** ลดความสับสนของสีเม็ดยา
//!    (เช่น ใช้เฉพาะเม็ดสีชมพู 3 mg หรือสีส้ม 2 mg เพียงขนาดเดียว)
//! 3. **หักเม็ดให้น้อยที่สุด:** ให้ความสำคัญกับ เต็มเม็ด > ครึ่งเม็ด > เลี่ยงการหักเสี้ยวเม็ด (1/4 เม็ด)
//! 4. **ขนาดยาแต่ละวันแกว่งน้อยที่สุดและกระจายสม่ำเสมอ:** ใช้ขนาดยาไม่เกิน 2 ระดับต่อสัปดาห์
//!    และกระจายวันที่กินขนาดยาต่างกันให้ห่างกันสม่ำเสมอตลอด 7 วัน (จันทร์–อาทิตย์)

use std::fmt;

// ============================================================================
// 1. ERROR HANDLING & CONFIGURATION
// ============================================================================

/// ข้อผิดพลาดจากการตรวจสอบเงื่อนไขการจัดตารางเม็ดยา
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum PillRegimenError {
    /// ค่าตัวเลขต้องมากกว่า 0 และเป็นจำนวนจริง
    NonPositiveValue { field: &'static str, value: f64 },
    /// ค่าอยู่นอกช่วงที่ยอมรับได้ (เช่น เปอร์เซ็นต์การปรับขนาดยาเกิน ±50%)
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
    /// ไม่ได้ระบุความแรงเม็ดยาที่มีในคลัง
    EmptyTabletStrengths,
    /// ไม่พบตารางเม็ดยาที่ผ่านเกณฑ์ความคลาดเคลื่อนที่กำหนด
    NoFeasibleRegimen { target_weekly_mg: f64 },
}

impl fmt::Display for PillRegimenError {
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
            Self::EmptyTabletStrengths => {
                write!(f, "ต้องระบุความแรงเม็ดยาที่มีในคลังอย่างน้อย 1 ขนาด")
            }
            Self::NoFeasibleRegimen { target_weekly_mg } => {
                write!(
                    f,
                    "ไม่พบตารางเม็ดยาที่ใกล้เคียงขนาดเป้าหมาย {target_weekly_mg:.2} mg/week ภายใต้เงื่อนไขที่กำหนด"
                )
            }
        }
    }
}

impl std::error::Error for PillRegimenError {}

/// วันในสัปดาห์สำหรับจัดเรียงตารางกินยา 7 วัน
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DayOfWeek {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl DayOfWeek {
    pub const ALL: [Self; 7] = [
        Self::Mon,
        Self::Tue,
        Self::Wed,
        Self::Thu,
        Self::Fri,
        Self::Sat,
        Self::Sun,
    ];
}

/// เงื่อนไขและข้อจำกัดหน้างานสำหรับตัวคำนวณตารางเม็ดยา
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RegimenConstraints {
    /// อนุญาตให้หักครึ่งเม็ด (0.5 เม็ด) หรือไม่ (ค่าเริ่มต้น: `true`)
    pub allow_half_tablets: bool,
    /// อนุญาตให้หักเสี้ยวเม็ด (0.25 เม็ด) หรือไม่ (ค่าเริ่มต้น: `false` เพื่อลดความคลาดเคลื่อน)
    pub allow_quarter_tablets: bool,
    /// อนุญาตให้เว้นวันไม่กินยา (0 mg ในบางวัน) หรือไม่ (ค่าเริ่มต้น: `true` แต่จะถูกหักคะแนน)
    pub allow_skip_days: bool,
    /// ห้ามเว้นวันไม่กินยาติดกัน 2 วันขึ้นไป (เช่น จันทร์–อังคาร) เพื่อป้องกันระดับยาตกต่ำเกินไป (ค่าเริ่มต้น: `true`)
    pub forbid_consecutive_skip_days: bool,
    /// จัดวันที่กินขนาดยาต่างจากวันหลัก (เช่น วันหยุดยา หรือวันปรับโดส) ให้ตรงกับสุดสัปดาห์ (เสาร์–อาทิตย์) เพื่อให้ง่ายต่อการจำ (ค่าเริ่มต้น: `false`)
    pub prefer_weekend_special_days: bool,
    /// อนุญาตให้ใช้เม็ดยา 2 ความแรงร่วมกันได้หรือไม่ หากใช้ความแรงเดียวไม่ลงตัว (ค่าเริ่มต้น: `false` เพื่อกันความสับสนสีเม็ดยา)
    pub allow_dual_strength_combination: bool,
    /// บังคับเลือกใช้ความแรงเม็ดยาที่ผู้ป่วยมีอยู่เดิมที่บ้าน (mg) หากระบุไว้ (ค่าเริ่มต้น: `None`)
    pub preferred_strength_mg: Option<f64>,
    /// ส่วนต่างสูงสุดที่ยอมรับได้ระหว่างขนาดยาวันที่มากที่สุดกับน้อยที่สุดในสัปดาห์ (mg) (ค่าเริ่มต้น: `None` = ไม่จำกัด)
    pub max_daily_dose_spread_mg: Option<f64>,
    /// จำนวนเม็ดสูงสุดที่รับได้ต่อวัน (ค่าเริ่มต้น: `4.0` เม็ด/วัน)
    pub max_tablets_per_day: f64,
    /// ความคลาดเคลื่อนสูงสุดที่ยอมรับได้เทียบกับขนาดยาเป้าหมาย (%) (ค่าเริ่มต้น: `5.0%`)
    pub max_deviation_percent: f64,
    /// จำนวนแผนตารางยาที่ดีที่สุดที่ต้องการให้คืนค่า (ค่าเริ่มต้น: `5`)
    pub top_n: usize,
}

impl Default for RegimenConstraints {
    fn default() -> Self {
        Self {
            allow_half_tablets: true,
            allow_quarter_tablets: false,
            allow_skip_days: true,
            forbid_consecutive_skip_days: true,
            prefer_weekend_special_days: false,
            allow_dual_strength_combination: false,
            preferred_strength_mg: None,
            max_daily_dose_spread_mg: None,
            max_tablets_per_day: 4.0,
            max_deviation_percent: 5.0,
            top_n: 5,
        }
    }
}

/// ความแรงเม็ดยา Warfarin มาตรฐานในประเทศไทย (2 mg ส้ม, 3 mg ชมพู, 5 mg ฟ้า)
pub const THAI_WARFARIN_STRENGTHS_MG: [f64; 3] = [2.0, 3.0, 5.0];

// ============================================================================
// 2. OUTPUT STRUCTURES
// ============================================================================

/// รายละเอียดการกินยาในแต่ละวัน (1 วัน)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DailyPillSlot {
    pub day: DayOfWeek,
    /// ความแรงเม็ดยาที่กินในวันนี้ (mg)
    pub strength_mg: f64,
    /// จำนวนเม็ดที่กินในวันนี้ (เช่น `0.0`, `0.5`, `1.0`, `1.5`, `2.0`)
    pub tablets: f64,
    /// ขนาดยาที่ได้รับในวันนี้ (mg)
    pub dose_mg: f64,
}

/// แผนตารางการกินยารายสัปดาห์ที่ผ่านการจัดอันดับแล้ว
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WeeklyRegimenPlan {
    /// ความแรงเม็ดยาหลักที่เลือกใช้ (mg)
    pub tablet_strength_mg: f64,
    /// ความแรงเม็ดยารอง (mg) — มีค่าเฉพาะเมื่อเปิด `allow_dual_strength_combination` และใช้ 2 ความแรงร่วมกัน
    pub secondary_strength_mg: Option<f64>,
    /// ตารางกินยา 7 วัน (จันทร์–อาทิตย์)
    pub schedule: [DailyPillSlot; 7],
    /// ขนาดยารวมต่อสัปดาห์ที่ทำได้จริง (mg/week)
    pub achieved_weekly_mg: f64,
    /// ขนาดยาเป้าหมายที่ต้องการ (mg/week)
    pub target_weekly_mg: f64,
    /// ความคลาดเคลื่อนจากเป้าหมายเป็นเปอร์เซ็นต์ (`(achieved - target) / target * 100`)
    pub deviation_percent: f64,
    /// จำนวนวันในสัปดาห์ที่ต้องหักครึ่งเม็ด
    pub half_split_days: u8,
    /// จำนวนวันในสัปดาห์ที่ต้องหักเสี้ยวเม็ด (1/4 หรือ 3/4)
    pub quarter_split_days: u8,
    /// จำนวนวันในสัปดาห์ที่เว้นไม่กินยา (0 mg)
    pub skip_days: u8,
    /// ส่วนต่างระหว่างขนาดยาสูงสุดและต่ำสุดในสัปดาห์ (mg) — ยิ่งน้อยระดับยายิ่งนิ่ง
    pub daily_dose_spread_mg: f64,
    /// จำนวนเม็ดยารวมที่ใช้ต่อสัปดาห์
    pub total_tablets_per_week: f64,
    /// คะแนนความเหมาะสม (Penalty Score — ยิ่งต่ำยิ่งดี)
    pub penalty_score: f64,
}


pub mod optimizer;
pub mod warfarin;

pub use optimizer::*;
pub use warfarin::*;

// ============================================================================
// 5. UNIT TESTS
// ============================================================================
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
    fn test_exact_uniform_warfarin_regimens() {
        let opts = RegimenConstraints::default();

        let plans_21 = optimize_thai_warfarin_weekly(21.0, &opts).unwrap();
        let best_21 = &plans_21[0];
        assert_approx(best_21.tablet_strength_mg, 3.0, 1e-6);
        assert_approx(best_21.achieved_weekly_mg, 21.0, 1e-6);
        assert_eq!(best_21.half_split_days, 0);
        assert_eq!(best_21.skip_days, 0);
        assert_approx(best_21.daily_dose_spread_mg, 0.0, 1e-6);

        let plans_35 = optimize_thai_warfarin_weekly(35.0, &opts).unwrap();
        let best_35 = &plans_35[0];
        assert_approx(best_35.tablet_strength_mg, 5.0, 1e-6);
        assert_approx(best_35.achieved_weekly_mg, 35.0, 1e-6);
        assert_eq!(best_35.half_split_days, 0);
    }

    #[test]
    fn test_alternating_warfarin_regimen_18mg_and_even_spacing() {
        let opts = RegimenConstraints::default();

        let plans = optimize_thai_warfarin_weekly(18.0, &opts).unwrap();
        let best = &plans[0];
        assert_approx(best.achieved_weekly_mg, 18.0, 1e-6);
        assert_eq!(best.skip_days, 0);

        let sum_days: f64 = best.schedule.iter().map(|s| s.dose_mg).sum();
        assert_approx(sum_days, best.achieved_weekly_mg, 1e-6);

        let high_days: Vec<usize> = best
            .schedule
            .iter()
            .enumerate()
            .filter(|(_, s)| s.dose_mg > best.tablet_strength_mg)
            .map(|(idx, _)| idx)
            .collect();
        if high_days.len() == 2 {
            assert!(high_days[1] - high_days[0] >= 2);
        }
    }

    #[test]
    fn test_low_dose_warfarin_and_validation() {
        let opts = RegimenConstraints::default();

        let plans_7 = optimize_thai_warfarin_weekly(7.0, &opts).unwrap();
        let best_7 = &plans_7[0];
        assert_approx(best_7.achieved_weekly_mg, 7.0, 1e-6);
        assert_eq!(best_7.skip_days, 0);

        assert!(optimize_thai_warfarin_weekly(0.0, &opts).is_err());
        assert!(optimize_weekly_regimen(21.0, &[], &opts).is_err());
    }

    #[test]
    fn test_advanced_warfarin_weekly_constraints() {
        let weekend_opts = RegimenConstraints {
            prefer_weekend_special_days: true,
            preferred_strength_mg: Some(2.0),
            ..RegimenConstraints::default()
        };
        let plans_16 = optimize_thai_warfarin_weekly(16.0, &weekend_opts).unwrap();
        let best_16 = &plans_16[0];
        assert_approx(best_16.tablet_strength_mg, 2.0, 1e-6);
        assert_approx(best_16.achieved_weekly_mg, 16.0, 1e-6);
        assert_eq!(best_16.schedule[5].day, DayOfWeek::Sat);
        assert_approx(best_16.schedule[5].dose_mg, 4.0, 1e-6);

        let no_consec_skip = RegimenConstraints {
            allow_half_tablets: false,
            allow_skip_days: true,
            forbid_consecutive_skip_days: true,
            preferred_strength_mg: Some(2.0),
            ..RegimenConstraints::default()
        };
        let plans_10 = optimize_thai_warfarin_weekly(10.0, &no_consec_skip).unwrap();
        let best_10 = &plans_10[0];
        assert_eq!(best_10.skip_days, 2);
        assert!(!optimizer::has_consecutive_skips(&best_10.schedule));

        let dual_opts = RegimenConstraints {
            allow_half_tablets: false,
            allow_skip_days: false,
            allow_dual_strength_combination: true,
            ..RegimenConstraints::default()
        };
        let plans_19 = optimize_thai_warfarin_weekly(19.0, &dual_opts).unwrap();
        let best_19 = &plans_19[0];
        assert_approx(best_19.achieved_weekly_mg, 19.0, 1e-6);
        assert_eq!(best_19.half_split_days, 0);
        assert_eq!(best_19.secondary_strength_mg, Some(2.0));

        let low_spread = RegimenConstraints {
            max_daily_dose_spread_mg: Some(2.0),
            ..RegimenConstraints::default()
        };
        let plans_spread = optimize_thai_warfarin_weekly(18.0, &low_spread).unwrap();
        assert!(plans_spread[0].daily_dose_spread_mg <= 2.0 + 1e-6);
    }

    #[test]
    fn test_reverse_weekly_dose_change_12_to_16mg() {
        let rev = calculate_weekly_dose_change(12.0, 16.0).unwrap();
        assert_approx(rev.delta_weekly_mg, 4.0, 1e-6);
        assert_approx(rev.percent_change, 33.3333, 0.01);
        assert_approx(rev.ratio_multiplier, 1.3333, 0.001);
        assert_eq!(rev.severity, DoseChangeSeverity::HighVolatilityWarning);

        let dec = calculate_weekly_dose_change(20.0, 18.0).unwrap();
        assert_approx(dec.percent_change, -10.0, 1e-6);
        assert_eq!(dec.severity, DoseChangeSeverity::Conservative);
    }

    #[test]
    fn test_adjust_warfarin_by_percent_ranges_and_50_percent_cap() {
        let opts = RegimenConstraints::default();

        let inc_10_15 = adjust_warfarin_by_percent_range(
            14.0,
            DoseAdjustmentRange::Percent10To15(AdjustmentDirection::Increase),
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .unwrap();
        assert_approx(inc_10_15.recommended_plan.achieved_weekly_mg, 16.0, 1e-6);
        assert_approx(inc_10_15.actual_percent_change, 14.2857, 0.01);
        assert_eq!(inc_10_15.recommended_plan.half_split_days, 0);

        let custom_50 = adjust_warfarin_by_percent_range(
            30.0,
            DoseAdjustmentRange::CustomRange {
                direction: AdjustmentDirection::Decrease,
                min_percent: 40.0,
                max_percent: 50.0,
            },
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .unwrap();
        assert!(
            custom_50.recommended_plan.achieved_weekly_mg >= 15.0
                && custom_50.recommended_plan.achieved_weekly_mg <= 18.0
        );
        assert!(custom_50.high_adjustment_warning.is_some());

        assert!(adjust_warfarin_by_percent_range(
            20.0,
            DoseAdjustmentRange::CustomExactPercent(55.0),
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .is_err());
        assert!(adjust_warfarin_by_percent_range(
            20.0,
            DoseAdjustmentRange::CustomRange {
                direction: AdjustmentDirection::Decrease,
                min_percent: 10.0,
                max_percent: 60.0,
            },
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .is_err());
    }

    #[test]
    fn test_inr_guided_auto_decision_engine() {
        let opts = RegimenConstraints::default();

        let low_inr = recommend_warfarin_inr_adjustment(
            &WarfarinInrConsultInput {
                current_inr: 1.65,
                target_inr: WarfarinInrTarget::Standard2_0To3_0,
                current_weekly_mg: 14.0,
                bleeding_status: WarfarinBleedingStatus::None,
                has_reversible_transient_cause: false,
                followup_days: Some(14),
            },
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .unwrap();
        assert_eq!(low_inr.action, InrClinicalAction::Increase10To15Percent);
        assert_approx(low_inr.recommended_regimen.achieved_weekly_mg, 16.0, 1e-6);
        assert_eq!(low_inr.hold_doses_days, 0);
        assert_eq!(low_inr.dispensing_tablets_needed, 16);

        let transient = recommend_warfarin_inr_adjustment(
            &WarfarinInrConsultInput {
                current_inr: 1.65,
                target_inr: WarfarinInrTarget::Standard2_0To3_0,
                current_weekly_mg: 14.0,
                bleeding_status: WarfarinBleedingStatus::None,
                has_reversible_transient_cause: true,
                followup_days: Some(14),
            },
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .unwrap();
        assert_eq!(transient.action, InrClinicalAction::ContinueSameDose);
        assert_approx(transient.recommended_regimen.achieved_weekly_mg, 14.0, 1e-6);

        let high_inr = recommend_warfarin_inr_adjustment(
            &WarfarinInrConsultInput {
                current_inr: 4.2,
                target_inr: WarfarinInrTarget::Standard2_0To3_0,
                current_weekly_mg: 21.0,
                bleeding_status: WarfarinBleedingStatus::None,
                has_reversible_transient_cause: false,
                followup_days: Some(7),
            },
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .unwrap();
        assert_eq!(
            high_inr.action,
            InrClinicalAction::Hold1DoseAndDecrease10To15Percent
        );
        assert_eq!(high_inr.hold_doses_days, 1);
        assert!(high_inr.recommended_regimen.achieved_weekly_mg < 21.0);

        let bleed = recommend_warfarin_inr_adjustment(
            &WarfarinInrConsultInput {
                current_inr: 3.8,
                target_inr: WarfarinInrTarget::Standard2_0To3_0,
                current_weekly_mg: 21.0,
                bleeding_status: WarfarinBleedingStatus::MajorOrLifeThreateningBleeding,
                has_reversible_transient_cause: false,
                followup_days: Some(7),
            },
            &THAI_WARFARIN_STRENGTHS_MG,
            &opts,
        )
        .unwrap();
        assert_eq!(
            bleed.action,
            InrClinicalAction::EmergencyReversalPccAndIvVitK10Mg
        );
        assert_eq!(bleed.dispensing_tablets_needed, 0);
    }
}
