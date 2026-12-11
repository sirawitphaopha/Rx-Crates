import { useEffect, useState } from 'react';
import { HeartPulse, FlaskConical } from 'lucide-react';
import { apiPost } from '../api';
import { JsonDrawer } from './JsonDrawer';

interface AfibRes {
  cha2ds2_vasc: {
    score: number;
    estimated_annual_stroke_risk_percent: number;
    anticoagulation_recommended: boolean;
    clinical_guidance: string;
  };
  has_bled: {
    score: number;
    high_bleeding_risk: boolean;
    clinical_guidance: string;
  };
}

interface LabsRes {
  corrected_calcium: { corrected_ca_mg_dl: number; corrected_ca_mmol_l: number };
  corrected_sodium_katz: { corrected_na_meq_l: number };
  corrected_sodium_hillier: { corrected_na_meq_l: number };
  anion_gap: {
    raw_anion_gap: number;
    corrected_anion_gap: number | null;
    delta_delta_ratio: number | null;
    delta_delta_interpretation: string | null;
  };
  winters: { expected_paco2_min_mmhg: number; expected_paco2_max_mmhg: number };
  osmolality: { calculated_osmolality_mosm_kg: number; osmolar_gap_mosm_kg: number | null };
}

export function ScoresLabsView() {
  // CHA2DS2-VASc
  const [chads, setChads] = useState({
    chf: true,
    hypertension: true,
    age_years: 76,
    diabetes: false,
    prior_stroke_tia_te: false,
    vascular_disease: false,
    is_female: true,
  });

  // HAS-BLED
  const [bled, setBled] = useState({
    uncontrolled_hypertension: true,
    abnormal_renal_function: false,
    abnormal_liver_function: false,
    prior_stroke: false,
    bleeding_history_or_predisposition: false,
    labile_inr: true,
    elderly_over_65: true,
    concomitant_antiplatelet_or_nsaid: false,
    alcohol_excess: false,
  });

  const [afibRes, setAfibRes] = useState<AfibRes | null>(null);
  const [afibLat, setAfibLat] = useState<number>();

  // Labs
  const [labs, setLabs] = useState({
    measured_ca_mg_dl: 7.6,
    albumin_g_dl: 2.5,
    measured_na_meq_l: 128,
    glucose_mg_dl: 600,
    cl_meq_l: 92,
    hco3_meq_l: 14,
    bun_mg_dl: 28,
  });
  const [labsRes, setLabsRes] = useState<LabsRes | null>(null);
  const [labsLat, setLabsLat] = useState<number>();

  useEffect(() => {
    apiPost<unknown, AfibRes>('/api/scores/afib', { cha2ds2_vasc: chads, has_bled: bled }).then((r) => {
      if (r.ok && r.data) {
        setAfibRes(r.data);
        setAfibLat(r.latency_us);
      }
    });
  }, [chads, bled]);

  useEffect(() => {
    apiPost<unknown, LabsRes>('/api/labs', { ...labs, measured_osm: null }).then((r) => {
      if (r.ok && r.data) {
        setLabsRes(r.data);
        setLabsLat(r.latency_us);
      }
    });
  }, [labs]);

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white flex items-center gap-2.5">
          <HeartPulse className="w-6 h-6 text-indigo-500" />
          AFib Clinical Scores & Acid-Base Labs
        </h2>
        <p className="text-sm text-slate-500 dark:text-slate-400">
          ประเมินความเสี่ยง Stroke (CHA₂DS₂-VASc) คู่กับความเสี่ยงเลือดออก (HAS-BLED) และปรับแก้ค่าแล็บ ICU/Ward
        </p>
      </div>

      {/* AFib Scores */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-4">
          <div className="flex items-center justify-between">
            <h3 className="font-bold text-slate-900 dark:text-white">CHA₂DS₂-VASc Score</h3>
            {afibRes && (
              <span className="px-3 py-1 rounded-full text-sm font-mono font-bold bg-indigo-600 text-white">
                Score {afibRes.cha2ds2_vasc.score} ({afibRes.cha2ds2_vasc.estimated_annual_stroke_risk_percent}%/yr)
              </span>
            )}
          </div>
          <div className="grid grid-cols-2 gap-2 text-xs">
            {[
              ['chf', 'CHF / LV Dysfunction (+1)'],
              ['hypertension', 'Hypertension (+1)'],
              ['diabetes', 'Diabetes Mellitus (+1)'],
              ['prior_stroke_tia_te', 'Prior Stroke/TIA/TE (+2)'],
              ['vascular_disease', 'Vascular Disease (+1)'],
              ['is_female', 'Female Sex (+1)'],
            ].map(([key, label]) => (
              <label
                key={key}
                className="flex items-center gap-2 rounded-xl border border-slate-200/80 dark:border-slate-800 px-3 py-2 cursor-pointer hover:bg-slate-50 dark:hover:bg-slate-800/50"
              >
                <input
                  type="checkbox"
                  checked={chads[key as keyof typeof chads] as boolean}
                  onChange={(e) => setChads((s) => ({ ...s, [key]: e.target.checked }))}
                  className="accent-indigo-600"
                />
                <span className="font-medium">{label}</span>
              </label>
            ))}
          </div>
          <label className="flex items-center gap-3 text-xs font-semibold text-slate-500">
            <span>อายุ (ปี):</span>
            <input
              type="number"
              value={chads.age_years}
              onChange={(e) => setChads((s) => ({ ...s, age_years: Number(e.target.value) }))}
              className="w-24 rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-1.5 font-mono font-bold text-slate-900 dark:text-white"
            />
            <span className="text-[11px] text-slate-400">(65–74 = +1, ≥75 = +2)</span>
          </label>
          {afibRes && (
            <div className="rounded-xl bg-indigo-50/70 dark:bg-indigo-950/30 p-3 text-xs text-slate-700 dark:text-slate-200 leading-relaxed">
              {afibRes.cha2ds2_vasc.clinical_guidance}
            </div>
          )}
        </div>

        <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-4">
          <div className="flex items-center justify-between">
            <h3 className="font-bold text-slate-900 dark:text-white">HAS-BLED Score</h3>
            {afibRes && (
              <span
                className={`px-3 py-1 rounded-full text-sm font-mono font-bold ${
                  afibRes.has_bled.high_bleeding_risk
                    ? 'bg-rose-600 text-white'
                    : 'bg-emerald-600 text-white'
                }`}
              >
                Score {afibRes.has_bled.score} {afibRes.has_bled.high_bleeding_risk ? '(High Risk)' : '(Low-Mod)'}
              </span>
            )}
          </div>
          <div className="grid grid-cols-2 gap-2 text-xs">
            {[
              ['uncontrolled_hypertension', 'Uncontrolled HTN'],
              ['abnormal_renal_function', 'Abnormal Renal'],
              ['abnormal_liver_function', 'Abnormal Liver'],
              ['prior_stroke', 'Prior Stroke'],
              ['bleeding_history_or_predisposition', 'Bleeding History'],
              ['labile_inr', 'Labile INR'],
              ['elderly_over_65', 'Elderly (> 65y)'],
              ['concomitant_antiplatelet_or_nsaid', 'Antiplatelet / NSAID'],
              ['alcohol_excess', 'Alcohol Excess'],
            ].map(([key, label]) => (
              <label
                key={key}
                className="flex items-center gap-2 rounded-xl border border-slate-200/80 dark:border-slate-800 px-3 py-2 cursor-pointer hover:bg-slate-50 dark:hover:bg-slate-800/50"
              >
                <input
                  type="checkbox"
                  checked={bled[key as keyof typeof bled]}
                  onChange={(e) => setBled((s) => ({ ...s, [key]: e.target.checked }))}
                  className="accent-rose-600"
                />
                <span className="font-medium">{label}</span>
              </label>
            ))}
          </div>
          {afibRes && (
            <div className="rounded-xl bg-rose-50/70 dark:bg-rose-950/30 p-3 text-xs text-slate-700 dark:text-slate-200 leading-relaxed">
              {afibRes.has_bled.clinical_guidance}
            </div>
          )}
        </div>
      </div>

      {/* Clinical Labs Panel */}
      <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-4">
        <div className="text-sm font-bold text-slate-900 dark:text-white flex items-center gap-2">
          <FlaskConical className="w-5 h-5 text-indigo-500" />
          ICU / Ward Electrolytes & Acid-Base Verifier
        </div>
        <div className="grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-7 gap-3">
          {[
            ['measured_na_meq_l', 'Na⁺ (mEq/L)'],
            ['cl_meq_l', 'Cl⁻ (mEq/L)'],
            ['hco3_meq_l', 'HCO₃⁻ (mEq/L)'],
            ['glucose_mg_dl', 'Glucose (mg/dL)'],
            ['bun_mg_dl', 'BUN (mg/dL)'],
            ['measured_ca_mg_dl', 'Ca²⁺ (mg/dL)'],
            ['albumin_g_dl', 'Albumin (g/dL)'],
          ].map(([key, label]) => (
            <label key={key} className="space-y-1">
              <span className="text-[11px] font-semibold text-slate-500">{label}</span>
              <input
                type="number"
                step="0.1"
                value={labs[key as keyof typeof labs]}
                onChange={(e) => setLabs((s) => ({ ...s, [key]: Number(e.target.value) }))}
                className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-2.5 py-1.5 text-sm font-mono font-bold"
              />
            </label>
          ))}
        </div>

        {labsRes && (
          <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3 pt-2">
            {[
              ['Corrected Ca (Payne)', `${labsRes.corrected_calcium.corrected_ca_mg_dl.toFixed(2)} mg/dL`],
              ['Corr Na (Katz)', `${labsRes.corrected_sodium_katz.corrected_na_meq_l.toFixed(1)} mEq/L`],
              ['Corr Na (Hillier)', `${labsRes.corrected_sodium_hillier.corrected_na_meq_l.toFixed(1)} mEq/L`],
              ['Anion Gap (Raw / Figge)', `${labsRes.anion_gap.raw_anion_gap.toFixed(1)} / ${labsRes.anion_gap.corrected_anion_gap?.toFixed(1) ?? '—'}`],
              ["Winter's PaCO₂", `${labsRes.winters.expected_paco2_min_mmhg.toFixed(1)}–${labsRes.winters.expected_paco2_max_mmhg.toFixed(1)} mmHg`],
              ['Calc Osmolality', `${labsRes.osmolality.calculated_osmolality_mosm_kg.toFixed(1)} mOsm/kg`],
            ].map(([k, v]) => (
              <div key={k} className="rounded-xl bg-slate-50 dark:bg-slate-800/60 p-3">
                <div className="text-[11px] text-slate-500">{k}</div>
                <div className="mt-1 text-sm font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {v}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      <JsonDrawer data={{ afib: afibRes, labs: labsRes }} latencyUs={(afibLat ?? 0) + (labsLat ?? 0)} />
    </div>
  );
}
