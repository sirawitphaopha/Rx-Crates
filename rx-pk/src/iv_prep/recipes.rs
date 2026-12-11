use super::admixture::{calculate_admixture, AdmixtureCalculation};
use super::{Diluent, IvPrepError, MixingMethod, StockPresentation};

/// คลังสูตรผสมยาฉีดมาตรฐานหน้างานโรงพยาบาลไทย (ICU / ER / Ward)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StandardIvRecipe {
    Norepinephrine4In250,
    Norepinephrine4In100,
    Norepinephrine8In250,
    Norepinephrine8In100,
    Norepinephrine16In250,
    Morphine1To1In50,
    Morphine1To5In50,
    Morphine1To10In100,
    Dopamine1To1In250,
    Dopamine2To1In250,
    Dopamine400In250,
    Epinephrine4In250,
    Epinephrine1In100,
    Fentanyl500McgIn50,
    Midazolam1To1In50,
    Nicardipine1To5In100,
    Nicardipine1To10In100,
    Nitroglycerin50In250,
    Nitroglycerin25In250,
    AmiodaroneLoading150In100,
    AmiodaroneMaint900In500,
    RegularInsulin1To1In50,
    Octreotide500McgIn50,
    Octreotide500McgIn100,
    Octreotide500McgIn250,
    Octreotide400McgIn50,
    Octreotide400McgIn100,
    Omeprazole80In100,
    Pantoprazole80In100,
    Mgso4Loading4gIn100,
    Mgso4Maint10gIn250,
    Mgso4Maint20gIn500,
    Heparin25000In250,
    Heparin25000In500,
    Streptokinase1_5MuIn100,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct StandardPrepSheet {
    pub recipe: StandardIvRecipe,
    pub drug_name: &'static str,
    pub ratio_label: &'static str,
    pub calculation: AdmixtureCalculation,
    pub preferred_diluent: Diluent,
    pub compatible_diluents: &'static [Diluent],
    pub preparation_notes: &'static str,
}

impl StandardIvRecipe {
    #[must_use]
    pub fn is_diluent_compatible(self, diluent: Diluent) -> bool {
        self.compatible_diluents().contains(&diluent)
    }

    #[must_use]
    pub fn compatible_diluents(self) -> &'static [Diluent] {
        match self {
            Self::Norepinephrine4In250
            | Self::Norepinephrine4In100
            | Self::Norepinephrine8In250
            | Self::Norepinephrine8In100
            | Self::Norepinephrine16In250 => &[Diluent::D5W, Diluent::D5S, Diluent::Nss],
            Self::AmiodaroneLoading150In100 | Self::AmiodaroneMaint900In500 => &[Diluent::D5W],
            Self::RegularInsulin1To1In50 => &[Diluent::Nss, Diluent::D5W],
            Self::Nicardipine1To5In100 | Self::Nicardipine1To10In100 => {
                &[Diluent::D5W, Diluent::Nss, Diluent::D5HalfS]
            }
            Self::Pantoprazole80In100
            | Self::Mgso4Loading4gIn100
            | Self::Mgso4Maint10gIn250
            | Self::Mgso4Maint20gIn500 => &[Diluent::Nss, Diluent::D5W, Diluent::Lrs],
            _ => &[Diluent::Nss, Diluent::D5W],
        }
    }
}

pub fn prepare_standard_recipe(
    recipe: StandardIvRecipe,
    method: MixingMethod,
) -> Result<StandardPrepSheet, IvPrepError> {
    let (name, label, target_amt, container_vol, stock, pref_dil, notes) = match recipe {
        StandardIvRecipe::Norepinephrine4In250 => (
            "Norepinephrine (Levophed)",
            "4:250 (16 mcg/mL)",
            4.0,
            250.0,
            StockPresentation {
                amount_per_unit: 4.0,
                volume_per_unit_ml: 4.0,
            },
            Diluent::D5W,
            "แนะนำผสมใน D5W หรือ D5S เพื่อป้องกันการเกิด Oxidation (หากจำเป็นใช้ NSS ได้ระยะสั้น) ควรให้ผ่าน Central Line เพื่อป้องกัน Extravasation",
        ),
        StandardIvRecipe::Norepinephrine4In100 => (
            "Norepinephrine (Levophed)",
            "4:100 (40 mcg/mL)",
            4.0,
            100.0,
            StockPresentation {
                amount_per_unit: 4.0,
                volume_per_unit_ml: 4.0,
            },
            Diluent::D5W,
            "สูตรจำกัดน้ำ (40 mcg/mL): แนะนำผสมใน D5W และบริหารผ่าน Central Line เสมอ",
        ),
        StandardIvRecipe::Norepinephrine8In250 => (
            "Norepinephrine (Levophed)",
            "8:250 (32 mcg/mL)",
            8.0,
            250.0,
            StockPresentation {
                amount_per_unit: 4.0,
                volume_per_unit_ml: 4.0,
            },
            Diluent::D5W,
            "ความเข้มข้น 2x (32 mcg/mL): แนะนำผสมใน D5W และบริหารผ่าน Central Line",
        ),
        StandardIvRecipe::Norepinephrine8In100 => (
            "Norepinephrine (Levophed)",
            "8:100 (80 mcg/mL)",
            8.0,
            100.0,
            StockPresentation {
                amount_per_unit: 4.0,
                volume_per_unit_ml: 4.0,
            },
            Diluent::D5W,
            "ความเข้มข้นสูง (80 mcg/mL): ผสมใน D5W และต้องบริหารผ่าน Central Line เท่านั้น ห้ามผสมรวมกับยาที่มีฤทธิ์ด่าง (เช่น NaHCO3)",
        ),
        StandardIvRecipe::Norepinephrine16In250 => (
            "Norepinephrine (Levophed)",
            "16:250 (64 mcg/mL)",
            16.0,
            250.0,
            StockPresentation {
                amount_per_unit: 4.0,
                volume_per_unit_ml: 4.0,
            },
            Diluent::D5W,
            "ความเข้มข้น 4x (64 mcg/mL): ผสมใน D5W และต้องบริหารผ่าน Central Line เท่านั้น",
        ),
        StandardIvRecipe::Morphine1To1In50 => (
            "Morphine Sulfate",
            "1:1 (50 mg in 50 mL = 1 mg/mL)",
            50.0,
            50.0,
            StockPresentation {
                amount_per_unit: 10.0,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมได้ทั้ง NSS หรือ D5W ใน Syringe 50 mL (ยา 5 mL + สารน้ำ 45 mL) เฝ้าระวังอัตราการหายใจและระดับความรู้สึกตัว",
        ),
        StandardIvRecipe::Morphine1To5In50 => (
            "Morphine Sulfate",
            "1:5 (10 mg in 50 mL = 0.2 mg/mL)",
            10.0,
            50.0,
            StockPresentation {
                amount_per_unit: 10.0,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมได้ทั้ง NSS หรือ D5W ใน Syringe 50 mL (ยา 1 mL + สารน้ำ 49 mL) เหมาะสำหรับปรับขนาดยาต่ำอย่างละเอียด (เช่น 0.5–2 mg/hr)",
        ),
        StandardIvRecipe::Morphine1To10In100 => (
            "Morphine Sulfate",
            "1:10 (10 mg in 100 mL = 0.1 mg/mL)",
            10.0,
            100.0,
            StockPresentation {
                amount_per_unit: 10.0,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมได้ทั้ง NSS หรือ D5W ป้องกันแสงเมื่อเก็บไว้นาน",
        ),
        StandardIvRecipe::Dopamine1To1In250 => (
            "Dopamine",
            "1:1 (250 mg in 250 mL = 1,000 mcg/mL)",
            250.0,
            250.0,
            StockPresentation {
                amount_per_unit: 250.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "ผสมใน D5W หรือ NSS ห้ามผสมรวมกับ NaHCO3 หรือสารละลายด่าง (ยาจะเสื่อมฤทธิ์ทันที)",
        ),
        StandardIvRecipe::Dopamine2To1In250 => (
            "Dopamine",
            "2:1 (500 mg in 250 mL = 2,000 mcg/mL)",
            500.0,
            250.0,
            StockPresentation {
                amount_per_unit: 250.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "สูตรเข้มข้น 2:1 (2,000 mcg/mL): แนะนำบริหารผ่าน Central Line เพื่อลดความเสี่ยงเนื้อตายจาก Extravasation",
        ),
        StandardIvRecipe::Dopamine400In250 => (
            "Dopamine",
            "400:250 (1,600 mcg/mL)",
            400.0,
            250.0,
            StockPresentation {
                amount_per_unit: 250.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "ความเข้มข้นมาตรฐานสากล 1,600 mcg/mL ผสมใน D5W หรือ NSS",
        ),
        StandardIvRecipe::Epinephrine4In250 => (
            "Epinephrine (Adrenaline)",
            "4:250 (16 mcg/mL)",
            4.0,
            250.0,
            StockPresentation {
                amount_per_unit: 1.0,
                volume_per_unit_ml: 1.0,
            },
            Diluent::D5W,
            "ผสมใน D5W หรือ NSS (ห้ามใช้หากสารละลายเปลี่ยนเป็นสีชมพู/น้ำตาล) แนะนำบริหารผ่าน Central Line",
        ),
        StandardIvRecipe::Epinephrine1In100 => (
            "Epinephrine (Adrenaline)",
            "1:100 (10 mcg/mL)",
            1.0,
            100.0,
            StockPresentation {
                amount_per_unit: 1.0,
                volume_per_unit_ml: 1.0,
            },
            Diluent::D5W,
            "ความเข้มข้นต่ำ (10 mcg/mL) สำหรับขนาดยาเริ่มต้นต่ำหรือกุมารเวชกรรม",
        ),
        StandardIvRecipe::Fentanyl500McgIn50 => (
            "Fentanyl",
            "10 mcg/mL (0.5 mg in 50 mL)",
            0.5,
            50.0,
            StockPresentation {
                amount_per_unit: 0.1,
                volume_per_unit_ml: 2.0,
            },
            Diluent::Nss,
            "ใช้ Fentanyl 100 mcg/2 mL จำนวน 5 แอมป์ (10 mL) + NSS/D5W 40 mL = 50 mL (10 mcg/mL)",
        ),
        StandardIvRecipe::Midazolam1To1In50 => (
            "Midazolam",
            "1:1 (50 mg in 50 mL = 1 mg/mL)",
            50.0,
            50.0,
            StockPresentation {
                amount_per_unit: 15.0,
                volume_per_unit_ml: 3.0,
            },
            Diluent::Nss,
            "ใช้ Midazolam 5 mg/mL จำนวน 10 mL + NSS/D5W 40 mL = 50 mL (1 mg/mL)",
        ),
        StandardIvRecipe::Nicardipine1To5In100 => (
            "Nicardipine",
            "1:5 (20 mg in 100 mL = 0.2 mg/mL)",
            20.0,
            100.0,
            StockPresentation {
                amount_per_unit: 10.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "ผสมใน D5W หรือ NSS เท่านั้น (ห้ามผสมใน LRS หรือ NaHCO3 เพราะตกตะกอน) เปลี่ยนตำแหน่งเส้นเลือดทุก 12 ชม. หากให้ผ่าน Peripheral Line",
        ),
        StandardIvRecipe::Nicardipine1To10In100 => (
            "Nicardipine",
            "1:10 (10 mg in 100 mL = 0.1 mg/mL)",
            10.0,
            100.0,
            StockPresentation {
                amount_per_unit: 10.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "ความเข้มข้น 0.1 mg/mL (ลดการระคายเคืองหลอดเลือดส่วนปลาย) ผสมใน D5W หรือ NSS เท่านั้น",
        ),
        StandardIvRecipe::Nitroglycerin50In250 => (
            "Nitroglycerin (NTG)",
            "50:250 (200 mcg/mL)",
            50.0,
            250.0,
            StockPresentation {
                amount_per_unit: 50.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "ต้องใช้ขวดแก้วหรือถุง/สายชนิด Non-PVC (Polyethylene) เท่านั้น เพื่อป้องกันยาดูดซับติดสาย PVC",
        ),
        StandardIvRecipe::Nitroglycerin25In250 => (
            "Nitroglycerin (NTG)",
            "25:250 (100 mcg/mL)",
            25.0,
            250.0,
            StockPresentation {
                amount_per_unit: 50.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::D5W,
            "ความเข้มข้น 100 mcg/mL ต้องใช้ภาชนะและสายชนิด Non-PVC เท่านั้น",
        ),
        StandardIvRecipe::AmiodaroneLoading150In100 => (
            "Amiodarone (Loading)",
            "150:100 (1.5 mg/mL)",
            150.0,
            100.0,
            StockPresentation {
                amount_per_unit: 150.0,
                volume_per_unit_ml: 3.0,
            },
            Diluent::D5W,
            "ต้องผสมใน D5W เท่านั้น! (ห้ามผสมใน NSS) หยดนาน 10 นาที และควรใช้ In-line Filter 0.22 micron",
        ),
        StandardIvRecipe::AmiodaroneMaint900In500 => (
            "Amiodarone (Maintenance)",
            "900:500 (1.8 mg/mL)",
            900.0,
            500.0,
            StockPresentation {
                amount_per_unit: 150.0,
                volume_per_unit_ml: 3.0,
            },
            Diluent::D5W,
            "ต้องผสมใน D5W เท่านั้น! (ขวดแก้ว/Non-PVC หากหยด > 2 ชม.) ความเข้มข้น <= 2 mg/mL ให้ทาง Peripheral ได้ แต่หาก > 2 mg/mL ต้องใช้ Central Line",
        ),
        StandardIvRecipe::RegularInsulin1To1In50 => (
            "Regular Insulin (RI)",
            "1:1 (50 units in 50 mL = 1 unit/mL)",
            50.0,
            50.0,
            StockPresentation {
                amount_per_unit: 100.0,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมใน NSS (RI 0.5 mL = 50 units + NSS 49.5 mL) ต้อง Flush สายให้ยาทิ้ง 20–50 mL ก่อนเริ่มหยดเพื่ออิ่มตัวการดูดซับที่ผนังสาย",
        ),
        StandardIvRecipe::Octreotide500McgIn50 => (
            "Octreotide (Sandostatin)",
            "500 mcg in 50 mL (10 mcg/mL — รอบ 10 ชม.)",
            0.5,
            50.0,
            StockPresentation {
                amount_per_unit: 0.1,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมใน NSS (แนะนำ) หรือ D5W: ใช้ Octreotide 100 mcg/mL 5 แอมป์ (5 mL) + สารน้ำ 45 mL = 50 mL -> หยด 50 mcg/hr = 5 mL/hr (หมดใน 10 ชม.) คงตัว 24 ชม. ที่อุณหภูมิห้อง",
        ),
        StandardIvRecipe::Octreotide500McgIn100 => (
            "Octreotide (Sandostatin)",
            "500 mcg in 100 mL (5 mcg/mL — รอบ 10 ชม.)",
            0.5,
            100.0,
            StockPresentation {
                amount_per_unit: 0.1,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมใน NSS (แนะนำ) หรือ D5W: ใช้ 5 แอมป์ (5 mL) ในถุง 100 mL -> หยด 50 mcg/hr = 10 mL/hr (หมดใน 10 ชม.) ห้ามผสมรวมกับ TPN หรือสารละลายไขมัน",
        ),
        StandardIvRecipe::Octreotide500McgIn250 => (
            "Octreotide (Sandostatin)",
            "500 mcg in 250 mL (2 mcg/mL — รอบ 10 ชม.)",
            0.5,
            250.0,
            StockPresentation {
                amount_per_unit: 0.1,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมใน NSS (แนะนำ) หรือ D5W: ใช้ 5 แอมป์ (5 mL) ในถุง 250 mL -> หยด 50 mcg/hr = 25 mL/hr (หมดใน 10 ชม.)",
        ),
        StandardIvRecipe::Octreotide400McgIn50 => (
            "Octreotide (Sandostatin)",
            "400 mcg in 50 mL (8 mcg/mL — รอบ 8 ชม.)",
            0.4,
            50.0,
            StockPresentation {
                amount_per_unit: 0.1,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมใน NSS (แนะนำ) หรือ D5W: ใช้ 4 แอมป์ (4 mL) + สารน้ำ 46 mL = 50 mL -> หยด 50 mcg/hr = 6.25 mL/hr (หมดใน 8 ชม. พอดี 1 เวร)",
        ),
        StandardIvRecipe::Octreotide400McgIn100 => (
            "Octreotide (Sandostatin)",
            "400 mcg in 100 mL (4 mcg/mL — รอบ 8 ชม.)",
            0.4,
            100.0,
            StockPresentation {
                amount_per_unit: 0.1,
                volume_per_unit_ml: 1.0,
            },
            Diluent::Nss,
            "ผสมใน NSS (แนะนำ) หรือ D5W: ใช้ 4 แอมป์ (4 mL) ในถุง 100 mL -> หยด 50 mcg/hr = 12.5 mL/hr (หมดใน 8 ชม. พอดี 1 เวร)",
        ),
        StandardIvRecipe::Omeprazole80In100 => (
            "Omeprazole IV",
            "80:100 (0.8 mg/mL — รอบ 10 ชม.)",
            80.0,
            100.0,
            StockPresentation {
                amount_per_unit: 40.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::Nss,
            "แนะนำผสมใน NSS เท่านั้นสำหรับหยดต่อเนื่อง (คงตัว 12 ชม. ใน NSS แต่คงตัวเพียง 6 ชม. ใน D5W!) หยด 8 mg/hr = 10 mL/hr (หมดใน 10 ชม.)",
        ),
        StandardIvRecipe::Pantoprazole80In100 => (
            "Pantoprazole IV",
            "80:100 (0.8 mg/mL — รอบ 10 ชม.)",
            80.0,
            100.0,
            StockPresentation {
                amount_per_unit: 40.0,
                volume_per_unit_ml: 10.0,
            },
            Diluent::Nss,
            "ผสมได้ทั้ง NSS, D5W หรือ LRS (คงตัว 24 ชม. ที่อุณหภูมิห้อง) หยด 8 mg/hr = 10 mL/hr (หมดใน 10 ชม.) ควรให้แยกสายหรือ Flush สายก่อนและหลัง",
        ),
        StandardIvRecipe::Mgso4Loading4gIn100 => (
            "Magnesium Sulfate (Loading)",
            "4 g in 100 mL (40 mg/mL)",
            4_000.0,
            100.0,
            StockPresentation {
                amount_per_unit: 1_000.0,
                volume_per_unit_ml: 2.0,
            },
            Diluent::D5W,
            "50% MgSO4 4 แอมป์ (8 mL) ใน 100 mL NSS/D5W หยดนาน 15–20 นาที (300–400 mL/hr) เตรียม 10% Calcium Gluconate 1 g IV ไว้ข้างเตียงเสมอ",
        ),
        StandardIvRecipe::Mgso4Maint10gIn250 => (
            "Magnesium Sulfate (Maintenance)",
            "10 g in 250 mL (40 mg/mL)",
            10_000.0,
            250.0,
            StockPresentation {
                amount_per_unit: 1_000.0,
                volume_per_unit_ml: 2.0,
            },
            Diluent::D5W,
            "50% MgSO4 10 แอมป์ (20 mL) ใน 250 mL -> 1 g/hr = 25 mL/hr, 2 g/hr = 50 mL/hr ติดตาม Deep Tendon Reflex (DTR), RR >= 12–16/min และ Urine Output >= 30 mL/hr",
        ),
        StandardIvRecipe::Mgso4Maint20gIn500 => (
            "Magnesium Sulfate (Maintenance)",
            "20 g in 500 mL (40 mg/mL)",
            20_000.0,
            500.0,
            StockPresentation {
                amount_per_unit: 1_000.0,
                volume_per_unit_ml: 2.0,
            },
            Diluent::D5W,
            "50% MgSO4 20 แอมป์ (40 mL) ใน 500 mL -> 1 g/hr = 25 mL/hr, 2 g/hr = 50 mL/hr ติดตาม DTR, RR และ Urine Output ทุก 1–4 ชม.",
        ),
        StandardIvRecipe::Heparin25000In250 => (
            "Unfractionated Heparin (UFH)",
            "25,000 units in 250 mL (100 units/mL)",
            25_000.0,
            250.0,
            StockPresentation {
                amount_per_unit: 25_000.0,
                volume_per_unit_ml: 5.0,
            },
            Diluent::D5W,
            "ผสมใน D5W หรือ NSS พลิกถุงไปมาเบาๆ อย่างน้อย 6 ครั้งเพื่อให้ยากระจายตัวสม่ำเสมอ (ป้องกันยาแยกชั้น) ติดตาม aPTT ทุก 6 ชม. และ CBC/Platelet",
        ),
        StandardIvRecipe::Heparin25000In500 => (
            "Unfractionated Heparin (UFH)",
            "25,000 units in 500 mL (50 units/mL)",
            25_000.0,
            500.0,
            StockPresentation {
                amount_per_unit: 25_000.0,
                volume_per_unit_ml: 5.0,
            },
            Diluent::D5W,
            "ความเข้มข้น 50 units/mL ผสมใน D5W หรือ NSS พลิกถุงเบาๆ ให้เข้ากันก่อนแขวนเสมอ",
        ),
        StandardIvRecipe::Streptokinase1_5MuIn100 => (
            "Streptokinase (SK)",
            "1.5 MU in 100 mL (15,000 IU/mL)",
            1_500_000.0,
            100.0,
            StockPresentation {
                amount_per_unit: 1_500_000.0,
                volume_per_unit_ml: 5.0,
            },
            Diluent::Nss,
            "ละลายผงยาด้วย NSS 5 mL โดยกลิ้ง/เอียงขวดเบาๆ ห้ามเขย่าเด็ดขาด (เกิดฟองและโปรตีนเสียสภาพ) เจือจางใน NSS/D5W 100 mL หยดใน 60 นาที (100 mL/hr) สำหรับ STEMI",
        ),
    };

    let calc = calculate_admixture(target_amt, container_vol, stock, method)?;

    Ok(StandardPrepSheet {
        recipe,
        drug_name: name,
        ratio_label: label,
        calculation: calc,
        preferred_diluent: pref_dil,
        compatible_diluents: recipe.compatible_diluents(),
        preparation_notes: notes,
    })
}
