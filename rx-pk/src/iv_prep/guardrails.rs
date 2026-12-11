use super::admixture::{calculate_admixture, AdmixtureCalculation};
use super::{check_positive, Diluent, IvPrepError, MixingMethod, StockPresentation};

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct FurosemideDripEvaluation {
    pub dose_mg: f64,
    pub total_volume_ml: f64,
    pub infusion_minutes: f64,
    pub rate_mg_per_min: f64,
    pub pump_rate_ml_per_hr: f64,
    pub min_safe_duration_minutes: f64,
    pub is_safe_rate: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_furosemide_iv(
    dose_mg: f64,
    total_volume_ml: f64,
    infusion_minutes: f64,
    diluent: Diluent,
) -> Result<FurosemideDripEvaluation, IvPrepError> {
    let dose = check_positive("dose_mg", dose_mg)?;
    let vol = check_positive("total_volume_ml", total_volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, Diluent::Nss | Diluent::D5W | Diluent::Lrs) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Furosemide",
            reason: "แนะนำผสมใน NSS, D5W หรือ LRS เท่านั้น (หลีกเลี่ยงสารละลายที่เป็นกรด pH < 5.5 เพราะยาจะตกตะกอน)",
        });
    }

    let rate_mg_min = dose / mins;
    let pump_rate_ml_hr = (vol / mins) * 60.0;
    let max_mg_min = if dose >= 80.0 { 4.0 } else { 20.0 };
    let min_safe_mins = dose / max_mg_min;
    let is_safe = rate_mg_min <= max_mg_min + 1e-6;

    let guidance = if !is_safe && dose >= 80.0 {
        "อันตราย! อัตราหยด Furosemide ขนาดสูงเกิน 4 mg/min (เสี่ยง Ototoxicity / หูหนวกชั่วคราวหรือถาวร) — ต้องยืดเวลาหยดให้นานขึ้น (เช่น 250 mg หยดอย่างน้อย 65–120 นาที)"
    } else if !is_safe {
        "อัตราฉีดเร็วเกิน 20 mg/min — แนะนำฉีดช้าๆ 1–2 นาทีขึ้นไป หรือหยดผ่านเครื่องปั๊ม"
    } else if dose >= 80.0 {
        "อัตราหยดปลอดภัย (<= 4 mg/min): สามารถให้แบบ Undiluted (250 mg/25 mL) หรือผสม NSS/D5W 50–100 mL และป้องกันแสงขณะหยด"
    } else {
        "อัตราการให้ยาอยู่ในเกณฑ์ปลอดภัย (Furosemide ขนาดปกติ)"
    };

    Ok(FurosemideDripEvaluation {
        dose_mg: dose,
        total_volume_ml: vol,
        infusion_minutes: mins,
        rate_mg_per_min: rate_mg_min,
        pump_rate_ml_per_hr: pump_rate_ml_hr,
        min_safe_duration_minutes: min_safe_mins,
        is_safe_rate: is_safe,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PhenytoinDripEvaluation {
    pub rate_mg_per_min: f64,
    pub pump_rate_ml_per_hr: f64,
    pub max_allowed_mg_per_min: f64,
    pub min_safe_duration_minutes: f64,
    pub is_safe_rate: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_phenytoin_iv(
    dose_mg: f64,
    total_volume_ml: f64,
    infusion_minutes: f64,
    diluent: Diluent,
    is_elderly_or_cardiac: bool,
) -> Result<PhenytoinDripEvaluation, IvPrepError> {
    let dose = check_positive("dose_mg", dose_mg)?;
    let vol = check_positive("total_volume_ml", total_volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if diluent != Diluent::Nss {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Phenytoin IV",
            reason: "ต้องผสมใน NSS (0.9% NaCl) เท่านั้น! ห้ามผสมใน D5W หรือสารน้ำที่มี Dextrose เพราะจะตกตะกอนทันที",
        });
    }

    let max_rate = if is_elderly_or_cardiac { 25.0 } else { 50.0 };
    let rate = dose / mins;
    let pump_rate = (vol / mins) * 60.0;
    let min_mins = dose / max_rate;
    let is_safe = rate <= max_rate + 1e-6;

    let guidance = if !is_safe {
        "อันตราย! อัตราหยด Phenytoin เกินเกณฑ์สูงสุด (เสี่ยงความดันตก หัวใจเต้นผิดจังหวะ และ Purple Glove Syndrome) — ต้องลดอัตราหยดและติดตาม EKG/BP"
    } else {
        "อัตราหยดปลอดภัย: ใช้ In-line Filter 0.22 micron, Flush สายด้วย NSS ก่อนและหลังให้ยา และติดตาม BP/EKG ระหว่างหยด"
    };

    Ok(PhenytoinDripEvaluation {
        rate_mg_per_min: rate,
        pump_rate_ml_per_hr: pump_rate,
        max_allowed_mg_per_min: max_rate,
        min_safe_duration_minutes: min_mins,
        is_safe_rate: is_safe,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct VancomycinDripEvaluation {
    pub concentration_mg_per_ml: f64,
    pub rate_mg_per_min: f64,
    pub pump_rate_ml_per_hr: f64,
    pub min_safe_duration_minutes: f64,
    pub is_safe_concentration: bool,
    pub is_safe_rate: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_vancomycin_iv(
    dose_mg: f64,
    total_volume_ml: f64,
    infusion_minutes: f64,
    diluent: Diluent,
    is_central_line: bool,
) -> Result<VancomycinDripEvaluation, IvPrepError> {
    let dose = check_positive("dose_mg", dose_mg)?;
    let vol = check_positive("total_volume_ml", total_volume_ml)?;
    let mins = check_positive("infusion_minutes", infusion_minutes)?;

    if !matches!(diluent, Diluent::Nss | Diluent::D5W | Diluent::Lrs) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Vancomycin IV",
            reason: "แนะนำผสมใน NSS, D5W หรือ LRS",
        });
    }

    let conc = dose / vol;
    let rate = dose / mins;
    let pump_rate = (vol / mins) * 60.0;
    let max_conc = if is_central_line { 10.0 } else { 5.0 };
    let min_safe_mins = (dose / 10.0).max(60.0);

    let is_safe_conc = conc <= max_conc + 1e-6;
    let is_safe_rate = rate <= 10.0 + 1e-6 && mins >= 60.0 - 1e-6;

    let guidance = if !is_safe_conc && !is_safe_rate {
        "เตือนคู่! ทั้งความเข้มข้นสูงเกินเกณฑ์ (เสี่ยง Phlebitis) และอัตราหยดเร็วเกินไป (เสี่ยง Red Man Syndrome) — เพิ่มปริมาตรสารน้ำและยืดเวลาหยด"
    } else if !is_safe_conc {
        "ความเข้มข้นสูงเกินเกณฑ์ของเส้นเลือด (Peripheral <= 5 mg/mL, Central <= 10 mg/mL) — แนะนำเจือจางในสารน้ำปริมาตรมากขึ้น (เช่น 1 g ใน 200–250 mL)"
    } else if !is_safe_rate {
        "อัตราหยดเร็วเกินเกณฑ์ (<= 10 mg/min และอย่างน้อย 60 นาที) — เสี่ยง Vancomycin Infusion Reaction (Red Man Syndrome)"
    } else {
        "ความเข้มข้นและอัตราหยด Vancomycin อยู่ในเกณฑ์ปลอดภัย"
    };

    Ok(VancomycinDripEvaluation {
        concentration_mg_per_ml: conc,
        rate_mg_per_min: rate,
        pump_rate_ml_per_hr: pump_rate,
        min_safe_duration_minutes: min_safe_mins,
        is_safe_concentration: is_safe_conc,
        is_safe_rate,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MeropenemInfusionEvaluation {
    pub concentration_mg_per_ml: f64,
    pub pump_rate_ml_per_hr: f64,
    pub is_stable_for_extended_infusion: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_meropenem_iv(
    dose_mg: f64,
    total_volume_ml: f64,
    infusion_hours: f64,
    diluent: Diluent,
) -> Result<MeropenemInfusionEvaluation, IvPrepError> {
    let dose = check_positive("dose_mg", dose_mg)?;
    let vol = check_positive("total_volume_ml", total_volume_ml)?;
    let hrs = check_positive("infusion_hours", infusion_hours)?;

    if !matches!(diluent, Diluent::Nss | Diluent::D5W) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Meropenem IV",
            reason: "แนะนำผสมใน NSS (หรือ D5W เฉพาะหยดสั้น <= 1 ชม.)",
        });
    }

    let conc = dose / vol;
    let pump_rate = vol / hrs;
    let stable = match diluent {
        Diluent::Nss => hrs <= 4.0,
        Diluent::D5W => hrs <= 1.0,
        _ => false,
    };

    let guidance = if !stable && diluent == Diluent::D5W {
        "ไม่แนะนำ! Meropenem ใน D5W คงตัวได้เพียง ~1 ชม. ที่อุณหภูมิห้อง — สำหรับ Extended Infusion (3 ชม.) ต้องเปลี่ยนไปผสมใน NSS เท่านั้น"
    } else if !stable {
        "ระยะเวลาหยดนานเกินความคงตัวของ Meropenem ใน NSS ที่อุณหภูมิห้อง (~4 ชม.)"
    } else if hrs >= 2.9 {
        "เหมาะสมสำหรับ Meropenem Extended Infusion (3 ชม. ใน NSS) ช่วยเพิ่มโอกาสบรรลุเป้า %fT > MIC ในเชื้อดื้อยา"
    } else {
        "ความคงตัวและอัตราหยด Meropenem แบบมาตรฐานอยู่ในเกณฑ์เหมาะสม"
    };

    Ok(MeropenemInfusionEvaluation {
        concentration_mg_per_ml: conc,
        pump_rate_ml_per_hr: pump_rate,
        is_stable_for_extended_infusion: stable,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct OctreotideInfusionPlan {
    pub dose_rate_mcg_per_hr: f64,
    pub bag_duration_hours: f64,
    pub drug_mcg_per_bag: f64,
    pub admixture: AdmixtureCalculation,
    pub pump_rate_ml_per_hr: f64,
    pub diluent: Diluent,
    pub recommended_initial_bolus_mcg: f64,
    pub is_within_standard_ugib_protocol: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_octreotide_iv_infusion(
    dose_rate_mcg_per_hr: f64,
    bag_duration_hours: f64,
    container_volume_ml: f64,
    diluent: Diluent,
    method: MixingMethod,
) -> Result<OctreotideInfusionPlan, IvPrepError> {
    let rate_mcg_hr = check_positive("dose_rate_mcg_per_hr", dose_rate_mcg_per_hr)?;
    let dur_hr = check_positive("bag_duration_hours", bag_duration_hours)?;
    let container_vol = check_positive("container_volume_ml", container_volume_ml)?;

    if !matches!(diluent, Diluent::Nss | Diluent::D5W) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Octreotide IV",
            reason: "ต้องผสมใน NSS (แนะนำเป็นอันดับแรก) หรือ D5W เท่านั้น (ห้ามผสมใน TPN หรือสารละลายด่าง)",
        });
    }

    let drug_mcg_per_bag = rate_mcg_hr * dur_hr;
    let drug_mg_per_bag = drug_mcg_per_bag / 1000.0;
    let stock_100mcg_1ml = StockPresentation {
        amount_per_unit: 0.1,
        volume_per_unit_ml: 1.0,
    };

    let admixture =
        calculate_admixture(drug_mg_per_bag, container_vol, stock_100mcg_1ml, method)?;
    let pump_rate_ml_hr = admixture.final_total_volume_ml / dur_hr;

    let within_dose = (25.0..=50.0).contains(&rate_mcg_hr);
    let within_stability = dur_hr <= 24.0;
    let within_protocol = within_dose && within_stability;

    let guidance = if !within_stability {
        "เตือนความคงตัว! Octreotide ที่เจือจางแล้วคงตัวสูงสุด 24 ชม. ที่อุณหภูมิห้อง — ควรแบ่งผสมรอบละ 8–10 ชม. หรือไม่เกิน 24 ชม."
    } else if !within_dose {
        "อัตราการให้ยานอกช่วงมาตรฐาน UGIB (25–50 mcg/hr) — ตรวจสอบข้อบ่งชี้เฉพาะราย (เช่น Sulfonylurea overdose หรือ Carcinoid crisis) และติดตามระดับน้ำตาล/ชีพจร"
    } else if diluent == Diluent::D5W {
        "ผ่านเกณฑ์มาตรฐาน UGIB (Bolus 50 mcg IV -> Drip 25–50 mcg/hr นาน 2–5 วัน): ใช้ D5W ได้แต่ NSS มักได้รับความนิยมมากกว่าเพื่อลดการรบกวนระดับน้ำตาลในเลือด"
    } else {
        "ผ่านเกณฑ์มาตรฐาน UGIB (Bolus 50 mcg IV -> Drip 25–50 mcg/hr ใน NSS นาน 2–5 วัน): ติดตามระดับน้ำตาลในเลือด (DTX) และภาวะหัวใจเต้นช้า (Bradycardia)"
    };

    Ok(OctreotideInfusionPlan {
        dose_rate_mcg_per_hr: rate_mcg_hr,
        bag_duration_hours: dur_hr,
        drug_mcg_per_bag,
        admixture,
        pump_rate_ml_per_hr: pump_rate_ml_hr,
        diluent,
        recommended_initial_bolus_mcg: 50.0,
        is_within_standard_ugib_protocol: within_protocol,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PpiAgent {
    Omeprazole,
    Pantoprazole,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PpiInfusionPlan {
    pub agent: PpiAgent,
    pub initial_bolus_mg: f64,
    pub infusion_rate_mg_per_hr: f64,
    pub drug_mg_per_bag: f64,
    pub admixture: AdmixtureCalculation,
    pub pump_rate_ml_per_hr: f64,
    pub hours_per_bag: f64,
    pub total_bags_for_72h: u32,
    pub max_stability_hours: f64,
    pub is_within_stability: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_ppi_ugib_infusion(
    agent: PpiAgent,
    drug_mg_per_bag: f64,
    container_volume_ml: f64,
    diluent: Diluent,
    method: MixingMethod,
) -> Result<PpiInfusionPlan, IvPrepError> {
    let bag_mg = check_positive("drug_mg_per_bag", drug_mg_per_bag)?;
    let vol = check_positive("container_volume_ml", container_volume_ml)?;

    let max_stab_hr = match (agent, diluent) {
        (PpiAgent::Omeprazole, Diluent::Nss) => 12.0,
        (PpiAgent::Omeprazole, Diluent::D5W) => 6.0,
        (PpiAgent::Omeprazole, _) => {
            return Err(IvPrepError::IncompatibleDiluent {
                drug_name: "Omeprazole IV",
                reason: "ต้องผสมใน NSS (แนะนำ — คงตัว 12 ชม.) หรือ D5W (คงตัวเพียง 6 ชม.) เท่านั้น",
            });
        }
        (PpiAgent::Pantoprazole, Diluent::Nss | Diluent::D5W | Diluent::Lrs) => 24.0,
        (PpiAgent::Pantoprazole, _) => {
            return Err(IvPrepError::IncompatibleDiluent {
                drug_name: "Pantoprazole IV",
                reason: "แนะนำผสมใน NSS, D5W หรือ LRS เท่านั้น",
            });
        }
    };

    let stock_40mg_10ml = StockPresentation {
        amount_per_unit: 40.0,
        volume_per_unit_ml: 10.0,
    };
    let admixture = calculate_admixture(bag_mg, vol, stock_40mg_10ml, method)?;

    let rate_mg_hr = 8.0;
    let hours_per_bag = bag_mg / rate_mg_hr;
    let pump_rate = admixture.final_total_volume_ml / hours_per_bag;
    let bags_72h = (72.0 / hours_per_bag).ceil() as u32;
    let is_stable = hours_per_bag <= max_stab_hr + 1e-6;

    let guidance = if !is_stable && agent == PpiAgent::Omeprazole && diluent == Diluent::D5W {
        "เตือนความคงตัว! Omeprazole ใน D5W คงตัวได้เพียง 6 ชม. (สารละลายเปลี่ยนสี/เสื่อมฤทธิ์) — เปลี่ยนไปผสมใน NSS (คงตัว 12 ชม.) หรือลดขนาดต่อถุงเหลือ 40 mg (5 ชม.)"
    } else if !is_stable {
        "ระยะเวลาหยดต่อถุงนานเกินความคงตัวของยา — ควรลดขนาดยาต่อถุงเพื่อให้เปลี่ยนถุงใหม่ภายในระยะเวลาความคงตัว"
    } else {
        "ผ่านเกณฑ์ความคงตัวสำหรับโปรโตคอล UGIB (Bolus 80 mg IV ใน 30 นาที -> Drip 8 mg/hr นาน 72 ชม.): แนะนำให้แยกสายหรือ Flush สายด้วย NSS ก่อนและหลังให้ยา"
    };

    Ok(PpiInfusionPlan {
        agent,
        initial_bolus_mg: 80.0,
        infusion_rate_mg_per_hr: rate_mg_hr,
        drug_mg_per_bag: bag_mg,
        admixture,
        pump_rate_ml_per_hr: pump_rate,
        hours_per_bag,
        total_bags_for_72h: bags_72h.max(1),
        max_stability_hours: max_stab_hr,
        is_within_stability: is_stable,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Mgso4Indication {
    EclampsiaPreeclampsia,
    TorsadesDePointes,
    SevereAsthma,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Mgso4ProtocolPlan {
    pub indication: Mgso4Indication,
    pub loading_dose_g: f64,
    pub loading_duration_minutes: f64,
    pub loading_pump_rate_ml_per_hr: f64,
    pub maintenance_g_per_hr: Option<f64>,
    pub maintenance_pump_rate_ml_per_hr: Option<f64>,
    pub renal_toxicity_warning: bool,
    pub antidote_reminder: &'static str,
    pub clinical_guidance: &'static str,
}

pub fn plan_mgso4_iv_protocol(
    indication: Mgso4Indication,
    maintenance_g_per_hr: Option<f64>,
    diluent: Diluent,
    crcl_ml_min: Option<f64>,
) -> Result<Mgso4ProtocolPlan, IvPrepError> {
    if !matches!(diluent, Diluent::Nss | Diluent::D5W | Diluent::Lrs) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Magnesium Sulfate IV",
            reason: "ต้องผสมใน D5W, NSS หรือ LRS เท่านั้น",
        });
    }

    let renal_warn = crcl_ml_min.is_some_and(|c| c < 30.0);
    let antidote = "Antidote: 10% Calcium Gluconate 1 g (10 mL) IV ช้าๆ นาน 3–5 นาที (เตรียมไว้ข้างเตียงเสมอ)";

    match indication {
        Mgso4Indication::EclampsiaPreeclampsia => {
            let raw_maint = match maintenance_g_per_hr {
                Some(m) => check_positive("maintenance_g_per_hr", m)?,
                None => if renal_warn { 1.0 } else { 2.0 },
            };
            let maint_ml_hr = (raw_maint * 1000.0) / 40.0;
            let guidance = if renal_warn {
                "เตือนไตเสื่อม (CrCl < 30 mL/min)! ลด Maintenance ลงเหลือ <= 1 g/hr (หรือหยุดชั่วคราวหาก Oliguria < 30 mL/hr) และเจาะติดตาม Serum Mg ทุก 4–6 ชม. (เป้า 4–7 mEq/L)"
            } else {
                "Eclampsia/Pre-eclampsia: Loading 4 g ใน 100 mL หยด 20 นาที (300 mL/hr) ตามด้วย Maintenance 1–2 g/hr (สูตร 10 g/250 mL: 25–50 mL/hr) ติดตาม DTR, RR >= 12–16/min และ Urine Output >= 30 mL/hr"
            };

            Ok(Mgso4ProtocolPlan {
                indication,
                loading_dose_g: 4.0,
                loading_duration_minutes: 20.0,
                loading_pump_rate_ml_per_hr: 300.0,
                maintenance_g_per_hr: Some(raw_maint),
                maintenance_pump_rate_ml_per_hr: Some(maint_ml_hr),
                renal_toxicity_warning: renal_warn,
                antidote_reminder: antidote,
                clinical_guidance: guidance,
            })
        }
        Mgso4Indication::TorsadesDePointes => Ok(Mgso4ProtocolPlan {
            indication,
            loading_dose_g: 2.0,
            loading_duration_minutes: 15.0,
            loading_pump_rate_ml_per_hr: 400.0,
            maintenance_g_per_hr: None,
            maintenance_pump_rate_ml_per_hr: None,
            renal_toxicity_warning: renal_warn,
            antidote_reminder: antidote,
            clinical_guidance: "Torsades de Pointes (มีชีพจร): 2 g ใน 100 mL หยด 15 นาที (หากไม่มีชีพจร/Cardiac Arrest ให้ 1–2 g เจือจางใน D5W 10 mL IV push ใน 1–2 นาที) ติดตาม EKG และ BP ต่อเนื่อง",
        }),
        Mgso4Indication::SevereAsthma => Ok(Mgso4ProtocolPlan {
            indication,
            loading_dose_g: 2.0,
            loading_duration_minutes: 20.0,
            loading_pump_rate_ml_per_hr: 300.0,
            maintenance_g_per_hr: None,
            maintenance_pump_rate_ml_per_hr: None,
            renal_toxicity_warning: renal_warn,
            antidote_reminder: antidote,
            clinical_guidance: "Severe Acute Asthma: 2 g ใน 100 mL หยดครั้งเดียวใน 20 นาที (300 mL/hr) ระวังอาการหน้าแดงและความดันโลหิตตกหากหยดเร็วเกินไป",
        }),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HeparinIndication {
    Vte,
    Acs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HeparinProtocolPlan {
    pub indication: HeparinIndication,
    pub bolus_units: f64,
    pub bolus_draw_volume_from_5000u_ml: f64,
    pub bolus_was_capped: bool,
    pub maintenance_units_per_hr: f64,
    pub maintenance_was_capped: bool,
    pub bag_conc_units_per_ml: f64,
    pub pump_rate_ml_per_hr: f64,
    pub clinical_guidance: &'static str,
}

pub fn plan_heparin_iv_protocol(
    indication: HeparinIndication,
    weight_kg: f64,
    bag_conc_units_per_ml: f64,
) -> Result<HeparinProtocolPlan, IvPrepError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let conc = check_positive("bag_conc_units_per_ml", bag_conc_units_per_ml)?;

    let (bolus_u, bolus_cap, maint_u_hr, maint_cap, guidance) = match indication {
        HeparinIndication::Vte => {
            let b = (w * 80.0).round();
            let m = (w * 18.0).round();
            (
                b,
                false,
                m,
                false,
                "VTE Protocol (80 U/kg Bolus -> 18 U/kg/hr): ตรวจ aPTT ทุก 6 ชม. เพื่อปรับตาม Nomogram (เป้า 1.5–2.5x control หรือ Anti-Xa 0.3–0.7 U/mL) และติดตาม CBC/Platelet เฝ้าระวัง HIT",
            )
        }
        HeparinIndication::Acs => {
            let raw_b = w * 60.0;
            let b_cap = raw_b > 4_000.0;
            let b = raw_b.min(4_000.0).round();

            let raw_m = w * 12.0;
            let m_cap = raw_m > 1_000.0;
            let m = raw_m.min(1_000.0).round();
            (
                b,
                b_cap,
                m,
                m_cap,
                "ACS Protocol (60 U/kg max 4,000 U -> 12 U/kg/hr max 1,000 U/hr): ตรวจ aPTT ทุก 6 ชม. (เป้า 50–70 วินาที หรือ 1.5–2.0x control) และเฝ้าระวังภาวะเลือดออก",
            )
        }
    };

    let bolus_vol = bolus_u / 5_000.0;
    let pump_rate = maint_u_hr / conc;

    Ok(HeparinProtocolPlan {
        indication,
        bolus_units: bolus_u,
        bolus_draw_volume_from_5000u_ml: bolus_vol,
        bolus_was_capped: bolus_cap,
        maintenance_units_per_hr: maint_u_hr,
        maintenance_was_capped: maint_cap,
        bag_conc_units_per_ml: conc,
        pump_rate_ml_per_hr: pump_rate,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StreptokinaseIndication {
    Stemi,
    PulmonaryEmbolism,
    DeepVeinThrombosis,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct StreptokinaseProtocolPlan {
    pub indication: StreptokinaseIndication,
    pub initial_dose_iu: f64,
    pub initial_duration_minutes: f64,
    pub initial_pump_rate_ml_per_hr: f64,
    pub maintenance_iu_per_hr: Option<f64>,
    pub maintenance_pump_rate_ml_per_hr: Option<f64>,
    pub vials_1_5mu_needed_first_24h: u32,
    pub clinical_guidance: &'static str,
}

pub fn plan_streptokinase_iv_protocol(
    indication: StreptokinaseIndication,
    diluent: Diluent,
    prior_sk_exposure: bool,
) -> Result<StreptokinaseProtocolPlan, IvPrepError> {
    if !matches!(diluent, Diluent::Nss | Diluent::D5W) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Streptokinase IV",
            reason: "ต้องผสมใน NSS (แนะนำเป็นอันดับแรก) หรือ D5W เท่านั้น",
        });
    }

    if prior_sk_exposure {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Streptokinase IV",
            reason: "ห้ามใช้ซ้ำในผู้ป่วยที่เคยได้รับ Streptokinase มาก่อน (เสี่ยงปฏิกิริยาแพ้รุนแรงและมี Antibody ทำให้ยาไม่ได้ผล) — พิจารณา Alteplase/Tenecteplase หรือ Primary PCI",
        });
    }

    let plan = match indication {
        StreptokinaseIndication::Stemi => StreptokinaseProtocolPlan {
            indication,
            initial_dose_iu: 1_500_000.0,
            initial_duration_minutes: 60.0,
            initial_pump_rate_ml_per_hr: 100.0,
            maintenance_iu_per_hr: None,
            maintenance_pump_rate_ml_per_hr: None,
            vials_1_5mu_needed_first_24h: 1,
            clinical_guidance: "STEMI: ละลาย 1.5 MU ด้วย NSS 5 mL (กลิ้งขวดเบาๆ ห้ามเขย่า!) เจือจางใน NSS/D5W 100 mL หยดนาน 60 นาที (100 mL/hr) เฝ้าระวังความดันตก (Hypotension), Reperfusion Arrhythmia และภาวะเลือดออก",
        },
        StreptokinaseIndication::PulmonaryEmbolism => StreptokinaseProtocolPlan {
            indication,
            initial_dose_iu: 250_000.0,
            initial_duration_minutes: 30.0,
            initial_pump_rate_ml_per_hr: 50.0,
            maintenance_iu_per_hr: Some(100_000.0),
            maintenance_pump_rate_ml_per_hr: Some(10.0),
            vials_1_5mu_needed_first_24h: 2,
            clinical_guidance: "Acute Massive PE: ผสม 1.5 MU ใน 150 mL (10,000 IU/mL; ห้ามเขย่า!) -> Loading 250,000 IU (25 mL) ใน 30 นาที (50 mL/hr) ตามด้วย 100,000 IU/hr (10 mL/hr) นาน 24 ชม.",
        },
        StreptokinaseIndication::DeepVeinThrombosis => StreptokinaseProtocolPlan {
            indication,
            initial_dose_iu: 250_000.0,
            initial_duration_minutes: 30.0,
            initial_pump_rate_ml_per_hr: 50.0,
            maintenance_iu_per_hr: Some(100_000.0),
            maintenance_pump_rate_ml_per_hr: Some(10.0),
            vials_1_5mu_needed_first_24h: 2,
            clinical_guidance: "Extensive DVT: ผสม 1.5 MU ใน 150 mL (10,000 IU/mL; ห้ามเขย่า!) -> Loading 250,000 IU (25 mL) ใน 30 นาที ตามด้วย 100,000 IU/hr (10 mL/hr) นาน 24–72 ชม. ติดตามภาวะเลือดออกใกล้ชิด",
        },
    };

    Ok(plan)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AmiodaroneDoseProtocol {
    Bolus150Mg,
    CardiacArrest300Mg,
    Drip600MgOver24Hr,
    Drip900MgOver24Hr,
    Standard900MgTwoRate24Hr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct AmiodaroneIvPlan {
    pub protocol: AmiodaroneDoseProtocol,
    pub total_dose_mg: f64,
    pub total_volume_ml: f64,
    pub ampoules_150mg_needed: u32,
    pub concentration_mg_per_ml: f64,
    pub initial_rate_mg_per_min: f64,
    pub initial_pump_rate_ml_per_hr: f64,
    pub second_phase_pump_rate_ml_per_hr: Option<f64>,
    pub requires_central_line: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_amiodarone_iv(
    protocol: AmiodaroneDoseProtocol,
    container_volume_ml: f64,
    diluent: Diluent,
) -> Result<AmiodaroneIvPlan, IvPrepError> {
    let vol = check_positive("container_volume_ml", container_volume_ml)?;
    if diluent != Diluent::D5W {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Amiodarone IV",
            reason: "ต้องผสมใน D5W (5% Dextrose in Water) เท่านั้น! ห้ามผสมใน NSS และหากหยดนาน > 2 ชม. ต้องใช้ขวดแก้วหรือถุง Non-PVC",
        });
    }

    let (dose_mg, init_mg_min, init_ml_hr, phase2_ml_hr, base_note) = match protocol {
        AmiodaroneDoseProtocol::Bolus150Mg => {
            let conc = 150.0 / vol;
            let rate_ml_hr = (15.0 * 60.0) / conc;
            (
                150.0,
                15.0,
                rate_ml_hr,
                None,
                "Bolus 150 mg (1 แอมป์) ใน D5W หยดนาน 10 นาที (15 mg/min) ใช้ In-line Filter 0.22 micron และติดตาม BP/EKG",
            )
        }
        AmiodaroneDoseProtocol::CardiacArrest300Mg => (
            300.0,
            300.0,
            vol * 60.0,
            None,
            "Cardiac Arrest (VF/pVT): 300 mg (2 แอมป์) เจือจางใน D5W 20–30 mL IV/IO Push (ให้ซ้ำครั้งที่ 2 ได้ 150 mg หากยังไม่ตอบสนอง)",
        ),
        AmiodaroneDoseProtocol::Drip600MgOver24Hr => {
            let rate_ml_hr = vol / 24.0;
            (
                600.0,
                600.0 / 1440.0,
                rate_ml_hr,
                None,
                "Continuous Drip 600 mg (4 แอมป์) ใน D5W หยดต่อเนื่อง 24 ชม. (25 mg/hr = 0.42 mg/min) ใช้ขวดแก้ว/Non-PVC และ In-line Filter 0.22 micron",
            )
        }
        AmiodaroneDoseProtocol::Drip900MgOver24Hr => {
            let rate_ml_hr = vol / 24.0;
            (
                900.0,
                900.0 / 1440.0,
                rate_ml_hr,
                None,
                "Continuous Drip 900 mg (6 แอมป์) ใน D5W หยดต่อเนื่อง 24 ชม. (37.5 mg/hr = 0.625 mg/min) ใช้ขวดแก้ว/Non-PVC และ In-line Filter 0.22 micron",
            )
        }
        AmiodaroneDoseProtocol::Standard900MgTwoRate24Hr => {
            let conc = 900.0 / vol;
            let p1_ml_hr = 60.0 / conc;
            let p2_ml_hr = 30.0 / conc;
            (
                900.0,
                1.0,
                p1_ml_hr,
                Some(p2_ml_hr),
                "ACLS Maintenance 900 mg (6 แอมป์) ใน D5W: เฟส 1 = 1 mg/min นาน 6 ชม. (360 mg) -> เฟส 2 = 0.5 mg/min นาน 18 ชม. (540 mg) รวม 24 ชม. ห้ามเกิน 2.2 g/24h",
            )
        }
    };

    let conc = dose_mg / vol;
    let requires_central =
        conc > 2.0 + 1e-6 && protocol != AmiodaroneDoseProtocol::CardiacArrest300Mg;
    let ampoules = (dose_mg / 150.0).ceil() as u32;

    let guidance = if requires_central {
        "เตือน Central Line! ความเข้มข้น Amiodarone สูงกว่า 2 mg/mL (เสี่ยง Phlebitis/เนื้อตายรุนแรง) ต้องบริหารผ่าน Central Line เท่านั้น หรือเพิ่มปริมาตร D5W เป็น 500 mL"
    } else {
        base_note
    };

    Ok(AmiodaroneIvPlan {
        protocol,
        total_dose_mg: dose_mg,
        total_volume_ml: vol,
        ampoules_150mg_needed: ampoules,
        concentration_mg_per_ml: conc,
        initial_rate_mg_per_min: init_mg_min,
        initial_pump_rate_ml_per_hr: init_ml_hr,
        second_phase_pump_rate_ml_per_hr: phase2_ml_hr,
        requires_central_line: requires_central,
        clinical_guidance: guidance,
    })
}
