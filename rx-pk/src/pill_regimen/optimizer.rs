//! Weekly Pill Regimen Combinatorial Optimizer Engine.

use super::{
    DailyPillSlot, DayOfWeek, PillRegimenError, RegimenConstraints, THAI_WARFARIN_STRENGTHS_MG,
    WeeklyRegimenPlan,
};

// ============================================================================
// 3. OPTIMIZER ENGINE
// ============================================================================

/// กระจายจำนวนวัน `count_a` ของชุดยา `a` และ `7 - count_a` ของชุดยา `b`
/// ให้สม่ำเสมอตลอด 7 วันด้วยอัลกอริทึม Uniform Spacing (ไม่ให้วันโดสสูง/วันหยุดติดกันเป็นกระจุก)
fn distribute_evenly(
    strength_a: f64,
    tablets_a: f64,
    count_a: usize,
    strength_b: f64,
    tablets_b: f64,
) -> [DailyPillSlot; 7] {
    let mut schedule = [DailyPillSlot {
        day: DayOfWeek::Mon,
        strength_mg: strength_a,
        tablets: 0.0,
        dose_mg: 0.0,
    }; 7];

    for (i, &day) in DayOfWeek::ALL.iter().enumerate() {
        let use_a = ((i * count_a) / 7) != (((i + 1) * count_a) / 7);
        let (st, tabs) = if use_a {
            (strength_a, tablets_a)
        } else {
            (strength_b, tablets_b)
        };
        schedule[i] = DailyPillSlot {
            day,
            strength_mg: st,
            tablets: tabs,
            dose_mg: tabs * st,
        };
    }

    schedule
}

/// จัดเรียงตาราง 7 วันโดยให้วันที่กินขนาดยาพิเศษ (จำนวนน้อยกว่า `count_minor`) ไปลงที่สุดสัปดาห์ (เสาร์–อาทิตย์–ศุกร์...)
fn distribute_weekend_preferred(
    strength_major: f64,
    tablets_major: f64,
    strength_minor: f64,
    tablets_minor: f64,
    count_minor: usize,
) -> [DailyPillSlot; 7] {
    const WEEKEND_PRIORITY_INDICES: [usize; 7] = [5, 6, 4, 2, 3, 1, 0];

    let mut is_minor_day = [false; 7];
    for &idx in WEEKEND_PRIORITY_INDICES.iter().take(count_minor.min(7)) {
        is_minor_day[idx] = true;
    }

    let mut schedule = [DailyPillSlot {
        day: DayOfWeek::Mon,
        strength_mg: strength_major,
        tablets: 0.0,
        dose_mg: 0.0,
    }; 7];

    for (i, &day) in DayOfWeek::ALL.iter().enumerate() {
        let (st, tabs) = if is_minor_day[i] {
            (strength_minor, tablets_minor)
        } else {
            (strength_major, tablets_major)
        };
        schedule[i] = DailyPillSlot {
            day,
            strength_mg: st,
            tablets: tabs,
            dose_mg: tabs * st,
        };
    }

    schedule
}

/// ตรวจสอบว่ามีวันเว้นไม่กินยา (0 mg) ติดกัน 2 วันขึ้นไปในรอบสัปดาห์ (รวมรอยต่อ อาทิตย์–จันทร์) หรือไม่
pub(super) fn has_consecutive_skips(schedule: &[DailyPillSlot; 7]) -> bool {
    for i in 0..7 {
        let next = (i + 1) % 7;
        if schedule[i].dose_mg <= 1e-9 && schedule[next].dose_mg <= 1e-9 {
            return true;
        }
    }
    false
}

/// จำแนกว่าจำนวนเม็ด (หน่วยเป็นเสี้ยว: `quarters`) เป็นการหักครึ่งหรือเสี้ยวเม็ด
fn split_type(quarters: u32) -> (bool, bool) {
    match quarters % 4 {
        0 => (false, false),
        2 => (true, false),
        _ => (false, true),
    }
}

/// คำนวณและจัดอันดับตารางกินยารายสัปดาห์ที่ดีที่สุด (เหมาะสำหรับ Warfarin 6–50 mg/week หรือยารายสัปดาห์อื่น)
pub fn optimize_weekly_regimen(
    target_weekly_mg: f64,
    available_strengths_mg: &[f64],
    constraints: &RegimenConstraints,
) -> Result<Vec<WeeklyRegimenPlan>, PillRegimenError> {
    if !target_weekly_mg.is_finite() || target_weekly_mg <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "target_weekly_mg",
            value: target_weekly_mg,
        });
    }
    if available_strengths_mg.is_empty() {
        return Err(PillRegimenError::EmptyTabletStrengths);
    }
    if !constraints.max_tablets_per_day.is_finite() || constraints.max_tablets_per_day <= 0.0 {
        return Err(PillRegimenError::NonPositiveValue {
            field: "max_tablets_per_day",
            value: constraints.max_tablets_per_day,
        });
    }

    for &strength in available_strengths_mg {
        if !strength.is_finite() || strength <= 0.0 {
            return Err(PillRegimenError::NonPositiveValue {
                field: "tablet_strength_mg",
                value: strength,
            });
        }
    }

    let active_strengths: Vec<f64> = match constraints.preferred_strength_mg {
        Some(pref) => {
            if !pref.is_finite() || pref <= 0.0 {
                return Err(PillRegimenError::NonPositiveValue {
                    field: "preferred_strength_mg",
                    value: pref,
                });
            }
            let matched: Vec<f64> = available_strengths_mg
                .iter()
                .copied()
                .filter(|&s| (s - pref).abs() < 1e-6)
                .collect();
            if matched.is_empty() {
                return Err(PillRegimenError::NoFeasibleRegimen { target_weekly_mg });
            }
            matched
        }
        None => available_strengths_mg.to_vec(),
    };

    let step_quarters: u32 = if constraints.allow_quarter_tablets {
        1
    } else if constraints.allow_half_tablets {
        2
    } else {
        4
    };

    let max_quarters = (constraints.max_tablets_per_day * 4.0).floor() as u32;
    let start_quarters = if constraints.allow_skip_days {
        0
    } else {
        step_quarters
    };

    let mut allowed_q: Vec<u32> = Vec::new();
    let mut q = start_quarters;
    while q <= max_quarters {
        allowed_q.push(q);
        q += step_quarters;
    }

    let mut candidates: Vec<WeeklyRegimenPlan> = Vec::new();

    for &strength in &active_strengths {
        for &q1 in &allowed_q {
            if q1 == 0 {
                continue;
            }
            evaluate_pattern(
                strength,
                q1,
                7,
                strength,
                q1,
                target_weekly_mg,
                constraints,
                &mut candidates,
            );
        }

        for (idx1, &q1) in allowed_q.iter().enumerate() {
            for &q2 in &allowed_q[(idx1 + 1)..] {
                for count_q1 in 1..=6 {
                    evaluate_pattern(
                        strength,
                        q1,
                        count_q1,
                        strength,
                        q2,
                        target_weekly_mg,
                        constraints,
                        &mut candidates,
                    );
                }
            }
        }
    }

    if constraints.allow_dual_strength_combination && active_strengths.len() >= 2 {
        for (i, &s1) in active_strengths.iter().enumerate() {
            for &s2 in &active_strengths[(i + 1)..] {
                for &q1 in &allowed_q {
                    if q1 == 0 {
                        continue;
                    }
                    for &q2 in &allowed_q {
                        if q2 == 0 {
                            continue;
                        }
                        for count_s1 in 1..=6 {
                            evaluate_pattern(
                                s1,
                                q1,
                                count_s1,
                                s2,
                                q2,
                                target_weekly_mg,
                                constraints,
                                &mut candidates,
                            );
                        }
                    }
                }
            }
        }
    }

    if candidates.is_empty() {
        return Err(PillRegimenError::NoFeasibleRegimen { target_weekly_mg });
    }

    candidates.sort_by(|a, b| a.penalty_score.total_cmp(&b.penalty_score));
    let limit = constraints.top_n.max(1);
    candidates.truncate(limit);

    Ok(candidates)
}

#[allow(clippy::too_many_arguments)]
fn evaluate_pattern(
    strength_1: f64,
    q1: u32,
    count_1: usize,
    strength_2: f64,
    q2: u32,
    target_weekly_mg: f64,
    constraints: &RegimenConstraints,
    out: &mut Vec<WeeklyRegimenPlan>,
) {
    let count_2 = 7 - count_1;
    let tabs_1 = f64::from(q1) / 4.0;
    let tabs_2 = f64::from(q2) / 4.0;

    let dose_1 = tabs_1 * strength_1;
    let dose_2 = tabs_2 * strength_2;

    let total_tablets = (tabs_1 * count_1 as f64) + (tabs_2 * count_2 as f64);
    let achieved_mg = (dose_1 * count_1 as f64) + (dose_2 * count_2 as f64);
    if achieved_mg <= 0.0 {
        return;
    }

    let dev_pct = ((achieved_mg - target_weekly_mg) / target_weekly_mg) * 100.0;
    if dev_pct.abs() > constraints.max_deviation_percent + 1e-9 {
        return;
    }

    let daily_spread = (dose_2 - dose_1).abs();
    if let Some(max_spread) = constraints.max_daily_dose_spread_mg {
        if daily_spread > max_spread + 1e-9 {
            return;
        }
    }

    let is_uniform_daily = count_1 == 7 || ((strength_1 - strength_2).abs() < 1e-6 && q1 == q2);

    let schedule = if is_uniform_daily || !constraints.prefer_weekend_special_days {
        distribute_evenly(strength_1, tabs_1, count_1, strength_2, tabs_2)
    } else if count_1 <= count_2 {
        distribute_weekend_preferred(strength_2, tabs_2, strength_1, tabs_1, count_1)
    } else {
        distribute_weekend_preferred(strength_1, tabs_1, strength_2, tabs_2, count_2)
    };

    if constraints.forbid_consecutive_skip_days && has_consecutive_skips(&schedule) {
        return;
    }

    let (is_half_1, is_qtr_1) = split_type(q1);
    let (is_half_2, is_qtr_2) = split_type(q2);

    let half_days =
        (if is_half_1 { count_1 } else { 0 } + if is_half_2 { count_2 } else { 0 }) as u8;
    let qtr_days =
        (if is_qtr_1 { count_1 } else { 0 } + if is_qtr_2 { count_2 } else { 0 }) as u8;
    let skip_days = (if q1 == 0 { count_1 } else { 0 } + if q2 == 0 { count_2 } else { 0 }) as u8;

    let is_dual_strength = (strength_1 - strength_2).abs() > 1e-6 && !is_uniform_daily;

    let penalty = (dev_pct.abs() * 20.0)
        + (f64::from(qtr_days) * 15.0)
        + (if is_dual_strength { 12.0 } else { 0.0 })
        + (f64::from(skip_days) * 8.0)
        + (f64::from(half_days) * 1.5)
        + (daily_spread * 1.2)
        + (if is_uniform_daily { 0.0 } else { 1.0 })
        + (total_tablets * 0.05);

    let (primary_st, secondary_st) = if !is_dual_strength {
        (strength_1, None)
    } else if count_1 >= count_2 {
        (strength_1, Some(strength_2))
    } else {
        (strength_2, Some(strength_1))
    };

    out.push(WeeklyRegimenPlan {
        tablet_strength_mg: primary_st,
        secondary_strength_mg: secondary_st,
        schedule,
        achieved_weekly_mg: achieved_mg,
        target_weekly_mg,
        deviation_percent: dev_pct,
        half_split_days: half_days,
        quarter_split_days: qtr_days,
        skip_days,
        daily_dose_spread_mg: daily_spread,
        total_tablets_per_week: total_tablets,
        penalty_score: penalty,
    });
}

/// ฟังก์ชันทางลัดสำหรับคำนวณตาราง Warfarin ตามความแรงมาตรฐานประเทศไทย (`2, 3, 5 mg`)
pub fn optimize_thai_warfarin_weekly(
    target_weekly_mg: f64,
    constraints: &RegimenConstraints,
) -> Result<Vec<WeeklyRegimenPlan>, PillRegimenError> {
    optimize_weekly_regimen(target_weekly_mg, &THAI_WARFARIN_STRENGTHS_MG, constraints)
}

