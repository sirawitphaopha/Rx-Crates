use super::{check_non_negative, check_positive, SpecialtyTdmError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VoriconazoleRoute {
    Oral,
    Intravenous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VoriconazoleAction {
    IncreaseDoseBy50Percent,
    MaintainCurrentDose,
    HoldOneDoseAndReduceBy25To50Percent,
    HoldDrugAndResumeAt50Percent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct VoriconazoleTdmPlan {
    pub current_dose_per_bid_mg: f64,
    pub current_trough_mg_l: f64,
    pub action: VoriconazoleAction,
    pub recommended_dose_per_bid_mg: f64,
    pub iv_sbecd_renal_warning: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_voriconazole_tdm(
    current_dose_per_bid_mg: f64,
    current_trough_mg_l: f64,
    route: VoriconazoleRoute,
    crcl_ml_min: Option<f64>,
) -> Result<VoriconazoleTdmPlan, SpecialtyTdmError> {
    let curr_bid = check_positive("current_dose_per_bid_mg", current_dose_per_bid_mg)?;
    let trough = check_non_negative("current_trough_mg_l", current_trough_mg_l)?;

    let sbecd_warn =
        route == VoriconazoleRoute::Intravenous && crcl_ml_min.is_some_and(|c| c < 50.0);

    let (action, new_bid, base_note) = if trough < 1.0 {
        let inc = ((curr_bid * 1.5) / 50.0).round() * 50.0;
        (
            VoriconazoleAction::IncreaseDoseBy50Percent,
            inc.max(50.0),
            "Trough < 1.0 mg/L (Subtherapeutic): เพิ่มขนาดยาขึ้น +50% (Non-linear PK — ห้ามเพิ่มเกินขั้นนี้ในรอบเดียว) ตรวจสอบว่ากินห่างอาหาร 1 ชม. หรือมี CYP2C19 Ultrarapid Metabolizer / ยา Inducers (เช่น Rifampicin, Phenytoin) แล้วเจาะ Trough ซ้ำใน 5 วัน",
        )
    } else if trough <= 5.5 {
        (
            VoriconazoleAction::MaintainCurrentDose,
            curr_bid,
            "Trough 1.0–5.5 mg/L (Therapeutic): อยู่ในช่วงเป้าหมายที่เหมาะสม คงขนาดยาเดิมและติดตาม LFT กับอาการผิดปกติทางสายตา/ประสาท",
        )
    } else if trough <= 10.0 {
        let dec = ((curr_bid * 0.67) / 50.0).round() * 50.0;
        (
            VoriconazoleAction::HoldOneDoseAndReduceBy25To50Percent,
            dec.max(50.0),
            "Trough > 5.5–10.0 mg/L (Supratherapeutic): เสี่ยงพิษต่อระบบประสาท (ประสาทหลอน/สับสน) และตับอักเสบ — หยุด 1 มื้อแล้วลดขนาดยาลง 25%–50% และเจาะ Trough ซ้ำใน 5 วัน",
        )
    } else {
        let dec = ((curr_bid * 0.50) / 50.0).round() * 50.0;
        (
            VoriconazoleAction::HoldDrugAndResumeAt50Percent,
            dec.max(50.0),
            "Trough > 10.0 mg/L (Severe Toxicity Risk)! หยุด Voriconazole ชั่วคราว ตรวจ LFT และอาการทางระบบประสาท เมื่ออาการและระดับยาลดลงให้เริ่มใหม่ที่ขนาด 50% ของเดิม",
        )
    };

    let guidance = if sbecd_warn {
        "เตือน IV SBECD (CrCl < 50 mL/min)! ตัวทำละลาย Sulfobutylether-β-cyclodextrin ในรูปแบบ IV สะสมในไตได้ แนะนำเปลี่ยนเป็น Voriconazole แบบรับประทาน (Bioavailability > 90%) หากผู้ป่วยรับประทานได้ — และปรับขนาดยาตามระดับ Trough ที่ประเมิน"
    } else {
        base_note
    };

    Ok(VoriconazoleTdmPlan {
        current_dose_per_bid_mg: curr_bid,
        current_trough_mg_l: trough,
        action,
        recommended_dose_per_bid_mg: new_bid,
        iv_sbecd_renal_warning: sbecd_warn,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PosaconazoleIndication {
    Prophylaxis,
    Treatment,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PosaconazoleTdmResult {
    pub indication: PosaconazoleIndication,
    pub target_min_trough_mg_l: f64,
    pub current_trough_mg_l: f64,
    pub is_therapeutic: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_posaconazole_tdm(
    current_trough_mg_l: f64,
    indication: PosaconazoleIndication,
) -> Result<PosaconazoleTdmResult, SpecialtyTdmError> {
    let trough = check_non_negative("current_trough_mg_l", current_trough_mg_l)?;
    let min_target = match indication {
        PosaconazoleIndication::Prophylaxis => 0.7,
        PosaconazoleIndication::Treatment => 1.0,
    };
    let ok = trough >= min_target;

    let guidance = if ok {
        "ระดับ Posaconazole Trough ถึงเป้าหมายแล้ว คงขนาดยาเดิม (Delayed-Release Tablet 300 mg OD แนะนำเหนือกว่า Oral Suspension เพราะดูดซึมสม่ำเสมอกว่า)"
    } else {
        "ระดับ Posaconazole ต่ำกว่าเป้า! ตรวจสอบรูปแบบยา (เปลี่ยนจาก Suspension เป็น Delayed-Release Tablet หรือ IV หากทำได้), หยุด PPI หากใช้ Suspension, หรือพิจารณาเพิ่มขนาดเป็น 400 mg OD แล้วเจาะซ้ำใน 7 วัน"
    };

    Ok(PosaconazoleTdmResult {
        indication,
        target_min_trough_mg_l: min_target,
        current_trough_mg_l: trough,
        is_therapeutic: ok,
        clinical_guidance: guidance,
    })
}
