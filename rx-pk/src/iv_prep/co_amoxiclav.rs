use super::{check_positive, Diluent, IvPrepError};

pub const ADULT_MAX_ORAL_CLAV_MG_PER_DAY: f64 = 375.0;
pub const ADULT_MAX_IV_CLAV_MG_PER_DAY: f64 = 600.0;
pub const PEDIATRIC_MAX_ORAL_CLAV_MG_PER_KG_DAY: f64 = 10.0;
pub const PEDIATRIC_MAX_IV_CLAV_MG_PER_KG_DAY: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoAmoxiclavTablet {
    Tab375MgRatio2To1,
    Tab625MgRatio4To1,
    Tab1000MgRatio7To1,
    TabXr1062_5MgRatio16To1,
}

impl CoAmoxiclavTablet {
    #[must_use]
    pub fn components_per_tablet(self) -> (f64, f64, &'static str) {
        match self {
            Self::Tab375MgRatio2To1 => (250.0, 125.0, "2:1 (375 mg)"),
            Self::Tab625MgRatio4To1 => (500.0, 125.0, "4:1 (625 mg)"),
            Self::Tab1000MgRatio7To1 => (875.0, 125.0, "7:1 (1 g)"),
            Self::TabXr1062_5MgRatio16To1 => (1000.0, 62.5, "16:1 (XR 1,000/62.5 mg)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoAmoxiclavSuspension {
    Susp156Per5MlRatio4To1,
    Susp312_5Per5MlRatio4To1,
    Susp228_5Per5MlRatio7To1,
    Susp457Per5MlRatio7To1,
    Susp642_9EsPer5MlRatio14To1,
}

impl CoAmoxiclavSuspension {
    #[must_use]
    pub fn components_per_5ml(self) -> (f64, f64, &'static str) {
        match self {
            Self::Susp156Per5MlRatio4To1 => (125.0, 31.25, "4:1 (156.25 mg/5 mL)"),
            Self::Susp312_5Per5MlRatio4To1 => (250.0, 62.5, "4:1 (312.5 mg/5 mL)"),
            Self::Susp228_5Per5MlRatio7To1 => (200.0, 28.5, "7:1 (228.5 mg/5 mL)"),
            Self::Susp457Per5MlRatio7To1 => (400.0, 57.0, "7:1 (457 mg/5 mL)"),
            Self::Susp642_9EsPer5MlRatio14To1 => (600.0, 42.9, "14:1 ES-600 (642.9 mg/5 mL)"),
        }
    }

    #[must_use]
    pub fn amox_mg_per_ml(self) -> f64 {
        self.components_per_5ml().0 / 5.0
    }

    #[must_use]
    pub fn clav_mg_per_ml(self) -> f64 {
        self.components_per_5ml().1 / 5.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoAmoxiclavIvVial {
    Vial600MgRatio5To1,
    Vial1200MgRatio5To1,
    Vial2200MgRatio10To1,
}

impl CoAmoxiclavIvVial {
    #[must_use]
    pub fn components_per_vial(self) -> (f64, f64, f64, &'static str) {
        match self {
            Self::Vial600MgRatio5To1 => (500.0, 100.0, 10.0, "5:1 (600 mg IV)"),
            Self::Vial1200MgRatio5To1 => (1000.0, 200.0, 20.0, "5:1 (1.2 g IV)"),
            Self::Vial2200MgRatio10To1 => (2000.0, 200.0, 20.0, "10:1 (2.2 g IV)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CoAmoxiclavTabletPlan {
    pub tablet: CoAmoxiclavTablet,
    pub ratio_label: &'static str,
    pub tablets_per_dose: f64,
    pub doses_per_day: u8,
    pub amox_mg_per_dose: f64,
    pub clav_mg_per_dose: f64,
    pub amox_mg_per_day: f64,
    pub clav_mg_per_day: f64,
    pub exceeds_clavulanate_limit: bool,
    pub clinical_guidance: &'static str,
}

pub fn evaluate_co_amoxiclav_tablet(
    tablet: CoAmoxiclavTablet,
    tablets_per_dose: f64,
    doses_per_day: u8,
) -> Result<CoAmoxiclavTabletPlan, IvPrepError> {
    let tabs = check_positive("tablets_per_dose", tablets_per_dose)?;
    if doses_per_day == 0 {
        return Err(IvPrepError::NonPositiveValue {
            field: "doses_per_day",
            value: 0.0,
        });
    }

    let (amox_u, clav_u, label) = tablet.components_per_tablet();
    let amox_dose = amox_u * tabs;
    let clav_dose = clav_u * tabs;
    let amox_day = amox_dose * f64::from(doses_per_day);
    let clav_day = clav_dose * f64::from(doses_per_day);

    let exceeds = clav_day > ADULT_MAX_ORAL_CLAV_MG_PER_DAY + 1e-6;
    let guidance = if exceeds {
        "เตือน Clavulanate เกินเพดาน (<= 375 mg/day)! ห้ามเพิ่มจำนวนเม็ด 375 mg หรือ 625 mg เพื่อเพิ่ม Amoxicillin — ให้สลับไปใช้เม็ดอัตราส่วนสูงขึ้น (เช่น 7:1 1 g หรือ XR 16:1) แทน"
    } else if clav_dose > 125.0 + 1e-6 {
        "เตือน: ปริมาณ Clavulanate ต่อมื้อเกิน 125 mg (เสี่ยงคลื่นไส้/ท้องเสียสูง) แนะนำปรับเป็นเม็ดอัตราส่วน 7:1 หรือ 16:1"
    } else {
        "ขนาด Amoxicillin และ Clavulanate อยู่ในเกณฑ์ปลอดภัย รับประทานพร้อมอาหารมื้อแรกเพื่อลดอาการระคายเคืองทางเดินอาหาร"
    };

    Ok(CoAmoxiclavTabletPlan {
        tablet,
        ratio_label: label,
        tablets_per_dose: tabs,
        doses_per_day,
        amox_mg_per_dose: amox_dose,
        clav_mg_per_dose: clav_dose,
        amox_mg_per_day: amox_day,
        clav_mg_per_day: clav_day,
        exceeds_clavulanate_limit: exceeds,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CoAmoxiclavSuspensionPlan {
    pub suspension: CoAmoxiclavSuspension,
    pub ratio_label: &'static str,
    pub exact_volume_ml_per_dose: f64,
    pub practical_volume_ml_per_dose: f64,
    pub practical_teaspoons_per_dose: f64,
    pub doses_per_day: u8,
    pub delivered_amox_mg_per_dose: f64,
    pub delivered_amox_mg_per_day: f64,
    pub delivered_amox_mg_per_kg_day: f64,
    pub delivered_clav_mg_per_dose: f64,
    pub delivered_clav_mg_per_day: f64,
    pub delivered_clav_mg_per_kg_day: f64,
    pub exceeds_clavulanate_limit: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_co_amoxiclav_suspension(
    suspension: CoAmoxiclavSuspension,
    weight_kg: f64,
    target_amox_mg_per_kg_day: f64,
    doses_per_day: u8,
) -> Result<CoAmoxiclavSuspensionPlan, IvPrepError> {
    let w = check_positive("weight_kg", weight_kg)?;
    let target_mk = check_positive("target_amox_mg_per_kg_day", target_amox_mg_per_kg_day)?;
    if doses_per_day == 0 {
        return Err(IvPrepError::NonPositiveValue {
            field: "doses_per_day",
            value: 0.0,
        });
    }

    let target_amox_per_dose = (w * target_mk) / f64::from(doses_per_day);
    let exact_vol = target_amox_per_dose / suspension.amox_mg_per_ml();
    let practical_vol = ((exact_vol * 2.0).round() / 2.0).max(0.5);

    let amox_dose = practical_vol * suspension.amox_mg_per_ml();
    let clav_dose = practical_vol * suspension.clav_mg_per_ml();
    let amox_day = amox_dose * f64::from(doses_per_day);
    let clav_day = clav_dose * f64::from(doses_per_day);
    let amox_mk_day = amox_day / w;
    let clav_mk_day = clav_day / w;

    let exceeds = clav_mk_day > PEDIATRIC_MAX_ORAL_CLAV_MG_PER_KG_DAY + 1e-6
        || clav_day > ADULT_MAX_ORAL_CLAV_MG_PER_DAY + 1e-6;

    let guidance = if exceeds {
        "เตือน Clavulanate เกินเพดาน (> 10 mg/kg/day หรือ > 375 mg/day — เสี่ยงท้องเสียรุนแรง)! หากต้องการ High-dose Amoxicillin (80–90 mg/kg/day) ต้องเปลี่ยนไปใช้สูตร 14:1 (ES-600) หรือเสริม Amoxicillin เดี่ยวแทน"
    } else {
        "ปริมาณ Amoxicillin และ Clavulanate อยู่ในช่วงปลอดภัย: เขย่าขวดก่อนรินทุกครั้ง เก็บในตู้เย็น (2–8°C) หลังผสมน้ำและใช้ให้หมดภายใน 7–10 วัน"
    };

    Ok(CoAmoxiclavSuspensionPlan {
        suspension,
        ratio_label: suspension.components_per_5ml().2,
        exact_volume_ml_per_dose: exact_vol,
        practical_volume_ml_per_dose: practical_vol,
        practical_teaspoons_per_dose: practical_vol / 5.0,
        doses_per_day,
        delivered_amox_mg_per_dose: amox_dose,
        delivered_amox_mg_per_day: amox_day,
        delivered_amox_mg_per_kg_day: amox_mk_day,
        delivered_clav_mg_per_dose: clav_dose,
        delivered_clav_mg_per_day: clav_day,
        delivered_clav_mg_per_kg_day: clav_mk_day,
        exceeds_clavulanate_limit: exceeds,
        clinical_guidance: guidance,
    })
}

pub fn evaluate_co_amoxiclav_suspension_volume(
    suspension: CoAmoxiclavSuspension,
    volume_ml_per_dose: f64,
    doses_per_day: u8,
    weight_kg: f64,
) -> Result<CoAmoxiclavSuspensionPlan, IvPrepError> {
    let vol = check_positive("volume_ml_per_dose", volume_ml_per_dose)?;
    let w = check_positive("weight_kg", weight_kg)?;
    if doses_per_day == 0 {
        return Err(IvPrepError::NonPositiveValue {
            field: "doses_per_day",
            value: 0.0,
        });
    }

    let amox_dose = vol * suspension.amox_mg_per_ml();
    let clav_dose = vol * suspension.clav_mg_per_ml();
    let amox_day = amox_dose * f64::from(doses_per_day);
    let clav_day = clav_dose * f64::from(doses_per_day);
    let amox_mk_day = amox_day / w;
    let clav_mk_day = clav_day / w;

    let exceeds = clav_mk_day > PEDIATRIC_MAX_ORAL_CLAV_MG_PER_KG_DAY + 1e-6
        || clav_day > ADULT_MAX_ORAL_CLAV_MG_PER_DAY + 1e-6;

    let guidance = if exceeds {
        "เตือน: ปริมาตรยาน้ำที่ให้ทำให้ได้รับ Clavulanate เกิน 10 mg/kg/day (หรือ > 375 mg/day) พิจารณาเปลี่ยนความแรง/อัตราส่วนยา"
    } else {
        "ปริมาณ Amoxicillin และ Clavulanate จากปริมาตรที่ตวงอยู่ในเกณฑ์ปลอดภัย"
    };

    Ok(CoAmoxiclavSuspensionPlan {
        suspension,
        ratio_label: suspension.components_per_5ml().2,
        exact_volume_ml_per_dose: vol,
        practical_volume_ml_per_dose: vol,
        practical_teaspoons_per_dose: vol / 5.0,
        doses_per_day,
        delivered_amox_mg_per_dose: amox_dose,
        delivered_amox_mg_per_day: amox_day,
        delivered_amox_mg_per_kg_day: amox_mk_day,
        delivered_clav_mg_per_dose: clav_dose,
        delivered_clav_mg_per_day: clav_day,
        delivered_clav_mg_per_kg_day: clav_mk_day,
        exceeds_clavulanate_limit: exceeds,
        clinical_guidance: guidance,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CoAmoxiclavIvPlan {
    pub vial: CoAmoxiclavIvVial,
    pub ratio_label: &'static str,
    pub amox_mg_per_dose: f64,
    pub clav_mg_per_dose: f64,
    pub total_co_amoxiclav_mg_per_dose: f64,
    pub doses_per_day: u8,
    pub amox_mg_per_day: f64,
    pub clav_mg_per_day: f64,
    pub reconstitute_swi_ml: f64,
    pub draw_volume_ml_per_dose: f64,
    pub exceeds_clavulanate_limit: bool,
    pub clinical_guidance: &'static str,
}

pub fn plan_co_amoxiclav_iv(
    vial: CoAmoxiclavIvVial,
    target_amox_mg_per_dose: f64,
    doses_per_day: u8,
    weight_kg: Option<f64>,
    diluent: Diluent,
) -> Result<CoAmoxiclavIvPlan, IvPrepError> {
    let amox_dose = check_positive("target_amox_mg_per_dose", target_amox_mg_per_dose)?;
    if doses_per_day == 0 {
        return Err(IvPrepError::NonPositiveValue {
            field: "doses_per_day",
            value: 0.0,
        });
    }

    if !matches!(diluent, Diluent::Nss | Diluent::SterileWater | Diluent::Lrs) {
        return Err(IvPrepError::IncompatibleDiluent {
            drug_name: "Co-amoxiclav IV (Amoxicillin-Clavulanate)",
            reason: "ห้ามผสมใน D5W หรือสารน้ำที่มี Dextrose/Bicarbonate เพราะ Clavulanate สลายตัวเร็วมาก! ให้ละลายด้วย SWI แล้วเจือจางใน NSS (50–100 mL) เท่านั้น",
        });
    }

    let (vial_amox, vial_clav, swi_ml, label) = vial.components_per_vial();
    let clav_per_amox_ratio = vial_clav / vial_amox;
    let clav_dose = amox_dose * clav_per_amox_ratio;
    let total_dose = amox_dose + clav_dose;

    let amox_day = amox_dose * f64::from(doses_per_day);
    let clav_day = clav_dose * f64::from(doses_per_day);

    let draw_vol_ml = (amox_dose / vial_amox) * swi_ml;

    let exceeds = match weight_kg {
        Some(w_raw) => {
            let w = check_positive("weight_kg", w_raw)?;
            (clav_day / w) > PEDIATRIC_MAX_IV_CLAV_MG_PER_KG_DAY + 1e-6
                || clav_day > ADULT_MAX_IV_CLAV_MG_PER_DAY + 1e-6
        }
        None => clav_day > ADULT_MAX_IV_CLAV_MG_PER_DAY + 1e-6,
    };

    let guidance = if exceeds {
        "เตือน Clavulanate IV เกินเพดาน (ผู้ใหญ่ <= 600 mg/day, เด็ก <= 15 mg/kg/day)! หากต้องการให้ถี่ q6h หรือขนาดสูง ควรพิจารณาสูตร 10:1 (2.2 g) หรือติดตามค่าตับ (LFT) ใกล้ชิด"
    } else {
        "วิธีเตรียม IV: ละลายผงยาด้วย SWI แล้วเจือจางใน NSS 50–100 mL (ห้ามใช้ D5W!) หยดนาน 30–40 นาที ควรบริหารให้หมดภายใน 3–4 ชม. หลังผสม"
    };

    Ok(CoAmoxiclavIvPlan {
        vial,
        ratio_label: label,
        amox_mg_per_dose: amox_dose,
        clav_mg_per_dose: clav_dose,
        total_co_amoxiclav_mg_per_dose: total_dose,
        doses_per_day,
        amox_mg_per_day: amox_day,
        clav_mg_per_day: clav_day,
        reconstitute_swi_ml: swi_ml,
        draw_volume_ml_per_dose: draw_vol_ml,
        exceeds_clavulanate_limit: exceeds,
        clinical_guidance: guidance,
    })
}
