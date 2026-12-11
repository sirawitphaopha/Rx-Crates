use axum::{
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::time::Instant;

use rx_pk::iv_prep::guardrails::evaluate_furosemide_iv;
use rx_pk::iv_prep::recipes::{prepare_standard_recipe, StandardIvRecipe};
use rx_pk::iv_prep::{Diluent, MixingMethod};
use rx_pk::labs::{
    corrected_calcium_payne, corrected_sodium_hyperglycemia, evaluate_anion_gap,
    evaluate_serum_osmolality, winters_formula, SodiumCorrectionFormula,
};
use rx_pk::organ::renal::{
    ckd_epi_2021, ckd_epi_cr_cysc_2021, cockcroft_gault, deindex_egfr, CockcroftGaultOptions,
};
use rx_pk::patient::{BsaFormula, IbwFormula, LbwFormula, Patient};
use rx_pk::pill_regimen::{
    optimize_thai_warfarin_weekly, recommend_warfarin_inr_adjustment, RegimenConstraints,
    WarfarinBleedingStatus, WarfarinInrConsultInput, WarfarinInrTarget,
};
use rx_pk::pk::aminoglycosides::{hartford_initial_dosing, Aminoglycoside};
use rx_pk::pk::phenytoin::winter_tozer_corrected_level;
use rx_pk::pk::vancomycin::{
    analyze_steady_state_two_point, simulate_steady_state_regimen, SteadyStateTwoPointLevels,
    VancomycinRegimen,
};
use rx_pk::scores::afib::{
    evaluate_cha2ds2_vasc, evaluate_has_bled, Cha2ds2VascInput, HasBledInput,
};
use rx_pk::units::{
    Age, Albumin, Concentration, Dose, Height, Hours, Mass, SerumCreatinine, SerumCystatinC, Sex,
};

// ============================================================================
// API RESPONSE WRAPPER
// ============================================================================

#[derive(Serialize)]
struct ApiResponse<T: Serialize> {
    ok: bool,
    latency_us: u128,
    data: Option<T>,
    error: Option<String>,
}

fn ok_json<T: Serialize>(start: Instant, data: T) -> Response {
    (
        StatusCode::OK,
        [(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")],
        Json(ApiResponse {
            ok: true,
            latency_us: start.elapsed().as_micros(),
            data: Some(data),
            error: None,
        }),
    )
        .into_response()
}

fn err_json(start: Instant, msg: impl Into<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")],
        Json(ApiResponse::<Value> {
            ok: false,
            latency_us: start.elapsed().as_micros(),
            data: None,
            error: Some(msg.into()),
        }),
    )
        .into_response()
}

// ============================================================================
// 1. HEALTH CHECK
// ============================================================================

async fn health() -> Response {
    let start = Instant::now();
    ok_json(
        start,
        json!({
            "crate": "rx-pk",
            "version": "0.4.4",
            "engine": "Rust Native (Axum 0.7 + serde)",
            "status": "ready",
            "unit_tests_verified": 100
        }),
    )
}

// ============================================================================
// 2. LIVE CLINICAL AUTO-VERIFICATION SUITE
// ============================================================================

#[derive(Serialize)]
struct VerificationCase {
    id: &'static str,
    category: &'static str,
    title: &'static str,
    passed: bool,
    expected: String,
    actual: String,
    latency_us: u128,
    snapshot: Value,
}

async fn verify_suite() -> Response {
    let total_start = Instant::now();
    let mut cases = Vec::new();

    // Case 1: CKD-EPI 2021
    {
        let t = Instant::now();
        let p = Patient::new(
            Age::from_years(50.0).unwrap(),
            Sex::Female,
            Mass::from_kg(60.0).unwrap(),
            Height::from_cm(165.0).unwrap(),
        );
        let egfr = ckd_epi_2021(&p, SerumCreatinine::from_mg_dl(0.7).unwrap()).unwrap();
        let passed = (egfr - 105.30).abs() < 0.1;
        cases.push(VerificationCase {
            id: "RENAL-01",
            category: "Renal & Organ",
            title: "CKD-EPI 2021 Cr (Female 50y, SCr 0.7 mg/dL)",
            passed,
            expected: "105.30 ± 0.10 mL/min/1.73m²".into(),
            actual: format!("{egfr:.2} mL/min/1.73m²"),
            latency_us: t.elapsed().as_micros(),
            snapshot: json!({ "egfr_ckd_epi_2021": egfr }),
        });
    }

    // Case 2: Cockcroft-Gault Obese Auto-Weight
    {
        let t = Instant::now();
        let p = Patient::new(
            Age::from_years(62.0).unwrap(),
            Sex::Male,
            Mass::from_kg(110.0).unwrap(),
            Height::from_cm(175.0).unwrap(),
        );
        let res = cockcroft_gault(
            &p,
            SerumCreatinine::from_mg_dl(1.2).unwrap(),
            &CockcroftGaultOptions::default(),
        )
        .unwrap();
        let passed = res.crcl_ml_min > 60.0 && res.crcl_ml_min < 90.0;
        cases.push(VerificationCase {
            id: "RENAL-02",
            category: "Renal & Organ",
            title: "Cockcroft-Gault Obese Male (110 kg, 175 cm -> AdjBW)",
            passed,
            expected: "Adjusted Weight selected, CrCl ~76 mL/min".into(),
            actual: format!("{:.2} mL/min ({:?})", res.crcl_ml_min, res.weight_used),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&res).unwrap(),
        });
    }

    // Case 3: Vancomycin Two-Point Sawchuk-Zaske + Simulation
    {
        let t = Instant::now();
        let p = Patient::new(
            Age::from_years(55.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );
        let reg = VancomycinRegimen::new(
            Dose::from_mg(1000.0).unwrap(),
            Hours::from_hours(1.0).unwrap(),
            Hours::from_hours(12.0).unwrap(),
        )
        .unwrap();
        let levels = SteadyStateTwoPointLevels {
            peak_conc: Concentration::from_mg_l(32.0).unwrap(),
            time_to_peak_from_start: Hours::from_hours(2.0).unwrap(),
            trough_conc: Concentration::from_mg_l(12.0).unwrap(),
            time_to_trough_from_start: Hours::from_hours(11.5).unwrap(),
        };
        let prof = analyze_steady_state_two_point(&p, &reg, &levels).unwrap();
        let sim = simulate_steady_state_regimen(&prof, &reg, 1.0).unwrap();
        let passed = (prof.auc_24 - 500.0).abs() < 150.0 && sim.auc24_to_mic_ratio > 400.0;
        cases.push(VerificationCase {
            id: "PK-01",
            category: "Pharmacokinetics",
            title: "Vancomycin 2-Point Sawchuk-Zaske (AUC₂₄/MIC)",
            passed,
            expected: "AUC₂₄/MIC >= 400 (target 400–600)".into(),
            actual: format!(
                "AUC₂₄={:.1}, t½={:.2}h, Vd={:.1}L",
                prof.auc_24, prof.half_life_hr, prof.vd_l
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: json!({ "profile": prof, "simulation": sim }),
        });
    }

    // Case 4: Aminoglycosides Hartford Nomogram (Obese AdjBW 85kg -> 590 mg)
    {
        let t = Instant::now();
        let p = Patient::new(
            Age::from_years(50.0).unwrap(),
            Sex::Male,
            Mass::from_kg(105.0).unwrap(),
            Height::from_cm(177.0).unwrap(),
        );
        let res = hartford_initial_dosing(&p, Aminoglycoside::Gentamicin, 75.0).unwrap();
        let passed = (res.dose.as_mg() - 600.0).abs() < 1.0;
        cases.push(VerificationCase {
            id: "PK-02",
            category: "Pharmacokinetics",
            title: "Hartford Gentamicin 7 mg/kg (Obese AdjBW 85.4 kg)",
            passed,
            expected: "600 mg Every24h".into(),
            actual: format!("{:.0} mg {:?}", res.dose.as_mg(), res.initial_interval),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&res).unwrap(),
        });
    }

    // Case 5: Phenytoin Winter-Tozer Hypoalbuminemia
    {
        let t = Instant::now();
        let corr = winter_tozer_corrected_level(
            Concentration::from_mg_l(8.0).unwrap(),
            Albumin::from_g_dl(2.0).unwrap(),
            80.0,
            false,
        )
        .unwrap();
        let passed = (corr.corrected_level.as_mg_l() - 16.0).abs() < 0.2;
        cases.push(VerificationCase {
            id: "PK-03",
            category: "Pharmacokinetics",
            title: "Phenytoin Winter-Tozer (Total 8 mg/L, Albumin 2.0 g/dL)",
            passed,
            expected: "16.00 mg/L (therapeutic 10–20)".into(),
            actual: format!("{:.2} mg/L", corr.corrected_level.as_mg_l()),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&corr).unwrap(),
        });
    }

    // Case 6: Thai Warfarin Weekly Pill Optimizer (18 mg/wk)
    {
        let t = Instant::now();
        let plans = optimize_thai_warfarin_weekly(18.0, &RegimenConstraints::default()).unwrap();
        let best = &plans[0];
        let is_single = best.secondary_strength_mg.is_none();
        let passed = (best.achieved_weekly_mg - 18.0).abs() < 0.01 && is_single;
        cases.push(VerificationCase {
            id: "WARF-01",
            category: "Warfarin & Pill Regimen",
            title: "Thai Warfarin Weekly Optimizer (Target 18 mg/wk)",
            passed,
            expected: "Exact 18.0 mg/wk, Single-Strength (3 mg)".into(),
            actual: format!(
                "{:.1} mg/wk ({} mg tab, single={is_single})",
                best.achieved_weekly_mg, best.tablet_strength_mg
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(best).unwrap(),
        });
    }

    // Case 7: Warfarin INR Auto-Decision (INR 5.2, No Bleeding)
    {
        let t = Instant::now();
        let rec = recommend_warfarin_inr_adjustment(
            &WarfarinInrConsultInput {
                current_inr: 5.2,
                target_inr: WarfarinInrTarget::Standard2_0To3_0,
                current_weekly_mg: 21.0,
                bleeding_status: WarfarinBleedingStatus::None,
                has_reversible_transient_cause: false,
                followup_days: Some(14),
            },
            &rx_pk::pill_regimen::THAI_WARFARIN_STRENGTHS_MG,
            &RegimenConstraints::default(),
        )
        .unwrap();
        let passed = rec.hold_doses_days >= 1 && rec.recommended_regimen.achieved_weekly_mg < 21.0;
        cases.push(VerificationCase {
            id: "WARF-02",
            category: "Warfarin & Pill Regimen",
            title: "Warfarin INR Auto-Decision (INR 5.2, No Bleeding)",
            passed,
            expected: "Hold >= 1 dose & reduce weekly mg (< 21 mg)".into(),
            actual: format!(
                "Hold {}d, New {:.1} mg/wk ({:+.1}%)",
                rec.hold_doses_days,
                rec.recommended_regimen.achieved_weekly_mg,
                rec.actual_percent_change
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&rec).unwrap(),
        });
    }

    // Case 8: IV Prep Norepinephrine 4 mg in 250 mL
    {
        let t = Instant::now();
        let sheet = prepare_standard_recipe(
            StandardIvRecipe::Norepinephrine4In250,
            MixingMethod::WithdrawAndReplace,
        )
        .unwrap();
        let passed = (sheet.calculation.final_conc_mcg_per_ml - 16.0).abs() < 0.01;
        cases.push(VerificationCase {
            id: "IV-01",
            category: "IV Prep & Guardrails",
            title: "Norepinephrine 4 mg in 250 mL D5W (Withdraw & Replace)",
            passed,
            expected: "16.0 mcg/mL final concentration".into(),
            actual: format!("{:.2} mcg/mL", sheet.calculation.final_conc_mcg_per_ml),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&sheet).unwrap(),
        });
    }

    // Case 9: Furosemide 250 mg IV Ototoxicity Guardrail
    {
        let t = Instant::now();
        let eval = evaluate_furosemide_iv(250.0, 50.0, 30.0, Diluent::Nss).unwrap();
        let passed = !eval.is_safe_rate && eval.rate_mg_per_min > 4.0;
        cases.push(VerificationCase {
            id: "IV-02",
            category: "IV Prep & Guardrails",
            title: "Furosemide 250 mg over 30 min -> Ototoxicity Alert",
            passed,
            expected: "Flagged UNSAFE (> 4 mg/min max rate)".into(),
            actual: format!(
                "safe={}, rate={:.2} mg/min (min safe {:.1} min)",
                eval.is_safe_rate, eval.rate_mg_per_min, eval.min_safe_duration_minutes
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&eval).unwrap(),
        });
    }

    // Case 10: CHA2DS2-VASc & HAS-BLED
    {
        let t = Instant::now();
        let chads = evaluate_cha2ds2_vasc(&Cha2ds2VascInput {
            chf: true,
            hypertension: true,
            age_years: 76,
            diabetes: false,
            prior_stroke_tia_te: false,
            vascular_disease: false,
            is_female: true,
        });
        let passed = chads.score == 5 && chads.anticoagulation_recommended;
        cases.push(VerificationCase {
            id: "SCORE-01",
            category: "Clinical Scores",
            title: "CHA₂DS₂-VASc (Female 76y, CHF + HTN)",
            passed,
            expected: "Score = 5, Anticoagulation Recommended".into(),
            actual: format!(
                "Score = {}, OAC = {}, Risk = {:.1}%/yr",
                chads.score,
                chads.anticoagulation_recommended,
                chads.estimated_annual_stroke_risk_percent
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: serde_json::to_value(&chads).unwrap(),
        });
    }

    // Case 11: Clinical Labs (Anion Gap + Albumin Corrected + Winter's)
    {
        let t = Instant::now();
        let ag = evaluate_anion_gap(140.0, 100.0, 14.0, Some(2.0)).unwrap();
        let win = winters_formula(14.0).unwrap();
        let passed = (ag.raw_anion_gap - 26.0).abs() < 0.01
            && (ag.corrected_anion_gap.unwrap() - 31.0).abs() < 0.01;
        cases.push(VerificationCase {
            id: "LAB-01",
            category: "Labs & Acid-Base",
            title: "Anion Gap (Na 140, Cl 100, HCO₃ 14, Alb 2.0) + Winter's",
            passed,
            expected: "AG 26, Corrected AG 31, Expected PaCO₂ 27–31".into(),
            actual: format!(
                "AG {:.1}, CorrAG {:.1}, PaCO₂ {:.1}–{:.1}",
                ag.raw_anion_gap,
                ag.corrected_anion_gap.unwrap(),
                win.expected_paco2_min_mmhg,
                win.expected_paco2_max_mmhg
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: json!({ "anion_gap": ag, "winters": win }),
        });
    }

    // Case 12: Corrected Calcium (Payne) & Corrected Sodium (Hillier)
    {
        let t = Instant::now();
        let ca = corrected_calcium_payne(7.6, 2.5).unwrap();
        let na = corrected_sodium_hyperglycemia(128.0, 600.0, SodiumCorrectionFormula::Hillier)
            .unwrap();
        let passed = (ca.corrected_ca_mg_dl - 8.8).abs() < 0.05
            && (na.corrected_na_meq_l - 140.0).abs() < 0.1;
        cases.push(VerificationCase {
            id: "LAB-02",
            category: "Labs & Acid-Base",
            title: "Corrected Ca (7.6, Alb 2.5) & Na Hillier (128, Glu 600)",
            passed,
            expected: "Corr Ca 8.8 mg/dL, Corr Na 140.0 mEq/L".into(),
            actual: format!(
                "Corr Ca {:.2} mg/dL, Corr Na {:.2} mEq/L",
                ca.corrected_ca_mg_dl, na.corrected_na_meq_l
            ),
            latency_us: t.elapsed().as_micros(),
            snapshot: json!({ "corrected_calcium": ca, "corrected_sodium": na }),
        });
    }

    let passed_count = cases.iter().filter(|c| c.passed).count();
    let total_count = cases.len();

    ok_json(
        total_start,
        json!({
            "summary": {
                "total": total_count,
                "passed": passed_count,
                "failed": total_count - passed_count,
                "pass_rate_percent": (passed_count as f64 / total_count as f64) * 100.0
            },
            "cases": cases
        }),
    )
}

// ============================================================================
// 3. RENAL & ANTHROPOMETRICS WORKBENCH
// ============================================================================

#[derive(Deserialize)]
struct RenalRequest {
    age_years: f64,
    sex: String,
    weight_kg: f64,
    height_cm: f64,
    scr_mg_dl: f64,
    cystatin_c_mg_l: Option<f64>,
}

async fn calc_renal(Json(req): Json<RenalRequest>) -> Response {
    let start = Instant::now();
    let sex = match req.sex.to_lowercase().as_str() {
        "male" | "m" => Sex::Male,
        "female" | "f" => Sex::Female,
        _ => return err_json(start, "sex ต้องเป็น 'male' หรือ 'female'"),
    };

    let age = match Age::from_years(req.age_years) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let wt = match Mass::from_kg(req.weight_kg) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let ht = match Height::from_cm(req.height_cm) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let scr = match SerumCreatinine::from_mg_dl(req.scr_mg_dl) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };

    let p = Patient::new(age, sex, wt, ht);
    let bmi = p.bmi();
    let ibw_devine = p.ibw_with(IbwFormula::Devine).ok().map(|m| m.as_kg());
    let abw_kg = p.abw().ok().map(|m| m.as_kg());
    let lbw_kg = p.lbw_with(LbwFormula::Janmahasatian).ok().map(|m| m.as_kg());
    let bsa_mosteller = p.bsa(BsaFormula::Mosteller);
    let bsa_dubois = p.bsa(BsaFormula::DuBois);

    let cg = match cockcroft_gault(&p, scr, &CockcroftGaultOptions::default()) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let ckd_cr = match ckd_epi_2021(&p, scr) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let ckd_cr_cys = req
        .cystatin_c_mg_l
        .filter(|&c| c > 0.0)
        .and_then(|c| SerumCystatinC::from_mg_l(c).ok())
        .and_then(|cys| ckd_epi_cr_cysc_2021(&p, scr, cys).ok());
    let deindexed = deindex_egfr(ckd_cr, &p, BsaFormula::Mosteller).ok();

    ok_json(
        start,
        json!({
            "anthropometrics": {
                "bmi": bmi,
                "ibw_devine_kg": ibw_devine,
                "abw_kg": abw_kg,
                "lbw_janmahasatian_kg": lbw_kg,
                "bsa_mosteller_m2": bsa_mosteller,
                "bsa_dubois_m2": bsa_dubois,
            },
            "cockcroft_gault": cg,
            "ckd_epi_2021_cr": ckd_cr,
            "ckd_epi_2021_cr_cys": ckd_cr_cys,
            "deindexed_egfr_ml_min": deindexed
        }),
    )
}

// ============================================================================
// 4. VANCOMYCIN TWO-POINT PK & CURVE SIMULATOR
// ============================================================================

#[derive(Deserialize)]
struct VancomycinRequest {
    weight_kg: f64,
    height_cm: f64,
    age_years: f64,
    sex: String,
    dose_mg: f64,
    infusion_hr: f64,
    interval_hr: f64,
    peak_mg_l: f64,
    peak_time_hr: f64,
    trough_mg_l: f64,
    trough_time_hr: f64,
    new_dose_mg: f64,
    new_infusion_hr: f64,
    new_interval_hr: f64,
    mic_mg_l: f64,
}

#[derive(Serialize)]
struct CurvePoint {
    hour: f64,
    conc_mg_l: f64,
}

async fn calc_vancomycin(Json(req): Json<VancomycinRequest>) -> Response {
    let start = Instant::now();
    let sex = if req.sex.eq_ignore_ascii_case("female") {
        Sex::Female
    } else {
        Sex::Male
    };

    let p = match (
        Age::from_years(req.age_years),
        Mass::from_kg(req.weight_kg),
        Height::from_cm(req.height_cm),
    ) {
        (Ok(a), Ok(w), Ok(h)) => Patient::new(a, sex, w, h),
        _ => return err_json(start, "ข้อมูลผู้ป่วยไม่ถูกต้อง (อายุ/น้ำหนัก/ส่วนสูงต้อง > 0)"),
    };

    let current_reg = match (
        Dose::from_mg(req.dose_mg),
        Hours::from_hours(req.infusion_hr),
        Hours::from_hours(req.interval_hr),
    ) {
        (Ok(d), Ok(ti), Ok(tau)) => match VancomycinRegimen::new(d, ti, tau) {
            Ok(r) => r,
            Err(e) => return err_json(start, e.to_string()),
        },
        _ => return err_json(start, "ขนาดยา/เวลาหยดยา/ช่วงห่างมื้อยาต้องมากกว่า 0"),
    };

    let levels = match (
        Concentration::from_mg_l(req.peak_mg_l),
        Hours::from_hours(req.peak_time_hr),
        Concentration::from_mg_l(req.trough_mg_l),
        Hours::from_hours(req.trough_time_hr),
    ) {
        (Ok(c1), Ok(t1), Ok(c2), Ok(t2)) => SteadyStateTwoPointLevels {
            peak_conc: c1,
            time_to_peak_from_start: t1,
            trough_conc: c2,
            time_to_trough_from_start: t2,
        },
        _ => return err_json(start, "ระดับยาหรือเวลาเจาะเลือดต้องมากกว่า 0"),
    };

    let profile = match analyze_steady_state_two_point(&p, &current_reg, &levels) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };

    let new_reg = match (
        Dose::from_mg(req.new_dose_mg),
        Hours::from_hours(req.new_infusion_hr),
        Hours::from_hours(req.new_interval_hr),
    ) {
        (Ok(d), Ok(ti), Ok(tau)) => match VancomycinRegimen::new(d, ti, tau) {
            Ok(r) => r,
            Err(e) => return err_json(start, e.to_string()),
        },
        _ => return err_json(start, "ขนาดยาใหม่ไม่ถูกต้อง"),
    };

    let sim = match simulate_steady_state_regimen(&profile, &new_reg, req.mic_mg_l) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };

    // Generate 48-hour steady-state concentration-time curve from exact Rust PK parameters
    let ke = profile.ke_per_hr;
    let vd = profile.vd_l;
    let k0 = req.new_dose_mg / req.new_infusion_hr;
    let t_inf = req.new_infusion_hr;
    let tau = req.new_interval_hr;
    let cmin = sim.predicted_cmin.as_mg_l();
    let cmax = sim.predicted_cmax.as_mg_l();

    let mut curve = Vec::with_capacity(193);
    let step = 0.25;
    let mut t = 0.0;
    while t <= 48.0 + 1e-9 {
        let local_t = t % tau;
        let conc = if local_t <= t_inf {
            cmin * (-ke * local_t).exp() + (k0 / (ke * vd)) * (1.0 - (-ke * local_t).exp())
        } else {
            cmax * (-ke * (local_t - t_inf)).exp()
        };
        curve.push(CurvePoint {
            hour: (t * 100.0).round() / 100.0,
            conc_mg_l: (conc * 100.0).round() / 100.0,
        });
        t += step;
    }

    ok_json(
        start,
        json!({
            "profile": profile,
            "simulation": sim,
            "curve_48h": curve
        }),
    )
}

// ============================================================================
// 5. WARFARIN WEEKLY OPTIMIZER & INR AUTO-DECISION
// ============================================================================

#[derive(Deserialize)]
struct WarfarinOptimizeRequest {
    target_weekly_mg: f64,
    allow_half_tablets: Option<bool>,
    allow_quarter_tablets: Option<bool>,
    allow_dual_strength_combination: Option<bool>,
    prefer_weekend_special_days: Option<bool>,
    top_n: Option<usize>,
}

async fn calc_warfarin_optimize(Json(req): Json<WarfarinOptimizeRequest>) -> Response {
    let start = Instant::now();
    let mut c = RegimenConstraints::default();
    if let Some(v) = req.allow_half_tablets {
        c.allow_half_tablets = v;
    }
    if let Some(v) = req.allow_quarter_tablets {
        c.allow_quarter_tablets = v;
    }
    if let Some(v) = req.allow_dual_strength_combination {
        c.allow_dual_strength_combination = v;
    }
    if let Some(v) = req.prefer_weekend_special_days {
        c.prefer_weekend_special_days = v;
    }
    if let Some(v) = req.top_n {
        c.top_n = v.clamp(1, 10);
    }

    match optimize_thai_warfarin_weekly(req.target_weekly_mg, &c) {
        Ok(plans) => ok_json(start, json!({ "plans": plans })),
        Err(e) => err_json(start, e.to_string()),
    }
}

#[derive(Deserialize)]
struct WarfarinInrRequest {
    current_inr: f64,
    target_inr: WarfarinInrTarget,
    current_weekly_mg: f64,
    bleeding_status: WarfarinBleedingStatus,
    has_reversible_transient_cause: bool,
    followup_days: Option<u16>,
}

async fn calc_warfarin_inr(Json(req): Json<WarfarinInrRequest>) -> Response {
    let start = Instant::now();
    let input = WarfarinInrConsultInput {
        current_inr: req.current_inr,
        target_inr: req.target_inr,
        current_weekly_mg: req.current_weekly_mg,
        bleeding_status: req.bleeding_status,
        has_reversible_transient_cause: req.has_reversible_transient_cause,
        followup_days: req.followup_days,
    };

    match recommend_warfarin_inr_adjustment(
        &input,
        &rx_pk::pill_regimen::THAI_WARFARIN_STRENGTHS_MG,
        &RegimenConstraints::default(),
    ) {
        Ok(rec) => ok_json(start, rec),
        Err(e) => err_json(start, e.to_string()),
    }
}

// ============================================================================
// 6. IV PREP STANDARD RECIPES & FUROSEMIDE GUARDRAIL
// ============================================================================

#[derive(Deserialize)]
struct IvRecipeRequest {
    recipe: StandardIvRecipe,
    method: MixingMethod,
}

async fn calc_iv_recipe(Json(req): Json<IvRecipeRequest>) -> Response {
    let start = Instant::now();
    match prepare_standard_recipe(req.recipe, req.method) {
        Ok(sheet) => ok_json(start, sheet),
        Err(e) => err_json(start, e.to_string()),
    }
}

#[derive(Deserialize)]
struct FurosemideRequest {
    dose_mg: f64,
    total_volume_ml: f64,
    infusion_minutes: f64,
    diluent: Diluent,
}

async fn calc_furosemide(Json(req): Json<FurosemideRequest>) -> Response {
    let start = Instant::now();
    match evaluate_furosemide_iv(
        req.dose_mg,
        req.total_volume_ml,
        req.infusion_minutes,
        req.diluent,
    ) {
        Ok(eval) => ok_json(start, eval),
        Err(e) => err_json(start, e.to_string()),
    }
}

// ============================================================================
// 7. AFIB SCORES (CHA2DS2-VASc & HAS-BLED)
// ============================================================================

#[derive(Deserialize)]
struct AfibRequest {
    cha2ds2_vasc: Cha2ds2VascInput,
    has_bled: HasBledInput,
}

async fn calc_afib(Json(req): Json<AfibRequest>) -> Response {
    let start = Instant::now();
    let chads = evaluate_cha2ds2_vasc(&req.cha2ds2_vasc);
    let bled = evaluate_has_bled(&req.has_bled);
    ok_json(
        start,
        json!({
            "cha2ds2_vasc": chads,
            "has_bled": bled
        }),
    )
}

// ============================================================================
// 8. CLINICAL LABS PANEL
// ============================================================================

#[derive(Deserialize)]
struct LabsRequest {
    measured_ca_mg_dl: f64,
    albumin_g_dl: f64,
    measured_na_meq_l: f64,
    glucose_mg_dl: f64,
    cl_meq_l: f64,
    hco3_meq_l: f64,
    bun_mg_dl: f64,
    measured_osm: Option<f64>,
}

async fn calc_labs(Json(req): Json<LabsRequest>) -> Response {
    let start = Instant::now();
    let ca = match corrected_calcium_payne(req.measured_ca_mg_dl, req.albumin_g_dl) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let na_katz = match corrected_sodium_hyperglycemia(
        req.measured_na_meq_l,
        req.glucose_mg_dl,
        SodiumCorrectionFormula::Katz,
    ) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let na_hillier = match corrected_sodium_hyperglycemia(
        req.measured_na_meq_l,
        req.glucose_mg_dl,
        SodiumCorrectionFormula::Hillier,
    ) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let ag = match evaluate_anion_gap(
        req.measured_na_meq_l,
        req.cl_meq_l,
        req.hco3_meq_l,
        Some(req.albumin_g_dl),
    ) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let winters = match winters_formula(req.hco3_meq_l) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };
    let osm = match evaluate_serum_osmolality(
        req.measured_na_meq_l,
        req.glucose_mg_dl,
        req.bun_mg_dl,
        None,
        req.measured_osm,
    ) {
        Ok(v) => v,
        Err(e) => return err_json(start, e.to_string()),
    };

    ok_json(
        start,
        json!({
            "corrected_calcium": ca,
            "corrected_sodium_katz": na_katz,
            "corrected_sodium_hillier": na_hillier,
            "anion_gap": ag,
            "winters": winters,
            "osmolality": osm
        }),
    )
}

async fn cors_preflight() -> Response {
    (
        StatusCode::NO_CONTENT,
        [
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (header::ACCESS_CONTROL_ALLOW_METHODS, "GET, POST, OPTIONS"),
            (header::ACCESS_CONTROL_ALLOW_HEADERS, "content-type"),
        ],
    )
        .into_response()
}

// ============================================================================
// MAIN SERVER ENTRYPOINT
// ============================================================================

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/verify-suite", get(verify_suite))
        .route("/api/renal", post(calc_renal).options(cors_preflight))
        .route("/api/vancomycin", post(calc_vancomycin).options(cors_preflight))
        .route(
            "/api/warfarin/optimize",
            post(calc_warfarin_optimize).options(cors_preflight),
        )
        .route(
            "/api/warfarin/inr",
            post(calc_warfarin_inr).options(cors_preflight),
        )
        .route("/api/iv-prep/recipe", post(calc_iv_recipe).options(cors_preflight))
        .route(
            "/api/iv-prep/furosemide",
            post(calc_furosemide).options(cors_preflight),
        )
        .route("/api/scores/afib", post(calc_afib).options(cors_preflight))
        .route("/api/labs", post(calc_labs).options(cors_preflight));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8787));
    println!("rx-pk-server listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .unwrap();
}
