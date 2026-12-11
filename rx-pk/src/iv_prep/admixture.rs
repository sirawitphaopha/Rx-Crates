use super::{check_positive, IvPrepError, MixingMethod, StockPresentation};

/// ใบสั่งเตรียมยาและผสมสารน้ำ (ผลลัพธ์พร้อมใช้งานจริงหน้างาน)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AdmixtureCalculation {
    /// ปริมาณตัวยารวมที่ต้องใช้ (mg หรือ Units/IU)
    pub drug_amount_needed: f64,
    /// ปริมาตรยาตั้งต้นที่ต้องดูดจากแอมป์/ขวด (mL)
    pub drug_volume_to_draw_ml: f64,
    /// จำนวนแอมป์/ขวดที่ต้องใช้แบบแม่นยำ
    pub exact_stock_units: f64,
    /// จำนวนแอมป์/ขวดที่ต้องเบิกจริง (ปัดขึ้นเป็นจำนวนเต็ม)
    pub whole_stock_units_to_open: u32,
    /// ปริมาตรสารน้ำที่ต้องดูดออกจากถุงทิ้ง (mL) — มีค่า > 0 เฉพาะ `WithdrawAndReplace`
    pub diluent_to_discard_ml: f64,
    /// ปริมาตรสารน้ำที่อยู่ในถุง/ต้องดูดมาผสม (mL)
    pub diluent_volume_used_ml: f64,
    /// ปริมาตรสารละลายสุทธิทั้งหมดหลังผสมเสร็จ (mL)
    pub final_total_volume_ml: f64,
    /// ความเข้มข้นสุทธิหลังผสม (mg/mL หรือ Units/mL)
    pub final_conc_per_ml: f64,
    /// ความเข้มข้นสุทธิในหน่วยไมโครกรัมต่อมิลลิลิตร (mcg/mL — สำหรับยาหน่วย mg)
    pub final_conc_mcg_per_ml: f64,
}

/// คำนวณรายละเอียดการผสมยาจากปริมาณยาเป้าหมาย + ปริมาตรถุง/กระบอกเป้าหมาย + ยาตั้งต้น
pub fn calculate_admixture(
    target_drug_amount: f64,
    container_volume_ml: f64,
    stock: StockPresentation,
    method: MixingMethod,
) -> Result<AdmixtureCalculation, IvPrepError> {
    let drug_amt = check_positive("target_drug_amount", target_drug_amount)?;
    let container_vol = check_positive("container_volume_ml", container_volume_ml)?;
    check_positive("stock.amount_per_unit", stock.amount_per_unit)?;
    check_positive("stock.volume_per_unit_ml", stock.volume_per_unit_ml)?;

    let drug_vol_ml = drug_amt / stock.conc_per_ml();
    let exact_units = drug_amt / stock.amount_per_unit;
    let whole_units = exact_units.ceil() as u32;

    let (discard_ml, diluent_used_ml, final_vol_ml) = match method {
        MixingMethod::WithdrawAndReplace => {
            if drug_vol_ml > container_vol {
                return Err(IvPrepError::DrugVolumeExceedsContainer {
                    drug_volume_ml: drug_vol_ml,
                    container_volume_ml: container_vol,
                });
            }
            (drug_vol_ml, container_vol - drug_vol_ml, container_vol)
        }
        MixingMethod::SyringeQsToTotal => {
            if drug_vol_ml > container_vol {
                return Err(IvPrepError::DrugVolumeExceedsContainer {
                    drug_volume_ml: drug_vol_ml,
                    container_volume_ml: container_vol,
                });
            }
            (0.0, container_vol - drug_vol_ml, container_vol)
        }
        MixingMethod::DirectAddToBag => (0.0, container_vol, container_vol + drug_vol_ml),
    };

    let final_conc = drug_amt / final_vol_ml;

    Ok(AdmixtureCalculation {
        drug_amount_needed: drug_amt,
        drug_volume_to_draw_ml: drug_vol_ml,
        exact_stock_units: exact_units,
        whole_stock_units_to_open: whole_units,
        diluent_to_discard_ml: discard_ml,
        diluent_volume_used_ml: diluent_used_ml,
        final_total_volume_ml: final_vol_ml,
        final_conc_per_ml: final_conc,
        final_conc_mcg_per_ml: final_conc * 1000.0,
    })
}

/// คำนวณการเตรียมยาจาก **อัตราส่วนหน้างาน (`ratio_mg : ratio_ml`)** ให้ได้ปริมาตรรวมที่ต้องการ
pub fn calculate_by_ratio(
    ratio_drug_amount: f64,
    ratio_volume_ml: f64,
    desired_total_volume_ml: f64,
    stock: StockPresentation,
    method: MixingMethod,
) -> Result<AdmixtureCalculation, IvPrepError> {
    let r_amt = check_positive("ratio_drug_amount", ratio_drug_amount)?;
    let r_vol = check_positive("ratio_volume_ml", ratio_volume_ml)?;
    let total_vol = check_positive("desired_total_volume_ml", desired_total_volume_ml)?;

    let target_drug_amount = (r_amt / r_vol) * total_vol;
    calculate_admixture(target_drug_amount, total_vol, stock, method)
}

/// อัตราการให้ยาเป้าหมายสำหรับคำนวณคู่กับสูตรผสมและประเมินจำนวนถุงต่อรอบเวลา
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TargetInfusionOrder {
    McgPerKgPerMin(f64),
    McgPerKgPerHr(f64),
    MgPerKgPerHr(f64),
    McgPerMin(f64),
    McgPerHr(f64),
    MgPerMin(f64),
    MgPerHr(f64),
    GramsPerHr(f64),
    UnitsPerHr(f64),
    UnitsPerKgPerHr(f64),
}

/// ผลลัพธ์การคำนวณ Pump Rate + ปริมาณยาและจำนวนถุงที่ต้องเตรียมสำหรับระยะเวลาที่กำหนด (เช่น 24 ชม.)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InfusionSupplyPlan {
    pub pump_rate_ml_per_hr: f64,
    pub total_volume_needed_ml: f64,
    pub total_drug_amount_needed: f64,
    pub bags_or_syringes_needed: u32,
    pub hours_per_bag: f64,
}

/// คำนวณ Pump Rate (`mL/hr`) พร้อมปริมาณยาและจำนวนถุง/กระบอกที่ต้องเตรียมในรอบเวลาที่กำหนด
pub fn calculate_rate_and_supply(
    admixture: &AdmixtureCalculation,
    order: TargetInfusionOrder,
    weight_kg: Option<f64>,
    duration_hours: f64,
) -> Result<InfusionSupplyPlan, IvPrepError> {
    let dur = check_positive("duration_hours", duration_hours)?;
    let require_w = || -> Result<f64, IvPrepError> {
        match weight_kg {
            Some(w) => check_positive("weight_kg", w),
            None => Err(IvPrepError::MissingWeightForRate),
        }
    };

    let amount_per_hr = match order {
        TargetInfusionOrder::McgPerKgPerMin(d) => {
            (check_positive("dose", d)? * require_w()? * 60.0) / 1000.0
        }
        TargetInfusionOrder::McgPerKgPerHr(d) => {
            (check_positive("dose", d)? * require_w()?) / 1000.0
        }
        TargetInfusionOrder::MgPerKgPerHr(d) => check_positive("dose", d)? * require_w()?,
        TargetInfusionOrder::McgPerMin(d) => (check_positive("dose", d)? * 60.0) / 1000.0,
        TargetInfusionOrder::McgPerHr(d) => check_positive("dose", d)? / 1000.0,
        TargetInfusionOrder::MgPerMin(d) => check_positive("dose", d)? * 60.0,
        TargetInfusionOrder::MgPerHr(d) => check_positive("dose", d)?,
        TargetInfusionOrder::GramsPerHr(d) => check_positive("dose", d)? * 1000.0,
        TargetInfusionOrder::UnitsPerHr(u) => check_positive("dose", u)?,
        TargetInfusionOrder::UnitsPerKgPerHr(u) => check_positive("dose", u)? * require_w()?,
    };

    let pump_rate = amount_per_hr / admixture.final_conc_per_ml;
    let total_vol = pump_rate * dur;
    let total_drug = amount_per_hr * dur;
    let hours_per_bag = admixture.final_total_volume_ml / pump_rate;
    let bags_needed = (total_vol / admixture.final_total_volume_ml).ceil() as u32;

    Ok(InfusionSupplyPlan {
        pump_rate_ml_per_hr: pump_rate,
        total_volume_needed_ml: total_vol,
        total_drug_amount_needed: total_drug,
        bags_or_syringes_needed: bags_needed.max(1),
        hours_per_bag,
    })
}
