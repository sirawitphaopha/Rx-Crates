# Rx-Crates

> **ภาษา:** [English](README.md) | **ภาษาไทย**

ชุดโปรเจกต์ภาษา Rust สำหรับงานเภสัชกรรมคลินิกและเภสัชจลนศาสตร์ (Clinical Pharmacy & Pharmacokinetics) ประกอบด้วยไลบรารีหลัก `rx-pk` และหน้าเว็บตรวจสอบสูตรแบบ Interactive (`rx-pk-studio`)

## โครงสร้างโปรเจกต์ภายใน Repository

| โฟลเดอร์ | รายละเอียด | เอกสาร |
| --- | --- | --- |
| [`rx-pk/`](rx-pk/) | **ไลบรารี Rust แบบ Zero-Dependency (`v0.4.4`)** — แบ่งย่อย 66 ไฟล์ ครอบคลุม Renal/Hepatic, Vancomycin/Aminoglycosides/Phenytoin/Digoxin PK, จัดตารางเม็ดยาวาร์ฟารินไทย & INR Auto-Decision, สูตรผสมยาฉีด ICU/ER กว่า 35 สูตร & Guardrails, Oncology, PGx, TB, Emergency, TPN/Burn, Clinical Scores และ Labs (`100 unit tests`, รองรับ `serde` ครบ 303 public types) | [EN](rx-pk/README.md) · [TH](rx-pk/README.th.md) |
| [`rx-pk-studio/`](rx-pk-studio/) | **หน้าเว็บตรวจสอบความถูกต้องทางคลินิก** — Rust Axum 0.7 API ที่เรียก `rx-pk` จริงโดยตรง + React 19, TypeScript 5.7, Vite 6, Tailwind CSS v4 และ ECharts 5.6 (กราฟ Vancomycin 48 ชม., ปฏิทินเม็ดยาวาร์ฟารินไทย 7 วัน, ศูนย์ตรวจอัตโนมัติ) | [EN](rx-pk-studio/README.md) · [TH](rx-pk-studio/README.th.md) |

## การทดสอบอย่างรวดเร็ว

```bash
# ทดสอบ Rust crate (100 tests, 0 warnings)
cd rx-pk
cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings
```

## สัญญาอนุญาต (License)

เผยแพร่ภายใต้สัญญาอนุญาตคู่ [MIT](rx-pk/LICENSE-MIT) หรือ [Apache-2.0](rx-pk/LICENSE-APACHE)
