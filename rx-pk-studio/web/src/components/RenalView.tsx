import { useEffect, useState } from 'react';
import { Activity, Scale, Calculator, UserCheck } from 'lucide-react';
import { apiPost } from '../api';
import { JsonDrawer } from './JsonDrawer';

interface RenalResponse {
  anthropometrics: {
    bmi: number;
    ibw_devine_kg: number | null;
    abw_kg: number | null;
    lbw_janmahasatian_kg: number | null;
    bsa_mosteller_m2: number;
    bsa_dubois_m2: number;
  };
  cockcroft_gault: {
    crcl_ml_min: number;
    weight_used: Record<string, number>;
    rationale?: string;
  };
  ckd_epi_2021_cr: number;
  ckd_epi_2021_cr_cys: number | null;
  deindexed_egfr_ml_min: number | null;
}

const PRESETS = [
  { label: 'ผู้ใหญ่ปกติ (70 kg)', age: 45, sex: 'female', wt: 60, ht: 165, scr: 0.7, cys: '' },
  { label: 'ผู้ป่วยอ้วน (110 kg → AdjBW)', age: 62, sex: 'male', wt: 110, ht: 175, scr: 1.2, cys: '1.1' },
  { label: 'ผู้สูงอายุผอม (44 kg → Actual)', age: 78, sex: 'female', wt: 44, ht: 158, scr: 0.9, cys: '1.4' },
];

export function RenalView() {
  const [age, setAge] = useState(62);
  const [sex, setSex] = useState<'male' | 'female'>('male');
  const [wt, setWt] = useState(110);
  const [ht, setHt] = useState(175);
  const [scr, setScr] = useState(1.2);
  const [cys, setCys] = useState('1.1');

  const [res, setRes] = useState<RenalResponse | null>(null);
  const [latency, setLatency] = useState<number>();
  const [error, setError] = useState<string | null>(null);

  const calculate = async () => {
    setError(null);
    const out = await apiPost<unknown, RenalResponse>('/api/renal', {
      age_years: age,
      sex,
      weight_kg: wt,
      height_cm: ht,
      scr_mg_dl: scr,
      cystatin_c_mg_l: cys.trim() ? Number(cys) : null,
    });
    if (out.ok && out.data) {
      setRes(out.data);
      setLatency(out.latency_us);
    } else {
      setError(out.error ?? 'Error');
    }
  };

  useEffect(() => {
    calculate();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [age, sex, wt, ht, scr, cys]);

  const weightUsedLabel = res
    ? Object.entries(res.cockcroft_gault.weight_used)
        .map(([k, v]) => `${k} (${typeof v === 'number' ? v.toFixed(1) : JSON.stringify(v)} kg)`)
        .join(', ')
    : '—';

  const stageInfo = (egfr: number) => {
    if (egfr >= 90) return { stage: 'G1 (Normal)', color: 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300' };
    if (egfr >= 60) return { stage: 'G2 (Mildly Decreased)', color: 'bg-sky-500/15 text-sky-700 dark:text-sky-300' };
    if (egfr >= 45) return { stage: 'G3a (Mild-Mod)', color: 'bg-amber-500/15 text-amber-700 dark:text-amber-300' };
    if (egfr >= 30) return { stage: 'G3b (Mod-Severe)', color: 'bg-orange-500/15 text-orange-700 dark:text-orange-300' };
    if (egfr >= 15) return { stage: 'G4 (Severely Decreased)', color: 'bg-rose-500/15 text-rose-700 dark:text-rose-300' };
    return { stage: 'G5 (Kidney Failure)', color: 'bg-rose-600 text-white' };
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white flex items-center gap-2.5">
            <Activity className="w-6 h-6 text-indigo-500" />
            Renal Function & Anthropometrics
          </h2>
          <p className="text-sm text-slate-500 dark:text-slate-400">
            คำนวณ Cockcroft-Gault (เลือกน้ำหนักอัตโนมัติ), CKD-EPI 2021 (Cr / Cr-Cys), De-indexed eGFR และ IBW/AdjBW/LBW/BSA
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          {PRESETS.map((p) => (
            <button
              key={p.label}
              type="button"
              onClick={() => {
                setAge(p.age);
                setSex(p.sex as 'male' | 'female');
                setWt(p.wt);
                setHt(p.ht);
                setScr(p.scr);
                setCys(p.cys);
              }}
              className="px-3 py-1.5 rounded-xl text-xs font-semibold bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-800 hover:border-indigo-400 text-slate-700 dark:text-slate-200 transition-colors cursor-pointer"
            >
              {p.label}
            </button>
          ))}
        </div>
      </div>

      {/* Inputs Card */}
      <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
        <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
          <label className="space-y-1.5">
            <span className="text-xs font-semibold text-slate-500">เพศ (Sex)</span>
            <div className="grid grid-cols-2 gap-1 p-1 rounded-xl bg-slate-100 dark:bg-slate-800">
              {(['male', 'female'] as const).map((s) => (
                <button
                  key={s}
                  type="button"
                  onClick={() => setSex(s)}
                  className={`py-1.5 rounded-lg text-xs font-bold transition-all cursor-pointer ${
                    sex === s
                      ? 'bg-white dark:bg-slate-700 text-indigo-600 dark:text-indigo-300 shadow-xs'
                      : 'text-slate-500'
                  }`}
                >
                  {s === 'male' ? 'ชาย' : 'หญิง'}
                </button>
              ))}
            </div>
          </label>

          <label className="space-y-1.5">
            <span className="text-xs font-semibold text-slate-500">อายุ (ปี)</span>
            <input
              type="number"
              value={age}
              onChange={(e) => setAge(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
            />
          </label>

          <label className="space-y-1.5">
            <span className="text-xs font-semibold text-slate-500">น้ำหนัก (kg)</span>
            <input
              type="number"
              step="0.5"
              value={wt}
              onChange={(e) => setWt(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
            />
          </label>

          <label className="space-y-1.5">
            <span className="text-xs font-semibold text-slate-500">ส่วนสูง (cm)</span>
            <input
              type="number"
              step="0.5"
              value={ht}
              onChange={(e) => setHt(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
            />
          </label>

          <label className="space-y-1.5">
            <span className="text-xs font-semibold text-slate-500">SCr (mg/dL)</span>
            <input
              type="number"
              step="0.1"
              value={scr}
              onChange={(e) => setScr(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
            />
          </label>

          <label className="space-y-1.5">
            <span className="text-xs font-semibold text-slate-500">Cystatin-C (mg/L)</span>
            <input
              type="number"
              step="0.1"
              placeholder="Optional"
              value={cys}
              onChange={(e) => setCys(e.target.value)}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
            />
          </label>
        </div>
      </div>

      {error && (
        <div className="rounded-2xl border border-rose-200 bg-rose-50 dark:bg-rose-950/40 p-4 text-sm text-rose-700 dark:text-rose-300">
          {error}
        </div>
      )}

      {res && (
        <>
          {/* Primary Renal KPI Cards */}
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
            <div className="rounded-2xl border border-indigo-200/80 dark:border-indigo-900/60 bg-gradient-to-br from-indigo-50/80 to-white dark:from-indigo-950/30 dark:to-slate-900 p-5 shadow-xs">
              <div className="text-xs font-semibold text-indigo-600 dark:text-indigo-400 flex items-center gap-1.5">
                <Calculator className="w-4 h-4" /> Cockcroft-Gault CrCl
              </div>
              <div className="mt-2 flex items-baseline gap-1.5">
                <span className="text-3xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {res.cockcroft_gault.crcl_ml_min.toFixed(1)}
                </span>
                <span className="text-xs text-slate-500">mL/min</span>
              </div>
              <div className="mt-2 text-xs text-slate-600 dark:text-slate-300 flex items-center gap-1">
                <UserCheck className="w-3.5 h-3.5 text-indigo-500 shrink-0" />
                <span className="truncate">{weightUsedLabel}</span>
              </div>
            </div>

            <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
              <div className="text-xs font-semibold text-slate-500">CKD-EPI 2021 (Cr)</div>
              <div className="mt-2 flex items-baseline gap-1.5">
                <span className="text-3xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {res.ckd_epi_2021_cr.toFixed(1)}
                </span>
                <span className="text-xs text-slate-500">mL/min/1.73m²</span>
              </div>
              <span className={`inline-block mt-2 px-2.5 py-0.5 rounded-full text-xs font-bold ${stageInfo(res.ckd_epi_2021_cr).color}`}>
                {stageInfo(res.ckd_epi_2021_cr).stage}
              </span>
            </div>

            <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
              <div className="text-xs font-semibold text-slate-500">CKD-EPI 2021 (Cr-CysC)</div>
              <div className="mt-2 flex items-baseline gap-1.5">
                <span className="text-3xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {res.ckd_epi_2021_cr_cys ? res.ckd_epi_2021_cr_cys.toFixed(1) : '—'}
                </span>
                <span className="text-xs text-slate-500">mL/min/1.73m²</span>
              </div>
              <div className="mt-2 text-xs text-slate-400">
                {res.ckd_epi_2021_cr_cys ? 'แม่นยำสูงสุด (Combined)' : 'กรอก Cystatin-C เพื่อคำนวณ'}
              </div>
            </div>

            <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
              <div className="text-xs font-semibold text-slate-500">De-indexed eGFR</div>
              <div className="mt-2 flex items-baseline gap-1.5">
                <span className="text-3xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {res.deindexed_egfr_ml_min ? res.deindexed_egfr_ml_min.toFixed(1) : '—'}
                </span>
                <span className="text-xs text-slate-500">mL/min</span>
              </div>
              <div className="mt-2 text-xs text-slate-400">ปรับตาม BSA จริงสำหรับปรับขนาดยา</div>
            </div>
          </div>

          {/* Anthropometrics Strip */}
          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
            <div className="text-sm font-bold text-slate-800 dark:text-slate-100 flex items-center gap-2 mb-4">
              <Scale className="w-4 h-4 text-indigo-500" />
              ดัชนีร่างกายและน้ำหนักอ้างอิง (Anthropometrics)
            </div>
            <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-4">
              {[
                { label: 'BMI', val: `${res.anthropometrics.bmi.toFixed(1)} kg/m²` },
                { label: 'IBW (Devine)', val: res.anthropometrics.ibw_devine_kg ? `${res.anthropometrics.ibw_devine_kg.toFixed(1)} kg` : '—' },
                { label: 'AdjBW (0.4)', val: res.anthropometrics.abw_kg ? `${res.anthropometrics.abw_kg.toFixed(1)} kg` : '—' },
                { label: 'LBW (Janmahasatian)', val: res.anthropometrics.lbw_janmahasatian_kg ? `${res.anthropometrics.lbw_janmahasatian_kg.toFixed(1)} kg` : '—' },
                { label: 'BSA (Mosteller)', val: `${res.anthropometrics.bsa_mosteller_m2.toFixed(2)} m²` },
                { label: 'BSA (DuBois)', val: `${res.anthropometrics.bsa_dubois_m2.toFixed(2)} m²` },
              ].map((item) => (
                <div key={item.label} className="rounded-xl bg-slate-50 dark:bg-slate-800/60 p-3">
                  <div className="text-xs text-slate-500">{item.label}</div>
                  <div className="mt-1 text-base font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                    {item.val}
                  </div>
                </div>
              ))}
            </div>
          </div>

          <JsonDrawer data={res} latencyUs={latency} />
        </>
      )}
    </div>
  );
}
