# rx-pk Studio

> **ภาษา:** [English](README.md) | **ภาษาไทย**

เว็บแอปสำหรับ **ทดสอบและตรวจสอบความถูกต้องทางเภสัชกรรมคลินิก (Clinical Pharmacokinetics & Dosing Verification Workbench)** ที่เชื่อมต่อกับไลบรารี Rust `rx-pk v0.4.4` โดยตรง

การคำนวณทั้งหมดรันจริงบนฝั่ง **Rust (Axum API)** โดยไม่เขียนสูตรซ้ำใน TypeScript และแสดงผลผ่านหน้าเว็บสมัยใหม่ด้วย **React 19 + Tailwind CSS v4 + ECharts 5.6**

---

## สถาปัตยกรรมระบบ

```text
rx-pk-studio/
├── server/   # Rust + Axum 0.7 API Server (เรียก rx-pk พร้อม features = ["serde"]) -> :8787
└── web/      # React 19 + TypeScript 5.7 + Vite 6 + Tailwind v4 + ECharts 5.6     -> :5175
```

- Vite dev server ทำ Proxy เส้นทาง `/api/*` ไปยัง `http://127.0.0.1:8787` โดยอัตโนมัติ
- ทุกหน้าคำนวณมีลิ้นชัก **Rust `serde_json` Payload** สำหรับกางดูข้อมูล JSON ดิบที่ส่งกลับมาจาก Rust พร้อมเวลาคำนวณระดับไมโครวินาที (`µs`)

---

## โมดูลบนหน้าเว็บ (6 แท็บ)

1. **Auto-Verify Suite (ศูนย์ตรวจอัตโนมัติ)** — รันเคสทดสอบมาตรฐานทางคลินิก 12 เคสตรงเข้า `rx-pk` (`RENAL-01..02`, `PK-01..03`, `WARF-01..02`, `IV-01..02`, `SCORE-01`, `LAB-01..02`) แสดงผล PASS/FAIL, ตัวกรองตามหมวด, เวลาคำนวณ และ JSON snapshot รายเคส
2. **Renal & Body** — คำนวณ Cockcroft-Gault CrCl (เลือกน้ำหนักอัตโนมัติ), CKD-EPI 2021 (Cr และ Cr-CysC), De-indexed eGFR, BMI, IBW, AdjBW, LBW และ BSA (Mosteller/DuBois) พร้อมปุ่ม Preset เคสตัวอย่าง
3. **Vancomycin PK** — วิเคราะห์ Two-Point Sawchuk-Zaske (`Ke`, `t½`, `Vd`, `CL`), จำลองขนาดยาใหม่ (`AUC₂₄/MIC` เป้าหมาย 400–600) พร้อม **กราฟ ECharts แสดงระดับยา 48 ชั่วโมง** และแถบ Trough Zone 10–20 mg/L
4. **Thai Warfarin** — ใช้งานได้ 2 โหมดคือ **INR Auto-Decision** (แนะนำจำนวนวันหยุดยา, แนวทาง Vitamin K, จำนวนเม็ดยาที่ต้องจ่ายจริง) และ **Weekly Dose Solver** แสดงปฏิทินเม็ดยา 7 วันแยกสีเม็ดยาวาร์ฟารินไทย (2 mg ส้ม, 3 mg ฟ้า, 5 mg ชมพู)
5. **IV Prep & HAD** — ใบสั่งผสมยาฉีดความเสี่ยงสูงมาตรฐาน ICU/ER โรงพยาบาลไทย (ดูดสารน้ำออกก่อนผสม / เติมทับลงถุง) และตัวตรวจอัตราหยดยา **Furosemide High-Dose IV** ป้องกันพิษต่อหู (`max 4 mg/min` เมื่อขนาดยา ≥ 80 mg)
6. **Scores & Labs** — ประเมิน **CHA₂DS₂-VASc** คู่กับ **HAS-BLED** และแผงปรับแก้ค่าแล็บ ICU/Ward (Payne Corrected Ca, Katz/Hillier Corrected Na, Anion Gap + Figge Corrected AG, Winter's Formula และ Calculated Serum Osmolality)

---

## วิธีรันในเครื่อง (Running Locally)

### 1. เปิด Rust API Server (`http://127.0.0.1:8787`)

```powershell
cd rx-pk-studio\server
cargo run
```

### 2. เปิดหน้าเว็บ Frontend (`http://localhost:5175`)

```powershell
cd rx-pk-studio\web
npm.cmd install
npm.cmd run dev
```

จากนั้นเปิดเบราว์เซอร์ไปที่ **http://localhost:5175/**

### การ Build สำหรับ Production

```powershell
cd rx-pk-studio\web
npm.cmd run build
```

---

## รายการ API Endpoints (`127.0.0.1:8787`)

| Method | Endpoint | คำอธิบาย |
| --- | --- | --- |
| `GET` | `/api/health` | ตรวจสถานะและเวอร์ชันของ `rx-pk` |
| `GET` | `/api/verify-suite` | รันเคสทดสอบมาตรฐานทางคลินิกทั้ง 12 เคส |
| `POST` | `/api/renal` | ดัชนีร่างกาย, Cockcroft-Gault, CKD-EPI 2021, De-indexed eGFR |
| `POST` | `/api/vancomycin` | วิเคราะห์ 2-Point Sawchuk-Zaske, จำลองมื้อยาใหม่ และสร้างข้อมูลกราฟ 48 ชม. |
| `POST` | `/api/warfarin/optimize` | จัดตารางเม็ดยาวาร์ฟารินไทย 7 วัน |
| `POST` | `/api/warfarin/inr` | ระบบแนะนำปรับขนาดยาวาร์ฟารินตามค่า INR อัตโนมัติ |
| `POST` | `/api/iv-prep/recipe` | คำนวณใบสั่งผสมยาฉีดมาตรฐาน ICU/ER |
| `POST` | `/api/iv-prep/furosemide` | ตรวจอัตราหยดยา Furosemide ป้องกัน Ototoxicity |
| `POST` | `/api/scores/afib` | คำนวณ CHA₂DS₂-VASc และ HAS-BLED |
| `POST` | `/api/labs` | คำนวณ Corrected Ca/Na, Anion Gap, Winter's Formula และ Serum Osmolality |
