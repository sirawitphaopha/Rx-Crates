//! # rx-pk: Clinical Pharmacokinetics, Renal Dosing & IV Infusion Library
//!
//! โมดูลฐานรากสำหรับการคำนวณทางเภสัชกรรมคลินิกแบบ Type-Safe (`v0.4.4`):
//! - `error`: จัดการข้อผิดพลาดจากการตรวจสอบค่าทางสรีรวิทยาและเภสัชจลนศาสตร์
//! - `units`: Newtype Pattern ล็อกหน่วยวัดตั้งแต่ตอน Compile + ระบบแปลงหน่วยทางยาครบวงจร 5 กลุ่ม (`units::convert`)
//! - `patient`: คำนวณ BMI, IBW (Devine/Robinson/Miller/Hamwi/Traub), ABW, LBW (Janmahasatian/Boer/James) และ BSA 5 สูตรแบบเลือกได้
//! - `organ::renal`: คลังสูตรอัตราการกรองไต (Cockcroft-Gault, CKD-EPI 2021 Cr / 2012 CysC / 2021 Cr-CysC, Bedside Schwartz, MDRD, Salazar-Corcoran, Jelliffe) และแปลง eGFR สัมบูรณ์ (mL/min)
//! - `organ::hepatic`: ประเมินการทำงานของตับด้วย Child-Pugh Score & Class (A, B, C)
//! - `pk`: Vancomycin (Sawchuk-Zaske / AUC24), Aminoglycosides (Hartford), Phenytoin (Winter-Tozer / Michaelis-Menten), Digoxin
//! - `dosing`: แปลงขนาดยาน้ำเป็น mL, ปัดปริมาตรเป็นตัวเลขกลมๆ และคำนวณยาพาราเซตามอลแบบเช็กความปลอดภัย
//! - `infusion`: ระบบคำนวณ IV Infusion Rate แบบสองทิศทาง, Gravity Drip, ยา High-Alert และ Fluid/Compounding
//! - โมดูลเสริมตาม Feature Gates (`v0.2`–`v0.4.4`): `equivalency`, `bio_units`, `labs`, `specialty`,
//!   `pill_regimen`, `pgx`, `tb`, `iv_prep`, `pk_extended`, `emergency`, `nutrition_burn`, `scores`,
//!   `oncology`, `clinical_ext`, `tdm_specialty`, `had_ext`

// ============================================================================
// 0. EXTERNAL FEATURE-GATED MODULES (v0.2.0 – v0.4.4)
// ============================================================================
#[cfg(feature = "equivalency")]
pub mod equivalency;

#[cfg(feature = "bio_units")]
pub mod bio_units;

#[cfg(feature = "labs")]
pub mod labs;

#[cfg(feature = "specialty")]
pub mod specialty;

#[cfg(feature = "pill_regimen")]
pub mod pill_regimen;

#[cfg(feature = "pgx")]
pub mod pgx;

#[cfg(feature = "tb")]
pub mod tb;

#[cfg(feature = "iv_prep")]
pub mod iv_prep;

#[cfg(feature = "pk_extended")]
pub mod pk_extended;

#[cfg(feature = "emergency")]
pub mod emergency;

#[cfg(feature = "nutrition_burn")]
pub mod nutrition_burn;

#[cfg(feature = "scores")]
pub mod scores;

#[cfg(feature = "oncology")]
pub mod oncology;

#[cfg(feature = "clinical_ext")]
pub mod clinical_ext;

#[cfg(feature = "tdm_specialty")]
pub mod tdm_specialty;

#[cfg(feature = "had_ext")]
pub mod had_ext;

// ============================================================================
// 1. MODULE: ERROR HANDLING
// ============================================================================
pub mod error;

// ============================================================================
// 2. MODULE: TYPE-SAFE CLINICAL UNITS & COMPREHENSIVE PHARMACY CONVERTERS
// ============================================================================
pub mod units;

// ============================================================================
// 3. MODULE: PATIENT & ANTHROPOMETRICS (BMI, IBW, ABW, LBW, BSA)
// ============================================================================
pub mod patient;

// ============================================================================
// 4. MODULE: ORGAN FUNCTION (RENAL & HEPATIC)
// ============================================================================
pub mod organ;

// ============================================================================
// 5. MODULE: PHARMACOKINETICS & TDM (VANCO, AMINOGLYCOSIDES, PHENYTOIN, DIGOXIN)
// ============================================================================
pub mod pk;

// ============================================================================
// 6. MODULE: LIQUID DOSING, PRACTICAL VOLUME ROUNDING & PARACETAMOL
// ============================================================================
pub mod dosing;

// ============================================================================
// 7. MODULE: IV INFUSION RATE ENGINE, HIGH-ALERT GUARDRAILS & FLUIDS
// ============================================================================
pub mod infusion;

// ============================================================================
// 8. RE-EXPORTS (PUBLIC API)
// ============================================================================
pub use dosing::liquid::{
    round_liquid_dose, LiquidFormulation, RoundedLiquidDose, VolumeRoundingStrategy,
};
pub use dosing::paracetamol::{
    paracetamol_liquid_dose, ParacetamolLiquidPlan, ParacetamolStrength,
};
pub use error::ClinicalError;
pub use infusion::{
    adrogue_madias_delta_na, alligation_alternate, alteplase_stroke_dosing,
    amiodarone_standard_iv_protocol, drops_per_min_to_ml_per_hr, evaluate_kcl_infusion,
    evaluate_propofol_infusion, evaluate_vasopressor_infusion, holliday_segar_maintenance_fluid,
    ml_per_hr_to_drops_per_min, pump_rate_ml_per_hr, reverse_dose_rate, reverse_unit_dose_rate,
    unit_pump_rate_ml_per_hr, AdrogueMadiasResult, AlligationResult, AlteplaseStrokePlan, DoseRate,
    DoseRateUnit, DropFactor, InfusionPhase, IvAccessLine, KclInfusionEvaluation, KclSafetyWarning,
    MaintenanceFluidPlan, PropofolEvaluation, UnitDoseRate, UnitDoseRateUnit, Vasopressor,
    VasopressorEvaluation,
};
pub use organ::hepatic::{
    child_pugh, Ascites, ChildPughClass, ChildPughInput, ChildPughResult, Encephalopathy,
};
pub use organ::renal::{
    bedside_schwartz_2009, ckd_epi_2021, ckd_epi_cr_cysc_2021, ckd_epi_cystatin_c_2012,
    cockcroft_gault, deindex_egfr, jelliffe_1973, mdrd_4_variable, salazar_corcoran,
    CockcroftGaultOptions, CrClResult, WeightUsed,
};
pub use patient::{BsaFormula, DosingWeightMethod, IbwFormula, LbwFormula, Patient};
pub use pk::aminoglycosides::{
    evaluate_hartford_nomogram, hartford_initial_dosing, Aminoglycoside, ExtendedIntervalPlan,
    HartfordInterval,
};
pub use pk::digoxin::{
    digoxin_loading_dose, estimate_digoxin_pk, predict_digoxin_css, DigoxinForm, DigoxinPkEstimate,
};
pub use pk::phenytoin::{
    michaelis_menten_maintenance_dose, phenytoin_loading_dose, winter_tozer_corrected_level,
    CorrectedPhenytoin, PhenytoinForm,
};
pub use pk::vancomycin::{
    analyze_steady_state_two_point, empirical_loading_dose, simulate_steady_state_regimen,
    SimulatedRegimenOutcome, SteadyStateTwoPointLevels, VancomycinPkProfile, VancomycinRegimen,
};
pub use units::convert::{
    convert_mass, convert_volume, magnesium_meq_l_to_mg_dl, magnesium_mg_dl_to_meq_l,
    ElectrolyteSalt, HeparinUnits, InsulinUnits, LabAnalyte, MassUnit, SolutionStrength, VitaminD,
    VolumeUnit,
};
pub use units::{
    Age, Albumin, Concentration, Dose, Height, Hours, Mass, SerumCreatinine, SerumCystatinC, Sex,
    Volume,
};

// ============================================================================
// 9. UNIT TESTS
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
    fn test_unit_conversions_and_validation() {
        let scr_mg = SerumCreatinine::from_mg_dl(1.0).unwrap();
        let scr_umol = SerumCreatinine::from_umol_l(88.4).unwrap();
        assert_approx(scr_mg.as_umol_l(), 88.4, 1e-6);
        assert_approx(scr_umol.as_mg_dl(), 1.0, 1e-6);

        let scys = SerumCystatinC::from_mg_l(1.1).unwrap();
        assert_approx(scys.as_mcg_ml(), 1.1, 1e-6);
        assert!(SerumCystatinC::from_mg_l(0.0).is_err());

        assert!(Mass::from_kg(-5.0).is_err());
        assert!(Mass::from_kg(0.0).is_err());
        assert!(SerumCreatinine::from_mg_dl(f64::NAN).is_err());
    }

    #[test]
    fn test_comprehensive_pharmacy_unit_converters() {
        assert_approx(
            convert_mass(1.0, MassUnit::Grain, MassUnit::Milligram).unwrap(),
            64.7989,
            0.001,
        );
        assert_approx(
            convert_mass(0.25, MassUnit::Milligram, MassUnit::Microgram).unwrap(),
            250.0,
            1e-6,
        );
        assert_approx(
            convert_volume(1.0, VolumeUnit::Tablespoon, VolumeUnit::Teaspoon).unwrap(),
            3.0,
            1e-6,
        );
        let vol = Volume::from_fluid_oz(2.0).unwrap();
        assert_approx(vol.as_ml(), 60.0, 1e-6);

        let nss = SolutionStrength::from_percent_wv(0.9).unwrap();
        assert_approx(nss.as_mg_per_ml(), 9.0, 1e-6);
        assert_approx(nss.as_mg_per_dl(), 900.0, 1e-6);

        let epi_1_1000 = SolutionStrength::from_ratio_1_in(1000.0).unwrap();
        assert_approx(epi_1_1000.as_mg_per_ml(), 1.0, 1e-6);
        assert_approx(epi_1_1000.as_mcg_per_ml(), 1000.0, 1e-6);
        assert_approx(epi_1_1000.as_percent_wv(), 0.1, 1e-6);

        let epi_1_10000 = SolutionStrength::from_ratio_1_in(10_000.0).unwrap();
        assert_approx(epi_1_10000.as_mcg_per_ml(), 100.0, 1e-6);

        assert_approx(ElectrolyteSalt::KCl.grams_to_meq(1.0).unwrap(), 13.41, 0.05);
        assert_approx(ElectrolyteSalt::NaCl.grams_to_meq(1.0).unwrap(), 17.11, 0.05);
        assert_approx(
            ElectrolyteSalt::NaHCO3.grams_to_meq(1.0).unwrap(),
            11.90,
            0.05,
        );
        assert_approx(
            ElectrolyteSalt::MgSO4Heptahydrate.grams_to_meq(1.0).unwrap(),
            8.11,
            0.05,
        );
        assert_approx(
            ElectrolyteSalt::MgSO4Heptahydrate.mg_to_mmol(1000.0).unwrap(),
            4.06,
            0.02,
        );
        assert_approx(
            ElectrolyteSalt::CaCl2Dihydrate.grams_to_meq(1.0).unwrap(),
            13.60,
            0.05,
        );
        assert_approx(
            ElectrolyteSalt::CalciumGluconate.grams_to_meq(1.0).unwrap(),
            4.65,
            0.05,
        );

        assert_approx(
            LabAnalyte::Glucose.conventional_to_si(180.0).unwrap(),
            9.99,
            0.02,
        );
        assert_approx(
            LabAnalyte::Bilirubin.conventional_to_si(1.0).unwrap(),
            17.104,
            0.01,
        );
        assert_approx(
            LabAnalyte::Creatinine.si_to_conventional(88.4).unwrap(),
            1.0,
            1e-6,
        );
        assert_approx(magnesium_mg_dl_to_meq_l(2.43).unwrap(), 2.0, 0.01);

        let vit_d = VitaminD::from_mcg(25.0).unwrap();
        assert_approx(vit_d.as_iu(), 1000.0, 1e-6);
        let ins = InsulinUnits::from_units(10.0).unwrap();
        let hep = HeparinUnits::from_units(5000.0).unwrap();
        assert_approx(ins.as_units(), 10.0, 1e-6);
        assert_approx(hep.as_units(), 5000.0, 1e-6);
    }

    #[test]
    fn test_anthropometrics_ibw_abw_lbw_bsa() {
        let patient = Patient::new(
            Age::from_years(35.0).unwrap(),
            Sex::Male,
            Mass::from_kg(100.0).unwrap(),
            Height::from_cm(180.0).unwrap(),
        );

        assert_approx(patient.ibw().unwrap().as_kg(), 74.99, 0.05);
        assert_approx(patient.abw().unwrap().as_kg(), 85.00, 0.05);
        assert_approx(patient.bmi(), 30.86, 0.02);
        assert_approx(patient.lbw().as_kg(), 69.45, 0.1);
        assert_approx(patient.bsa_mosteller(), 2.236, 0.01);
    }

    #[test]
    fn test_cockcroft_gault_weight_selection_cases() {
        let scr = SerumCreatinine::from_mg_dl(1.0).unwrap();
        let opts = CockcroftGaultOptions::default();

        let normal_pt = Patient::new(
            Age::from_years(40.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );
        let res_normal = cockcroft_gault(&normal_pt, scr, &opts).unwrap();
        assert!(matches!(res_normal.weight_used, WeightUsed::Ideal(_)));
        assert_approx(res_normal.crcl_ml_min, 91.58, 0.1);

        let underweight_pt = Patient::new(
            Age::from_years(50.0).unwrap(),
            Sex::Female,
            Mass::from_kg(48.0).unwrap(),
            Height::from_cm(165.0).unwrap(),
        );
        let res_under = cockcroft_gault(&underweight_pt, scr, &opts).unwrap();
        assert!(matches!(res_under.weight_used, WeightUsed::Actual(_)));
        assert_approx(res_under.crcl_ml_min, 51.0, 0.05);

        let obese_pt = Patient::new(
            Age::from_years(35.0).unwrap(),
            Sex::Male,
            Mass::from_kg(100.0).unwrap(),
            Height::from_cm(180.0).unwrap(),
        );
        let res_obese = cockcroft_gault(&obese_pt, scr, &opts).unwrap();
        assert!(matches!(res_obese.weight_used, WeightUsed::Adjusted(_)));
        assert_approx(res_obese.crcl_ml_min, 123.95, 0.1);
    }

    #[test]
    fn test_ckd_epi_equations() {
        let female_pt = Patient::new(
            Age::from_years(60.0).unwrap(),
            Sex::Female,
            Mass::from_kg(60.0).unwrap(),
            Height::from_cm(160.0).unwrap(),
        );
        let scr_f = SerumCreatinine::from_mg_dl(1.2).unwrap();
        let scys_f = SerumCystatinC::from_mg_l(1.1).unwrap();

        assert_approx(ckd_epi_2021(&female_pt, scr_f).unwrap(), 51.85, 0.1);
        assert_approx(
            ckd_epi_cystatin_c_2012(&female_pt, scys_f).unwrap(),
            63.85,
            0.1,
        );
        assert_approx(
            ckd_epi_cr_cysc_2021(&female_pt, scr_f, scys_f).unwrap(),
            59.87,
            0.1,
        );

        let male_pt = Patient::new(
            Age::from_years(55.0).unwrap(),
            Sex::Male,
            Mass::from_kg(75.0).unwrap(),
            Height::from_cm(175.0).unwrap(),
        );
        let scr_m = SerumCreatinine::from_mg_dl(0.8).unwrap();
        let scys_m = SerumCystatinC::from_mg_l(0.7).unwrap();

        assert_approx(ckd_epi_2021(&male_pt, scr_m).unwrap(), 104.52, 0.1);
        assert_approx(
            ckd_epi_cystatin_c_2012(&male_pt, scys_m).unwrap(),
            114.04,
            0.1,
        );
        assert_approx(
            ckd_epi_cr_cysc_2021(&male_pt, scr_m, scys_m).unwrap(),
            115.64,
            0.1,
        );
    }

    #[test]
    fn test_vancomycin_sawchuk_zaske_and_simulation() {
        let patient = Patient::new(
            Age::from_years(50.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );

        let regimen = VancomycinRegimen::new(
            Dose::from_mg(1000.0).unwrap(),
            Hours::from_hours(1.0).unwrap(),
            Hours::from_hours(12.0).unwrap(),
        )
        .unwrap();

        let levels = SteadyStateTwoPointLevels {
            peak_conc: Concentration::from_mg_l(32.0).unwrap(),
            time_to_peak_from_start: Hours::from_hours(2.0).unwrap(),
            trough_conc: Concentration::from_mg_l(11.0).unwrap(),
            time_to_trough_from_start: Hours::from_hours(11.5).unwrap(),
        };

        let profile = analyze_steady_state_two_point(&patient, &regimen, &levels).unwrap();
        assert_approx(profile.ke_per_hr, 0.1124, 0.001);
        assert_approx(profile.half_life_hr, 6.17, 0.05);
        assert_approx(profile.extrapolated_cmax.as_mg_l(), 35.81, 0.1);
        assert_approx(profile.extrapolated_cmin.as_mg_l(), 10.40, 0.1);
        assert_approx(profile.vd_l, 35.67, 0.2);
        assert_approx(profile.clearance_l_per_hr, 4.01, 0.05);
        assert_approx(profile.auc_24, 498.3, 2.0);

        let new_regimen = VancomycinRegimen::new(
            Dose::from_mg(750.0).unwrap(),
            Hours::from_hours(1.0).unwrap(),
            Hours::from_hours(12.0).unwrap(),
        )
        .unwrap();

        let sim = simulate_steady_state_regimen(&profile, &new_regimen, 1.0).unwrap();
        assert_approx(sim.predicted_cmax.as_mg_l(), 26.86, 0.1);
        assert_approx(sim.predicted_cmin.as_mg_l(), 7.80, 0.1);
        assert_approx(sim.predicted_auc_24, 374.1, 1.0);

        let ld = empirical_loading_dose(&patient, 25.0).unwrap();
        assert_approx(ld.as_mg(), 1750.0, 1e-6);
    }

    #[test]
    fn test_hepatic_child_pugh() {
        let input = ChildPughInput {
            total_bilirubin_mg_dl: 2.5,
            albumin: Albumin::from_g_dl(3.0).unwrap(),
            inr: 1.8,
            ascites: Ascites::MildModerate,
            encephalopathy: Encephalopathy::None,
        };

        let res = child_pugh(&input).unwrap();
        assert_eq!(res.score, 9);
        assert_eq!(res.class, ChildPughClass::B);
    }

    #[test]
    fn test_aminoglycosides_hartford_nomogram() {
        let obese_pt = Patient::new(
            Age::from_years(35.0).unwrap(),
            Sex::Male,
            Mass::from_kg(100.0).unwrap(),
            Height::from_cm(180.0).unwrap(),
        );

        let plan = hartford_initial_dosing(&obese_pt, Aminoglycoside::Gentamicin, 80.0).unwrap();
        assert!(matches!(plan.dosing_weight, WeightUsed::Adjusted(_)));
        assert_approx(plan.dose.as_mg(), 590.0, 1e-6);
        assert_eq!(plan.initial_interval, HartfordInterval::Every24h);
        assert!(hartford_initial_dosing(&obese_pt, Aminoglycoside::Gentamicin, 15.0).is_err());

        let t10 = Hours::from_hours(10.0).unwrap();
        assert_eq!(
            evaluate_hartford_nomogram(
                Aminoglycoside::Gentamicin,
                Concentration::from_mg_l(3.5).unwrap(),
                t10
            )
            .unwrap(),
            HartfordInterval::Every24h
        );
        assert_eq!(
            evaluate_hartford_nomogram(
                Aminoglycoside::Gentamicin,
                Concentration::from_mg_l(5.0).unwrap(),
                t10
            )
            .unwrap(),
            HartfordInterval::Every36h
        );
        assert_eq!(
            evaluate_hartford_nomogram(
                Aminoglycoside::Gentamicin,
                Concentration::from_mg_l(9.0).unwrap(),
                t10
            )
            .unwrap(),
            HartfordInterval::StopAndMonitorLevels
        );
    }

    #[test]
    fn test_phenytoin_winter_tozer_and_dosing() {
        let alb_low = Albumin::from_g_dl(2.0).unwrap();

        let corr_normal = winter_tozer_corrected_level(
            Concentration::from_mg_l(8.0).unwrap(),
            alb_low,
            80.0,
            false,
        )
        .unwrap();
        assert_approx(corr_normal.corrected_level.as_mg_l(), 16.0, 1e-6);
        assert_approx(corr_normal.albumin_factor_used, 0.2, 1e-6);

        let corr_esrd = winter_tozer_corrected_level(
            Concentration::from_mg_l(6.0).unwrap(),
            alb_low,
            8.0,
            false,
        )
        .unwrap();
        assert_approx(corr_esrd.corrected_level.as_mg_l(), 20.0, 1e-6);
        assert_approx(corr_esrd.albumin_factor_used, 0.1, 1e-6);

        let patient = Patient::new(
            Age::from_years(45.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );
        let ld = phenytoin_loading_dose(
            &patient,
            Concentration::from_mg_l(15.0).unwrap(),
            None,
            PhenytoinForm::Sodium,
        )
        .unwrap();
        assert_approx(ld.as_mg(), 798.91, 0.1);

        let md = michaelis_menten_maintenance_dose(
            500.0,
            4.0,
            Concentration::from_mg_l(15.0).unwrap(),
            PhenytoinForm::Sodium,
            1.0,
        )
        .unwrap();
        assert_approx(md.as_mg(), 429.06, 0.1);
    }

    #[test]
    fn test_digoxin_pk_and_css_prediction() {
        let patient = Patient::new(
            Age::from_years(65.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );

        let pk = estimate_digoxin_pk(&patient, 60.0, true).unwrap();
        assert_approx(pk.clearance_ml_min, 98.18, 0.05);
        assert_approx(pk.clearance_l_per_day, 141.38, 0.1);
        assert_approx(pk.vd_l, 436.57, 0.2);

        let css = predict_digoxin_css(&pk, Dose::from_mcg(125.0).unwrap(), DigoxinForm::Tablet)
            .unwrap();
        assert_approx(css.as_ng_ml(), 0.619, 0.01);

        let ld = digoxin_loading_dose(&pk, Concentration::from_ng_ml(1.0).unwrap(), DigoxinForm::Iv)
            .unwrap();
        assert_approx(ld.as_mcg(), 436.57, 0.5);
    }

    #[test]
    fn test_bsa_variants_and_deindexed_egfr() {
        let pt = Patient::new(
            Age::from_years(55.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );

        assert_approx(pt.bsa(BsaFormula::Mosteller), 1.818, 0.005);
        assert_approx(pt.bsa(BsaFormula::DuBois), 1.810, 0.005);
        assert_approx(pt.bsa(BsaFormula::Haycock), 1.825, 0.005);
        assert_approx(pt.bsa(BsaFormula::GehanGeorge), 1.831, 0.005);
        assert_approx(pt.bsa(BsaFormula::Boyd), 1.830, 0.01);

        let abs_egfr = deindex_egfr(60.0, &pt, BsaFormula::Mosteller).unwrap();
        assert_approx(abs_egfr, 63.06, 0.1);
    }

    #[test]
    fn test_comprehensive_renal_and_weight_formulas() {
        let child = Patient::new(
            Age::from_years(8.0).unwrap(),
            Sex::Male,
            Mass::from_kg(25.0).unwrap(),
            Height::from_cm(125.0).unwrap(),
        );
        let schwartz =
            bedside_schwartz_2009(&child, SerumCreatinine::from_mg_dl(0.5).unwrap()).unwrap();
        assert_approx(schwartz, 103.25, 0.05);
        assert_approx(
            child.ibw_with(IbwFormula::TraubPediatric).unwrap().as_kg(),
            25.78,
            0.05,
        );

        let male_obese = Patient::new(
            Age::from_years(35.0).unwrap(),
            Sex::Male,
            Mass::from_kg(100.0).unwrap(),
            Height::from_cm(180.0).unwrap(),
        );
        let scr1 = SerumCreatinine::from_mg_dl(1.0).unwrap();
        assert_approx(salazar_corcoran(&male_obese, scr1).unwrap(), 135.41, 0.1);
        assert_approx(jelliffe_1973(&male_obese, scr1).unwrap(), 86.0, 0.05);

        let male_55 = Patient::new(
            Age::from_years(55.0).unwrap(),
            Sex::Male,
            Mass::from_kg(75.0).unwrap(),
            Height::from_cm(175.0).unwrap(),
        );
        assert_approx(
            mdrd_4_variable(&male_55, SerumCreatinine::from_mg_dl(0.8).unwrap(), false).unwrap(),
            100.34,
            0.2,
        );

        assert_approx(
            male_obese.ibw_with(IbwFormula::Robinson).unwrap().as_kg(),
            72.65,
            0.1,
        );
        assert_approx(
            male_obese.lbw_with(LbwFormula::Boer).unwrap().as_kg(),
            69.56,
            0.1,
        );
    }

    #[test]
    fn test_paracetamol_liquid_dosing_and_practical_rounding() {
        let child = Patient::new(
            Age::from_years(3.0).unwrap(),
            Sex::Female,
            Mass::from_kg(12.26).unwrap(),
            Height::from_cm(95.0).unwrap(),
        );
        let syrup_120 = ParacetamolStrength::Syrup120MgPer5Ml.formulation();

        let plan_auto = paracetamol_liquid_dose(
            &child,
            syrup_120,
            12.0,
            VolumeRoundingStrategy::AutoPractical,
        )
        .unwrap();
        assert_approx(plan_auto.liquid.exact_volume_ml, 6.13, 0.02);
        assert_approx(plan_auto.liquid.recommended_volume_ml, 7.5, 1e-6);
        assert_approx(plan_auto.liquid.teaspoons, 1.5, 1e-6);
        assert!(plan_auto.liquid.within_safe_range);
        assert!(plan_auto.delivered_mg_per_kg <= 15.0 && plan_auto.delivered_mg_per_kg >= 10.0);

        let plan_1ml = paracetamol_liquid_dose(
            &child,
            syrup_120,
            12.0,
            VolumeRoundingStrategy::Nearest1Ml,
        )
        .unwrap();
        assert_approx(plan_1ml.liquid.recommended_volume_ml, 6.0, 1e-6);
        assert_approx(plan_1ml.liquid.delivered_dose_mg, 144.0, 1e-6);
        assert!(plan_1ml.liquid.within_safe_range);

        let back_dose = syrup_120.dose_for_volume_ml(7.5).unwrap();
        assert_approx(back_dose.as_mg(), 180.0, 1e-6);
    }

    #[test]
    fn test_infusion_core_bidirectional_and_gravity_drip() {
        let ne_strength = SolutionStrength::from_dose_in_volume(
            Dose::from_mg(4.0).unwrap(),
            Volume::from_ml(250.0).unwrap(),
        );
        let weight = Mass::from_kg(70.0).unwrap();

        let rate = pump_rate_ml_per_hr(
            DoseRate::McgPerKgPerMin(0.1),
            ne_strength,
            Some(weight),
        )
        .unwrap();
        assert_approx(rate, 26.25, 1e-6);

        let rev = reverse_dose_rate(
            26.25,
            ne_strength,
            DoseRateUnit::McgPerKgPerMin,
            Some(weight),
        )
        .unwrap();
        assert_eq!(rev, DoseRate::McgPerKgPerMin(0.1));

        let ins_rate =
            unit_pump_rate_ml_per_hr(UnitDoseRate::UnitsPerKgPerHr(0.1), 1.0, Some(weight))
                .unwrap();
        assert_approx(ins_rate, 7.0, 1e-6);

        let rev_ins =
            reverse_unit_dose_rate(7.0, 1.0, UnitDoseRateUnit::UnitsPerKgPerHr, Some(weight))
                .unwrap();
        assert_eq!(rev_ins, UnitDoseRate::UnitsPerKgPerHr(0.1));

        let gtt = ml_per_hr_to_drops_per_min(120.0, DropFactor::Macro15).unwrap();
        assert_approx(gtt, 30.0, 1e-6);
        assert_approx(
            drops_per_min_to_ml_per_hr(30.0, DropFactor::Macro15).unwrap(),
            120.0,
            1e-6,
        );
    }

    #[test]
    fn test_high_alert_infusion_guardrails() {
        let kcl_ok = evaluate_kcl_infusion(
            40.0,
            Volume::from_liters(1.0).unwrap(),
            250.0,
            IvAccessLine::Peripheral,
        )
        .unwrap();
        assert!(kcl_ok.is_within_standard_limits);
        assert!(kcl_ok.warnings.is_empty());

        let kcl_bad = evaluate_kcl_infusion(
            60.0,
            Volume::from_liters(1.0).unwrap(),
            250.0,
            IvAccessLine::Peripheral,
        )
        .unwrap();
        assert!(!kcl_bad.is_within_standard_limits);
        assert!(kcl_bad
            .warnings
            .contains(&KclSafetyWarning::ExceedsPeripheralConcentration));
        assert!(kcl_bad
            .warnings
            .contains(&KclSafetyWarning::ExceedsPeripheralRate));
        assert!(kcl_bad
            .warnings
            .contains(&KclSafetyWarning::RequiresEkgMonitoring));

        let rtpa_80 = alteplase_stroke_dosing(Mass::from_kg(80.0).unwrap());
        assert_approx(rtpa_80.total_dose_mg, 72.0, 1e-6);
        assert_approx(rtpa_80.bolus_dose_mg, 7.2, 1e-6);
        assert_approx(rtpa_80.infusion_dose_mg, 64.8, 1e-6);
        assert!(!rtpa_80.was_capped_at_90mg);

        let rtpa_110 = alteplase_stroke_dosing(Mass::from_kg(110.0).unwrap());
        assert_approx(rtpa_110.total_dose_mg, 90.0, 1e-6);
        assert_approx(rtpa_110.bolus_dose_mg, 9.0, 1e-6);
        assert_approx(rtpa_110.infusion_dose_mg, 81.0, 1e-6);
        assert!(rtpa_110.was_capped_at_90mg);

        let prop = evaluate_propofol_infusion(Mass::from_kg(70.0).unwrap(), 35.0, 50.0).unwrap();
        assert_approx(prop.dose_mg_kg_hr, 5.0, 1e-6);
        assert_approx(prop.dose_mcg_kg_min, 83.333, 0.01);
        assert_approx(prop.lipid_kcal_per_day, 924.0, 1e-6);
        assert!(prop.pris_risk_warning);

        let load_str = SolutionStrength::from_dose_in_volume(
            Dose::from_mg(150.0).unwrap(),
            Volume::from_ml(100.0).unwrap(),
        );
        let maint_str = SolutionStrength::from_dose_in_volume(
            Dose::from_mg(900.0).unwrap(),
            Volume::from_ml(500.0).unwrap(),
        );
        let phases = amiodarone_standard_iv_protocol(load_str, maint_str);
        assert_approx(phases[0].pump_rate_ml_per_hr, 600.0, 1e-6);
        assert_approx(phases[1].pump_rate_ml_per_hr, 33.333, 0.01);
        assert_approx(phases[2].pump_rate_ml_per_hr, 16.667, 0.01);

        let ne_eval = evaluate_vasopressor_infusion(
            Vasopressor::Norepinephrine,
            0.2,
            Mass::from_kg(70.0).unwrap(),
            SolutionStrength::from_mcg_per_ml(16.0).unwrap(),
        )
        .unwrap();
        assert_approx(ne_eval.pump_rate_ml_per_hr, 52.5, 1e-6);
        assert!(ne_eval.within_standard_range);
        assert!(ne_eval.central_line_recommended);
    }

    #[test]
    fn test_fluid_and_compounding_utilities() {
        let allig = alligation_alternate(50.0, 5.0, 12.5, Volume::from_ml(1000.0).unwrap()).unwrap();
        assert_approx(allig.high_conc_volume_ml, 166.67, 0.05);
        assert_approx(allig.low_conc_volume_ml, 833.33, 0.05);

        let maint = holliday_segar_maintenance_fluid(Mass::from_kg(25.0).unwrap());
        assert_approx(maint.rate_ml_per_hr, 65.0, 1e-6);
        assert_approx(maint.volume_ml_per_day, 1600.0, 1e-6);

        let male = Patient::new(
            Age::from_years(40.0).unwrap(),
            Sex::Male,
            Mass::from_kg(70.0).unwrap(),
            Height::from_cm(170.0).unwrap(),
        );
        let na_res = adrogue_madias_delta_na(&male, 120.0, 513.0, 0.0).unwrap();
        assert_approx(na_res.estimated_tbw_l, 42.0, 1e-6);
        assert_approx(na_res.delta_na_per_liter_meq_l, 9.14, 0.02);
        assert_approx(na_res.max_volume_ml_for_8meq_change.unwrap(), 875.3, 1.0);
    }
}
