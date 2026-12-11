//! Warfarin Weekly Dose Change, Titration & INR Auto-Decision.

use super::optimizer::optimize_weekly_regimen;
use super::{PillRegimenError, RegimenConstraints, WeeklyRegimenPlan};

// ============================================================================
// 4. WARFARIN DOSE TITRATION, REVERSE % CALCULATION & INR-GUIDED PROTOCOL
// ============================================================================

/// ระดับความรุนแรงของความเสี่ยงจากการเปลี่ยนขนาดยา Warfarin รายสัปดาห์
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DoseChangeSeverity {
    NoChange,
    Conservative,
    Moderate,
    AggressiveCaution,
    HighVolatilityWarning,
}

/// ผลลัพธ์การคำนวณย้อนกลับ (Reverse Calculation) จากขนาดยาเดิมไปขนาดยาใหม่
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct WeeklyDoseChangeAnalysis {
    pub previous_weekly_mg: f64,
    pub new_weekly_mg: f64,
    pub delta_weekly_mg: f64,
    pub percent_change: f64,
    pub ratio_multiplier: f64,
    pub severity: DoseChangeSeverity,
    pub clinical_note: &'static str,
}

/// **Reverse Calculation:** คำนวณย้อนกลับว่าจากขนาดยาเดิม (`previous_weekly_mg`) ไปขนาดยาใหม่ (`new_weekly_mg`)
/// มีการเพิ่มหรือลดลงกี่เปอร์เซ็นต์ (`%`) พร้อมประเมินความเสี่ยง INR แกว่ง
pub fn calculate_weekly_dose_change(
    previous_weekly_mg: f64,
    new_weekly_mg: f64,
) -> Result<WeeklyDoseChangeAnalysis, PillRegimenError> {
    if !previous_weekly_mg.is_finite() || previous_weekly_mg <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "previous_weekly_mg",
            value: previous_weekly_mg,
        });
    }
    if !new_weekly_mg.is_finite() || new_weekly_mg <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "new_weekly_mg",
            value: new_weekly_mg,
        });
    }

    let delta = new_weekly_mg - previous_weekly_mg;
    let pct = (delta / previous_weekly_mg) * 100.0;
    let abs_pct = pct.abs();

    let (severity, note) = if abs_pct < 1e-6 {
        (
            DoseChangeSeverity::NoChange,
            "คงขนาดยารวมต่อสัปดาห์เท่าเดิม (0%)",
        )
    } else if abs_pct <= 10.0 + 1e-6 {
        (
            DoseChangeSeverity::Conservative,
            "ปรับขนาดยาเล็กน้อย (<= 10%): อยู่ในเกณฑ์ปลอดภัยมาตรฐาน แนะนำนัดเจาะ INR ซ้ำใน 1–2 สัปดาห์",
        )
    } else if abs_pct <= 20.0 + 1e-6 {
        (
            DoseChangeSeverity::Moderate,
            "ปรับขนาดยาปานกลาง (10%–20%): เหมาะสมเมื่อ INR อยู่นอกช่วงเป้าหมายชัดเจน แนะนำนัดเจาะ INR ซ้ำใน 1 สัปดาห์",
        )
    } else if abs_pct <= 30.0 + 1e-6 {
        (
            DoseChangeSeverity::AggressiveCaution,
            "เตือน: ปรับขนาดยามากกว่า 20% (20%–30%)! อาจทำให้ INR แกว่งเกินเป้าใน 5–7 วันข้างหน้า แนะนำนัดเจาะ INR เร็วขึ้น (ภายใน 5–7 วัน)",
        )
    } else {
        (
            DoseChangeSeverity::HighVolatilityWarning,
            "เตือนความเสี่ยงสูง! ปรับขนาดยาเกิน 30% เสี่ยงภาวะเลือดออกหรือลิ่มเลือดอุดตันซ้ำ ตรวจสอบว่าไม่ได้เกิดจากสาเหตุชั่วคราว (เช่น ลืมกินยา/ยาปฏิชีวนะ) และนัดเจาะ INR ภายใน 3–5 วัน",
        )
    };

    Ok(WeeklyDoseChangeAnalysis {
        previous_weekly_mg,
        new_weekly_mg,
        delta_weekly_mg: delta,
        percent_change: pct,
        ratio_multiplier: new_weekly_mg / previous_weekly_mg,
        severity,
        clinical_note: note,
    })
}

/// ทิศทางการปรับขนาดยา Warfarin
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AdjustmentDirection {
    Increase,
    Decrease,
}

/// รูปแบบการระบุเปอร์เซ็นต์การปรับขนาดยา (รองรับช่วงสำเร็จรูป `5–10%`, `10–15%`, `15–20%`, `20–25%` หรือกำหนดเองสูงสุด `±50%`)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DoseAdjustmentRange {
    Percent5To10(AdjustmentDirection),
    Percent10To15(AdjustmentDirection),
    Percent15To20(AdjustmentDirection),
    Percent20To25(AdjustmentDirection),
    CustomExactPercent(f64),
    CustomRange {
        direction: AdjustmentDirection,
        min_percent: f64,
        max_percent: f64,
    },
}

impl DoseAdjustmentRange {
    /// แปลงเป็น `(min_signed_pct, max_signed_pct)` พร้อมตรวจสอบเพดานสูงสุด `±50%`
    pub fn to_signed_percent_bounds(self) -> Result<(f64, f64), PillRegimenError> {
        let sign = |dir: AdjustmentDirection| -> f64 {
            match dir {
                AdjustmentDirection::Increase => 1.0,
                AdjustmentDirection::Decrease => -1.0,
            }
        };

        match self {
            Self::Percent5To10(d) => {
                let s = sign(d);
                let (a, b) = (s * 5.0, s * 10.0);
                Ok((a.min(b), a.max(b)))
            }
            Self::Percent10To15(d) => {
                let s = sign(d);
                let (a, b) = (s * 10.0, s * 15.0);
                Ok((a.min(b), a.max(b)))
            }
            Self::Percent15To20(d) => {
                let s = sign(d);
                let (a, b) = (s * 15.0, s * 20.0);
                Ok((a.min(b), a.max(b)))
            }
            Self::Percent20To25(d) => {
                let s = sign(d);
                let (a, b) = (s * 20.0, s * 25.0);
                Ok((a.min(b), a.max(b)))
            }
            Self::CustomExactPercent(p) => {
                if !p.is_finite() || !(-50.0..=50.0).contains(&p) {
                    return Err(PillRegimenError::OutOfRange {
                        field: "custom_percent (max ±50%)",
                        value: p,
                        min: -50.0,
                        max: 50.0,
                    });
                }
                Ok((p, p))
            }
            Self::CustomRange {
                direction,
                min_percent,
                max_percent,
            } => {
                if !min_percent.is_finite() || !(0.0..=50.0).contains(&min_percent) {
                    return Err(PillRegimenError::OutOfRange {
                        field: "min_percent (0..=50%)",
                        value: min_percent,
                        min: 0.0,
                        max: 50.0,
                    });
                }
                if !max_percent.is_finite()
                    || !(0.0..=50.0).contains(&max_percent)
                    || max_percent < min_percent
                {
                    return Err(PillRegimenError::OutOfRange {
                        field: "max_percent (min_percent..=50%)",
                        value: max_percent,
                        min: min_percent,
                        max: 50.0,
                    });
                }
                let s = sign(direction);
                let (a, b) = (s * min_percent, s * max_percent);
                Ok((a.min(b), a.max(b)))
            }
        }
    }
}

/// ผลลัพธ์การปรับขนาดยา Warfarin ตามช่วงเปอร์เซ็นต์ที่เลือก พร้อมตารางเม็ดยา 7 วันที่ลงตัวที่สุด
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct WarfarinTitrationResult {
    pub previous_weekly_mg: f64,
    pub requested_percent_range: (f64, f64),
    pub target_weekly_mg_range: (f64, f64),
    pub midpoint_target_weekly_mg: f64,
    pub recommended_plan: WeeklyRegimenPlan,
    pub alternative_plans: Vec<WeeklyRegimenPlan>,
    pub actual_percent_change: f64,
    pub high_adjustment_warning: Option<&'static str>,
}

/// ปรับขนาดยา Warfarin ตามช่วงเปอร์เซ็นต์ที่เลือก (เช่น `5–10%`, `10–15%`, `15–20%`, `20–25%` หรือกำหนดเองสูงสุด `±50%`)
pub fn adjust_warfarin_by_percent_range(
    previous_weekly_mg: f64,
    adjustment: DoseAdjustmentRange,
    available_strengths_mg: &[f64],
    constraints: &RegimenConstraints,
) -> Result<WarfarinTitrationResult, PillRegimenError> {
    if !previous_weekly_mg.is_finite() || previous_weekly_mg <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "previous_weekly_mg",
            value: previous_weekly_mg,
        });
    }
    if available_strengths_mg.is_empty() {
        return Err(PillRegimenError::EmptyTabletStrengths);
    }

    let (min_pct, max_pct) = adjustment.to_signed_percent_bounds()?;
    let min_mg = previous_weekly_mg * (1.0 + min_pct / 100.0);
    let max_mg = previous_weekly_mg * (1.0 + max_pct / 100.0);
    let mid_mg = (min_mg + max_mg) / 2.0;

    let half_span_mg = ((max_mg - min_mg) / 2.0)
        .max(mid_mg * (constraints.max_deviation_percent / 100.0));
    let dynamic_dev_pct = (half_span_mg / mid_mg) * 100.0;

    let search_constraints = RegimenConstraints {
        max_deviation_percent: dynamic_dev_pct,
        top_n: 20,
        ..*constraints
    };

    let mut plans = optimize_weekly_regimen(mid_mg, available_strengths_mg, &search_constraints)?;

    let in_bounds: Vec<WeeklyRegimenPlan> = plans
        .iter()
        .filter(|p| p.achieved_weekly_mg >= min_mg - 1e-6 && p.achieved_weekly_mg <= max_mg + 1e-6)
        .cloned()
        .collect();

    if !in_bounds.is_empty() {
        plans = in_bounds;
    }

    plans.truncate(constraints.top_n.max(1));
    let best = plans[0].clone();
    let actual_pct = ((best.achieved_weekly_mg - previous_weekly_mg) / previous_weekly_mg) * 100.0;

    let warning = if actual_pct.abs() > 25.0 + 1e-6 {
        Some("เตือน: ขนาดยาใหม่เปลี่ยนแปลงเกิน 25% จากเดิม — เสี่ยง INR แกว่งรุนแรง ควรนัดติดตาม INR ภายใน 5–7 วัน")
    } else if actual_pct.abs() > 20.0 + 1e-6 {
        Some("หมายเหตุ: ขนาดยาใหม่เปลี่ยนแปลงเกิน 20% จากเดิม — แนะนำนัดติดตาม INR ภายใน 1 สัปดาห์")
    } else {
        None
    };

    Ok(WarfarinTitrationResult {
        previous_weekly_mg,
        requested_percent_range: (min_pct, max_pct),
        target_weekly_mg_range: (min_mg, max_mg),
        midpoint_target_weekly_mg: mid_mg,
        recommended_plan: best,
        alternative_plans: plans,
        actual_percent_change: actual_pct,
        high_adjustment_warning: warning,
    })
}

/// ช่วงเป้าหมาย INR ตามข้อบ่งชี้ทางคลินิก
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WarfarinInrTarget {
    Standard2_0To3_0,
    MechanicalValve2_5To3_5,
}

impl WarfarinInrTarget {
    #[must_use]
    pub fn bounds(self) -> (f64, f64) {
        match self {
            Self::Standard2_0To3_0 => (2.0, 3.0),
            Self::MechanicalValve2_5To3_5 => (2.5, 3.5),
        }
    }
}

/// สถานะภาวะเลือดออกของผู้ป่วยขณะมาตรวจ INR
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WarfarinBleedingStatus {
    None,
    MinorBleeding,
    MajorOrLifeThreateningBleeding,
}

/// แนวทางการจัดการทางคลินิกที่ระบบเลือกให้จากค่า INR และบริบทผู้ป่วย
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InrClinicalAction {
    ContinueSameDose,
    ContinueSameDoseWithOptionalSingleBoost,
    Increase5To10Percent,
    Increase10To15Percent,
    Increase15To20Percent,
    Decrease5To10Percent,
    Hold1DoseAndDecrease10To15Percent,
    Hold1To2DosesConsiderVitKAndDecrease15To20Percent,
    HoldGiveOralVitK2_5To5MgAndDecrease20Percent,
    EmergencyReversalPccAndIvVitK10Mg,
}

/// ข้อมูลนำเข้าสำหรับระบบแนะนำการปรับขนาดยา Warfarin อัตโนมัติตามค่า INR
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WarfarinInrConsultInput {
    pub current_inr: f64,
    pub target_inr: WarfarinInrTarget,
    pub current_weekly_mg: f64,
    pub bleeding_status: WarfarinBleedingStatus,
    pub has_reversible_transient_cause: bool,
    pub followup_days: Option<u16>,
}

/// คำแนะนำฉบับสมบูรณ์สำหรับเภสัชกรคลินิก
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct WarfarinInrRecommendation {
    pub current_inr: f64,
    pub target_inr_range: (f64, f64),
    pub action: InrClinicalAction,
    pub recommended_percent_range: (f64, f64),
    pub hold_doses_days: u8,
    pub vitamin_k_guidance: Option<&'static str>,
    pub recommended_regimen: WeeklyRegimenPlan,
    pub actual_percent_change: f64,
    pub next_inr_recheck_schedule: &'static str,
    pub dispensing_tablets_needed: u32,
    pub dispensing_days: u16,
    pub clinical_rationale: &'static str,
}

/// คำนวณจำนวนเม็ดยาทั้งหมดที่ต้องจ่ายจริงจากตารางรายสัปดาห์และจำนวนวันนัด
#[must_use]
pub fn calculate_dispensing_tablets(
    plan: &WeeklyRegimenPlan,
    days: u16,
    hold_days: u8,
) -> u32 {
    let active_days = days.saturating_sub(u16::from(hold_days));
    if active_days == 0 {
        return 0;
    }
    let full_weeks = u32::from(active_days / 7);
    let rem_days = usize::from(active_days % 7);

    let tablets_per_week: f64 = plan.schedule.iter().map(|s| s.tablets).sum();
    let rem_tablets: f64 = plan.schedule.iter().take(rem_days).map(|s| s.tablets).sum();

    ((tablets_per_week * f64::from(full_weeks)) + rem_tablets).ceil() as u32
}

/// **Auto-Decision Engine:** วิเคราะห์ค่า INR ร่วมกับภาวะเลือดออกและปัจจัยชั่วคราว
/// เพื่อเลือกเปอร์เซ็นต์การปรับขนาดยา (`5–10%`, `10–15%`, `15–20%`) จัดตารางเม็ดยา 7 วัน และคำนวณเม็ดยาจ่ายจริง
pub fn recommend_warfarin_inr_adjustment(
    input: &WarfarinInrConsultInput,
    available_strengths_mg: &[f64],
    constraints: &RegimenConstraints,
) -> Result<WarfarinInrRecommendation, PillRegimenError> {
    if !input.current_inr.is_finite() || input.current_inr <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "current_inr",
            value: input.current_inr,
        });
    }
    if !input.current_weekly_mg.is_finite() || input.current_weekly_mg <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "current_weekly_mg",
            value: input.current_weekly_mg,
        });
    }
    if available_strengths_mg.is_empty() {
        return Err(PillRegimenError::EmptyTabletStrengths);
    }

    let (low_target, high_target) = input.target_inr.bounds();
    let days = input.followup_days.unwrap_or(14);

    if input.bleeding_status == WarfarinBleedingStatus::MajorOrLifeThreateningBleeding {
        let same_plan =
            optimize_weekly_regimen(input.current_weekly_mg, available_strengths_mg, constraints)?
                .into_iter()
                .next()
                .unwrap();
        return Ok(WarfarinInrRecommendation {
            current_inr: input.current_inr,
            target_inr_range: (low_target, high_target),
            action: InrClinicalAction::EmergencyReversalPccAndIvVitK10Mg,
            recommended_percent_range: (0.0, 0.0),
            hold_doses_days: 7,
            vitamin_k_guidance: Some(
                "ให้ Vitamin K1 (Phytomenadione) 10 mg IV ช้าๆ ใน 30 นาที ร่วมกับ 4-Factor PCC (25–50 units/kg ตาม INR) ทันที!",
            ),
            recommended_regimen: same_plan,
            actual_percent_change: 0.0,
            next_inr_recheck_schedule: "เจาะ INR ซ้ำหลังให้ 4-Factor PCC 15–30 นาที และทุก 6 ชม. ใน 24 ชม. แรก",
            dispensing_tablets_needed: 0,
            dispensing_days: days,
            clinical_rationale: "ภาวะเลือดออกรุนแรง/คุกคามชีวิต: หยุด Warfarin ทันที ส่งต่อห้องฉุกเฉิน/นอน รพ. เพื่อแก้ฤทธิ์ด้วย 4-Factor PCC + IV Vitamin K1 10 mg และหาตำแหน่งเลือดออก",
        });
    }

    if input.has_reversible_transient_cause
        && input.bleeding_status == WarfarinBleedingStatus::None
        && input.current_inr < 5.0
    {
        let same_plan =
            optimize_weekly_regimen(input.current_weekly_mg, available_strengths_mg, constraints)?
                .into_iter()
                .next()
                .unwrap();
        let hold = if input.current_inr > high_target + 0.5 {
            1
        } else {
            0
        };
        let disp = calculate_dispensing_tablets(&same_plan, days, hold);
        return Ok(WarfarinInrRecommendation {
            current_inr: input.current_inr,
            target_inr_range: (low_target, high_target),
            action: InrClinicalAction::ContinueSameDose,
            recommended_percent_range: (0.0, 0.0),
            hold_doses_days: hold,
            vitamin_k_guidance: None,
            recommended_regimen: same_plan,
            actual_percent_change: 0.0,
            next_inr_recheck_schedule: "นัดเจาะ INR ซ้ำใน 1–2 สัปดาห์ หลังแก้ไขปัจจัยชั่วคราวแล้ว",
            dispensing_tablets_needed: disp,
            dispensing_days: days,
            clinical_rationale: "ค่า INR หลุดช่วงเป้าหมายจากสาเหตุชั่วคราวที่ทราบแน่ชัด (เช่น ลืมกินยา/กินยาซ้ำ/อาหารหรือยาระยะสั้น): ไม่แนะนำให้ปรับขนาดยารายสัปดาห์ถาวร ให้เน้นบริบาลเภสัชกรรมและคงขนาดยาเดิม",
        });
    }

    let inr = input.current_inr;

    if inr >= low_target - 1e-6 && inr <= high_target + 1e-6 {
        let same_plan =
            optimize_weekly_regimen(input.current_weekly_mg, available_strengths_mg, constraints)?
                .into_iter()
                .next()
                .unwrap();
        let disp = calculate_dispensing_tablets(&same_plan, days, 0);
        return Ok(WarfarinInrRecommendation {
            current_inr: inr,
            target_inr_range: (low_target, high_target),
            action: InrClinicalAction::ContinueSameDose,
            recommended_percent_range: (0.0, 0.0),
            hold_doses_days: 0,
            vitamin_k_guidance: None,
            recommended_regimen: same_plan,
            actual_percent_change: 0.0,
            next_inr_recheck_schedule: "หาก INR นิ่งติดต่อกัน >= 2–3 ครั้ง สามารถขยายเวลานัดเป็นทุก 4–12 สัปดาห์",
            dispensing_tablets_needed: disp,
            dispensing_days: days,
            clinical_rationale: "INR อยู่ในช่วงเป้าหมายการรักษาแล้ว: คงขนาดยารายสัปดาห์เดิม",
        });
    }

    if inr < low_target {
        let gap = low_target - inr;
        let (action, adj_range, recheck, rationale) = if gap <= 0.2 {
            (
                InrClinicalAction::Increase5To10Percent,
                DoseAdjustmentRange::Percent5To10(AdjustmentDirection::Increase),
                "นัดเจาะ INR ซ้ำใน 1–2 สัปดาห์",
                "INR ต่ำกว่าเป้าหมายเล็กน้อย (ห่าง <= 0.2): แนะนำเพิ่มขนาดยารายสัปดาห์ 5–10% (หรือหากเคยนิ่งมานานอาจพิจารณาคงขนาดเดิมและตรวจซ้ำใน 1–2 สัปดาห์)",
            )
        } else if gap <= 0.5 {
            (
                InrClinicalAction::Increase10To15Percent,
                DoseAdjustmentRange::Percent10To15(AdjustmentDirection::Increase),
                "นัดเจาะ INR ซ้ำใน 1–2 สัปดาห์",
                "INR ต่ำกว่าเป้าหมายปานกลาง (ห่าง 0.21–0.5): แนะนำเพิ่มขนาดยารายสัปดาห์ 10–15% และทบทวนวินัยการกินยา/อาหารวิตามินเคสูง",
            )
        } else {
            (
                InrClinicalAction::Increase15To20Percent,
                DoseAdjustmentRange::Percent15To20(AdjustmentDirection::Increase),
                "นัดเจาะ INR ซ้ำใน 1 สัปดาห์ (พิจารณา Bridging เฉพาะในผู้ป่วยความเสี่ยงลิ่มเลือดสูงมาก เช่น Mechanical Mitral Valve)",
                "INR ต่ำกว่าเป้าหมายมาก (ห่าง > 0.5, เช่น INR < 1.5): แนะนำเพิ่มขนาดยารายสัปดาห์ 15–20% และนัดติดตาม INR ภายใน 7 วัน",
            )
        };

        let titrated = adjust_warfarin_by_percent_range(
            input.current_weekly_mg,
            adj_range,
            available_strengths_mg,
            constraints,
        )?;
        let disp = calculate_dispensing_tablets(&titrated.recommended_plan, days, 0);

        return Ok(WarfarinInrRecommendation {
            current_inr: inr,
            target_inr_range: (low_target, high_target),
            action,
            recommended_percent_range: titrated.requested_percent_range,
            hold_doses_days: 0,
            vitamin_k_guidance: None,
            recommended_regimen: titrated.recommended_plan,
            actual_percent_change: titrated.actual_percent_change,
            next_inr_recheck_schedule: recheck,
            dispensing_tablets_needed: disp,
            dispensing_days: days,
            clinical_rationale: rationale,
        });
    }

    let (action, adj_range, hold_days, vit_k, recheck, rationale) = if inr < 5.0 {
        if inr <= high_target + 0.5 && input.bleeding_status == WarfarinBleedingStatus::None {
            (
                InrClinicalAction::Decrease5To10Percent,
                DoseAdjustmentRange::Percent5To10(AdjustmentDirection::Decrease),
                0_u8,
                None,
                "นัดเจาะ INR ซ้ำใน 1–2 สัปดาห์",
                "INR สูงกว่าเป้าหมายเล็กน้อย (ไม่เกิน +0.5 และไม่มีเลือดออก): ไม่จำเป็นต้องหยุดยา แนะนำลดขนาดยารายสัปดาห์ 5–10%",
            )
        } else {
            (
                InrClinicalAction::Hold1DoseAndDecrease10To15Percent,
                DoseAdjustmentRange::Percent10To15(AdjustmentDirection::Decrease),
                1_u8,
                None,
                "นัดเจาะ INR ซ้ำใน 3–7 วัน",
                "INR สูงกว่าเป้าหมายปานกลาง (3.6–4.9): แนะนำหยุดยา 1 มื้อ (Hold 1 dose) แล้วลดขนาดยารายสัปดาห์ลง 10–15%",
            )
        }
    } else if inr < 9.0 {
        let vit_k_note = if input.bleeding_status == WarfarinBleedingStatus::MinorBleeding {
            Some("มีเลือดออกเล็กน้อยร่วมกับ INR 5.0–8.9: แนะนำให้ Vitamin K1 1–2.5 mg รับประทาน (หรือ IV ช้าๆ หากดูดซึมไม่ดี) และเจาะ INR ซ้ำใน 24 ชม.")
        } else {
            Some("หากผู้ป่วยไม่มีความเสี่ยงเลือดออกสูง สามารถหยุดยา 1–2 มื้อโดยไม่จำเป็นต้องให้ Vitamin K1 (ตาม ACC/CHEST) หรือพิจารณาให้ Vitamin K1 1–2.5 mg PO หากมีปัจจัยเสี่ยงเลือดออกสูง")
        };
        (
            InrClinicalAction::Hold1To2DosesConsiderVitKAndDecrease15To20Percent,
            DoseAdjustmentRange::Percent15To20(AdjustmentDirection::Decrease),
            2_u8,
            vit_k_note,
            "นัดเจาะ INR ซ้ำใน 24–48 ชม. จนกว่า INR จะลงมาอยู่ในช่วงปลอดภัยก่อนเริ่มขนาดยาใหม่",
            "INR 5.0–8.9: หยุด Warfarin 1–2 มื้อ ติดตาม INR ใน 24–48 ชม. และเมื่อ INR ลดลงให้เริ่มยาใหม่โดยลดขนาดยารายสัปดาห์ลง 15–20%",
        )
    } else {
        (
            InrClinicalAction::HoldGiveOralVitK2_5To5MgAndDecrease20Percent,
            DoseAdjustmentRange::Percent20To25(AdjustmentDirection::Decrease),
            2_u8,
            Some("INR >= 9.0: หยุด Warfarin ทันทีและให้ Vitamin K1 (Phytomenadione) 2.5–5 mg รับประทาน (INR จะเริ่มลดลงใน 24–48 ชม.)"),
            "ต้องเจาะ INR ซ้ำใน 24 ชม. (หากยังไม่ลดลงอาจให้ Vitamin K1 1–2 mg PO ซ้ำได้)",
            "INR >= 9.0 (ไม่มีเลือดออกรุนแรง): หยุดยา + ให้ Oral Vitamin K1 2.5–5 mg + เจาะ INR ใน 24 ชม. เมื่อ INR กลับเข้าช่วงปลอดภัยให้ลดขนาดยารายสัปดาห์ลง 20–25%",
        )
    };

    let titrated = adjust_warfarin_by_percent_range(
        input.current_weekly_mg,
        adj_range,
        available_strengths_mg,
        constraints,
    )?;
    let disp = calculate_dispensing_tablets(&titrated.recommended_plan, days, hold_days);

    Ok(WarfarinInrRecommendation {
        current_inr: inr,
        target_inr_range: (low_target, high_target),
        action,
        recommended_percent_range: titrated.requested_percent_range,
        hold_doses_days: hold_days,
        vitamin_k_guidance: vit_k,
        recommended_regimen: titrated.recommended_plan,
        actual_percent_change: titrated.actual_percent_change,
        next_inr_recheck_schedule: recheck,
        dispensing_tablets_needed: disp,
        dispensing_days: days,
        clinical_rationale: rationale,
    })
}

