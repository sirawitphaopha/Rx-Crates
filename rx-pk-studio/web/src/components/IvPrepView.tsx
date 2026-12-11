import { useEffect, useState } from 'react';
import { Syringe, ShieldAlert, CheckCircle2, Droplets } from 'lucide-react';
import { apiPost } from '../api';
import { JsonDrawer } from './JsonDrawer';

interface StandardPrepSheet {
  recipe: string;
  drug_name: string;
  ratio_label: string;
  calculation: {
    drug_amount_needed: number;
    drug_volume_to_draw_ml: number;
    exact_stock_units: number;
    whole_stock_units_to_open: number;
    diluent_to_discard_ml: number;
    diluent_volume_used_ml: number;
    final_total_volume_ml: number;
    final_conc_per_ml: number;
    final_conc_mcg_per_ml: number;
  };
  preferred_diluent: string;
  compatible_diluents: string[];
  preparation_notes: string;
}

interface FurosemideEval {
  dose_mg: number;
  total_volume_ml: number;
  infusion_minutes: number;
  rate_mg_per_min: number;
  pump_rate_ml_per_hr: number;
  min_safe_duration_minutes: number;
  is_safe_rate: boolean;
  clinical_guidance: string;
}

const RECIPES = [
  { id: 'Norepinephrine4In250', label: 'Norepinephrine 4 mg in 250 mL (1:62.5)' },
  { id: 'Norepinephrine8In250', label: 'Norepinephrine 8 mg in 250 mL (Double)' },
  { id: 'AmiodaroneLoading150In100', label: 'Amiodarone Loading 150 mg in 100 mL D5W' },
  { id: 'AmiodaroneMaint900In500', label: 'Amiodarone Maint 900 mg in 500 mL D5W' },
  { id: 'Heparin25000In250', label: 'Heparin 25,000 U in 250 mL (100 U/mL)' },
  { id: 'Morphine1To5In50', label: 'Morphine 10 mg in 50 mL (1:5)' },
  { id: 'Dopamine2To1In250', label: 'Dopamine 500 mg in 250 mL (2:1)' },
  { id: 'RegularInsulin1To1In50', label: 'Regular Insulin 50 U in 50 mL (1:1)' },
  { id: 'Mgso4Loading4gIn100', label: 'MgSO₄ Loading 4 g in 100 mL' },
  { id: 'Octreotide500McgIn50', label: 'Octreotide 500 mcg in 50 mL' },
  { id: 'Omeprazole80In100', label: 'Omeprazole UGIB 80 mg in 100 mL' },
];

export function IvPrepView() {
  const [recipe, setRecipe] = useState('Norepinephrine4In250');
  const [method, setMethod] = useState<'WithdrawAndReplace' | 'AddOnTop'>('WithdrawAndReplace');
  const [sheet, setSheet] = useState<StandardPrepSheet | null>(null);
  const [sheetLat, setSheetLat] = useState<number>();

  // Furosemide guardrail
  const [furoDose, setFuroDose] = useState(250);
  const [furoVol, setFuroVol] = useState(50);
  const [furoMins, setFuroMins] = useState(30);
  const [furoRes, setFuroRes] = useState<FurosemideEval | null>(null);
  const [furoLat, setFuroLat] = useState<number>();

  useEffect(() => {
    apiPost<unknown, StandardPrepSheet>('/api/iv-prep/recipe', { recipe, method }).then((r) => {
      if (r.ok && r.data) {
        setSheet(r.data);
        setSheetLat(r.latency_us);
      }
    });
  }, [recipe, method]);

  useEffect(() => {
    apiPost<unknown, FurosemideEval>('/api/iv-prep/furosemide', {
      dose_mg: furoDose,
      total_volume_ml: furoVol,
      infusion_minutes: furoMins,
      diluent: 'Nss',
    }).then((r) => {
      if (r.ok && r.data) {
        setFuroRes(r.data);
        setFuroLat(r.latency_us);
      }
    });
  }, [furoDose, furoVol, furoMins]);

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white flex items-center gap-2.5">
          <Syringe className="w-6 h-6 text-indigo-500" />
          Thai Hospital IV Prep & High-Alert Guardrails
        </h2>
        <p className="text-sm text-slate-500 dark:text-slate-400">
          คำนวณใบสั่งผสมยาฉีดความเสี่ยงสูงมาตรฐาน ICU/ER พร้อมระบบตรวจความเร็วหยดยา Furosemide ป้องกัน Ototoxicity
        </p>
      </div>

      {/* Section 1: Standard IV Recipe */}
      <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-5">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-4">
          <label className="space-y-1.5 flex-1">
            <span className="text-xs font-semibold text-slate-500">สูตรผสมยาฉีดมาตรฐาน (Standard IV Recipe)</span>
            <select
              value={recipe}
              onChange={(e) => setRecipe(e.target.value)}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2.5 text-sm font-semibold"
            >
              {RECIPES.map((r) => (
                <option key={r.id} value={r.id}>
                  {r.label}
                </option>
              ))}
            </select>
          </label>
          <div className="inline-flex p-1 rounded-xl bg-slate-100 dark:bg-slate-800 shrink-0">
            {[
              ['WithdrawAndReplace', 'ดูดสารน้ำออกก่อนผสม (W&R)'],
              ['AddOnTop', 'เติมทับลงถุง (Add-on-Top)'],
            ].map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => setMethod(id as 'WithdrawAndReplace' | 'AddOnTop')}
                className={`px-3 py-2 rounded-lg text-xs font-bold transition-all cursor-pointer ${
                  method === id
                    ? 'bg-white dark:bg-slate-900 text-indigo-600 dark:text-indigo-300 shadow-xs'
                    : 'text-slate-500'
                }`}
              >
                {label}
              </button>
            ))}
          </div>
        </div>

        {sheet && (
          <div className="space-y-4">
            <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
              <div className="rounded-xl bg-indigo-50/70 dark:bg-indigo-950/30 p-3.5">
                <div className="text-xs text-indigo-600 dark:text-indigo-400 font-semibold">ความเข้มข้นสุทธิ</div>
                <div className="mt-1 text-xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {sheet.calculation.final_conc_mcg_per_ml.toFixed(1)} mcg/mL
                </div>
                <div className="text-[11px] font-mono text-slate-500">
                  ({sheet.calculation.final_conc_per_ml.toFixed(4)} /mL)
                </div>
              </div>
              <div className="rounded-xl bg-slate-50 dark:bg-slate-800/60 p-3.5">
                <div className="text-xs text-slate-500 font-semibold">ดูดตัวยาตั้งต้น</div>
                <div className="mt-1 text-xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {sheet.calculation.drug_volume_to_draw_ml.toFixed(1)} mL
                </div>
                <div className="text-[11px] text-slate-500">
                  เปิดจริง {sheet.calculation.whole_stock_units_to_open} amp/vial
                </div>
              </div>
              <div className="rounded-xl bg-slate-50 dark:bg-slate-800/60 p-3.5">
                <div className="text-xs text-slate-500 font-semibold">ดูดสารน้ำทิ้ง (Discard)</div>
                <div className="mt-1 text-xl font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {sheet.calculation.diluent_to_discard_ml.toFixed(1)} mL
                </div>
                <div className="text-[11px] text-slate-500">
                  ปริมาตรสุทธิ {sheet.calculation.final_total_volume_ml.toFixed(1)} mL
                </div>
              </div>
              <div className="rounded-xl bg-slate-50 dark:bg-slate-800/60 p-3.5">
                <div className="text-xs text-slate-500 font-semibold flex items-center gap-1">
                  <Droplets className="w-3.5 h-3.5 text-sky-500" /> สารน้ำที่แนะนำ
                </div>
                <div className="mt-1 text-xl font-bold text-sky-700 dark:text-sky-300">
                  {sheet.preferred_diluent}
                </div>
                <div className="text-[11px] text-slate-500 truncate">
                  เข้ากันได้: {sheet.compatible_diluents.join(', ')}
                </div>
              </div>
            </div>
            <div className="rounded-xl bg-slate-50 dark:bg-slate-800/50 border border-slate-200/70 dark:border-slate-700/60 p-3.5 text-xs text-slate-700 dark:text-slate-200 leading-relaxed">
              <strong>หมายเหตุการเตรียม:</strong> {sheet.preparation_notes}
            </div>
          </div>
        )}
      </div>

      {/* Section 2: Furosemide Ototoxicity Guardrail */}
      <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-4">
        <div className="text-sm font-bold text-slate-900 dark:text-white flex items-center gap-2">
          <ShieldAlert className="w-5 h-5 text-rose-500" />
          Furosemide High-Dose IV Ototoxicity Guardrail (Max 4 mg/min เมื่อ ≥ 80 mg)
        </div>
        <div className="grid grid-cols-3 gap-4 max-w-xl">
          <label className="space-y-1">
            <span className="text-xs font-semibold text-slate-500">Dose (mg)</span>
            <input
              type="number"
              value={furoDose}
              onChange={(e) => setFuroDose(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-bold"
            />
          </label>
          <label className="space-y-1">
            <span className="text-xs font-semibold text-slate-500">Volume (mL)</span>
            <input
              type="number"
              value={furoVol}
              onChange={(e) => setFuroVol(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-bold"
            />
          </label>
          <label className="space-y-1">
            <span className="text-xs font-semibold text-slate-500">Infusion Time (min)</span>
            <input
              type="number"
              value={furoMins}
              onChange={(e) => setFuroMins(Number(e.target.value))}
              className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-bold"
            />
          </label>
        </div>

        {furoRes && (
          <div
            className={`rounded-2xl border p-4 ${
              furoRes.is_safe_rate
                ? 'border-emerald-300/80 dark:border-emerald-800 bg-emerald-50/70 dark:bg-emerald-950/30'
                : 'border-rose-300/80 dark:border-rose-800 bg-rose-50/70 dark:bg-rose-950/30'
            }`}
          >
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2 font-bold text-sm">
                {furoRes.is_safe_rate ? (
                  <CheckCircle2 className="w-5 h-5 text-emerald-600" />
                ) : (
                  <ShieldAlert className="w-5 h-5 text-rose-600" />
                )}
                <span>
                  {furoRes.is_safe_rate ? 'SAFE INFUSION RATE' : 'UNSAFE — OTOTOXICITY RISK!'}
                </span>
              </div>
              <div className="flex gap-3 text-xs font-mono font-bold">
                <span>Rate: {furoRes.rate_mg_per_min.toFixed(2)} mg/min</span>
                <span>Pump: {furoRes.pump_rate_ml_per_hr.toFixed(1)} mL/hr</span>
                <span>Min Safe: {furoRes.min_safe_duration_minutes.toFixed(1)} min</span>
              </div>
            </div>
            <p className="mt-2 text-xs text-slate-700 dark:text-slate-200 leading-relaxed">
              {furoRes.clinical_guidance}
            </p>
          </div>
        )}
      </div>

      <JsonDrawer data={{ iv_recipe: sheet, furosemide: furoRes }} latencyUs={(sheetLat ?? 0) + (furoLat ?? 0)} />
    </div>
  );
}
