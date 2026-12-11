# rx-pk Studio

> **Language:** **English** | [ภาษาไทย](README.th.md)

Interactive **Clinical Pharmacokinetics & Dosing Verification Workbench** powered directly by the native Rust `rx-pk v0.4.4` crate.

All clinical calculations are executed in Rust via an Axum JSON API (zero formula duplication in TypeScript) and visualized in a modern React 19 + Tailwind CSS v4 + ECharts interface.

---

## Architecture

```text
rx-pk-studio/
├── server/   # Rust + Axum 0.7 API server (calls rx-pk with features = ["serde"]) -> :8787
└── web/      # React 19 + TypeScript 5.7 + Vite 6 + Tailwind v4 + ECharts 5.6     -> :5175
```

- Vite dev server proxies `/api/*` requests directly to `http://127.0.0.1:8787`.
- Every calculator view includes a collapsible **Rust `serde_json` Payload** drawer showing the exact raw Rust response and server-side computation latency in microseconds (`µs`).

---

## Workbenches Included

1. **Auto-Verify Suite** — Runs 12 live clinical benchmark cases against `rx-pk` (`RENAL-01..02`, `PK-01..03`, `WARF-01..02`, `IV-01..02`, `SCORE-01`, `LAB-01..02`) with pass/fail summary, category filters, latency metrics, and expandable JSON snapshots.
2. **Renal & Body** — Cockcroft-Gault CrCl (automatic weight selection), CKD-EPI 2021 (Cr & Cr-CysC), De-indexed eGFR, BMI, IBW, AdjBW, LBW, and BSA (Mosteller/DuBois) with quick clinical presets.
3. **Vancomycin PK** — Two-point Sawchuk-Zaske analysis (`Ke`, `t½`, `Vd`, `CL`), regimen simulator (`AUC₂₄/MIC` 400–600 target badge), and an interactive **ECharts 48-hour steady-state concentration-time curve** with shaded 10–20 mg/L trough zone.
4. **Thai Warfarin** — Dual-mode **INR Auto-Decision Engine** (hold days, Vitamin K guidance, dispensing tablet count) and **Weekly Dose Solver** with a visual 7-day color-coded Thai tablet calendar (2 mg orange, 3 mg blue, 5 mg pink).
5. **IV Prep & HAD** — Thai hospital standard ICU/ER admixture prep sheets (`Withdraw & Replace` vs `Add-on-Top`) and the **Furosemide High-Dose IV Ototoxicity Guardrail** (`max 4 mg/min` for doses ≥ 80 mg).
6. **Scores & Labs** — Interactive **CHA₂DS₂-VASc** & **HAS-BLED** evaluators paired with an ICU/Ward Electrolytes & Acid-Base panel (Payne Corrected Ca, Katz & Hillier Corrected Na, Anion Gap + Figge Corrected AG, Winter's Formula, and Calculated Serum Osmolality).

---

## Running Locally

### 1. Start the Rust API Server (`http://127.0.0.1:8787`)

```powershell
cd rx-pk-studio\server
cargo run
```

### 2. Start the Web Frontend (`http://localhost:5175`)

```powershell
cd rx-pk-studio\web
npm.cmd install
npm.cmd run dev
```

Open **http://localhost:5175/** in your browser.

### Production Frontend Build

```powershell
cd rx-pk-studio\web
npm.cmd run build
```

---

## API Endpoints (`127.0.0.1:8787`)

| Method | Endpoint | Description |
| --- | --- | --- |
| `GET` | `/api/health` | Crate version and engine status |
| `GET` | `/api/verify-suite` | Run all 12 live clinical benchmark cases |
| `POST` | `/api/renal` | Anthropometrics, Cockcroft-Gault, CKD-EPI 2021, De-indexed eGFR |
| `POST` | `/api/vancomycin` | 2-point Sawchuk-Zaske, regimen simulation, and 48h PK curve |
| `POST` | `/api/warfarin/optimize` | Thai Warfarin 7-day combinatorial pill optimizer |
| `POST` | `/api/warfarin/inr` | Warfarin INR auto-decision & dispensing calculator |
| `POST` | `/api/iv-prep/recipe` | Standard Thai ICU/ER IV admixture calculation |
| `POST` | `/api/iv-prep/furosemide` | Furosemide IV ototoxicity rate guardrail |
| `POST` | `/api/scores/afib` | CHA₂DS₂-VASc & HAS-BLED clinical scores |
| `POST` | `/api/labs` | Corrected Ca/Na, Anion Gap, Winter's Formula, Serum Osmolality |
