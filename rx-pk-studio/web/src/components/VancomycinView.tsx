import { useEffect, useRef, useState } from 'react';
import * as echarts from 'echarts';
import { LineChart, AlertTriangle, CheckCircle2 } from 'lucide-react';
import { apiPost } from '../api';
import { JsonDrawer } from './JsonDrawer';

interface VancoResponse {
  profile: {
    ke_per_hr: number;
    half_life_hr: number;
    vd_l: number;
    vd_l_per_kg: number;
    clearance_l_per_hr: number;
    extrapolated_cmax: number;
    extrapolated_cmin: number;
    auc_tau: number;
    auc_24: number;
  };
  simulation: {
    predicted_cmax: number;
    predicted_cmin: number;
    predicted_auc_24: number;
    auc24_to_mic_ratio: number;
  };
  curve_48h: Array<{ hour: number; conc_mg_l: number }>;
}

export function VancomycinView({ dark }: { dark: boolean }) {
  const [weight, setWeight] = useState(70);
  const [dose, setDose] = useState(1000);
  const [tInf, setTInf] = useState(1.0);
  const [tau, setTau] = useState(12);
  const [peak, setPeak] = useState(32);
  const [tPeak, setTPeak] = useState(2.0);
  const [trough, setTrough] = useState(12);
  const [tTrough, setTTrough] = useState(11.5);

  const [newDose, setNewDose] = useState(1250);
  const [newTInf, setNewTInf] = useState(1.5);
  const [newTau, setNewTau] = useState(12);
  const [mic, setMic] = useState(1.0);

  const [res, setRes] = useState<VancoResponse | null>(null);
  const [latency, setLatency] = useState<number>();
  const [error, setError] = useState<string | null>(null);

  const chartRef = useRef<HTMLDivElement | null>(null);
  const chartInst = useRef<echarts.ECharts | null>(null);

  useEffect(() => {
    const run = async () => {
      setError(null);
      const out = await apiPost<unknown, VancoResponse>('/api/vancomycin', {
        weight_kg: weight,
        height_cm: 170,
        age_years: 55,
        sex: 'male',
        dose_mg: dose,
        infusion_hr: tInf,
        interval_hr: tau,
        peak_mg_l: peak,
        peak_time_hr: tPeak,
        trough_mg_l: trough,
        trough_time_hr: tTrough,
        new_dose_mg: newDose,
        new_infusion_hr: newTInf,
        new_interval_hr: newTau,
        mic_mg_l: mic,
      });
      if (out.ok && out.data) {
        setRes(out.data);
        setLatency(out.latency_us);
      } else {
        setError(out.error ?? 'Error');
      }
    };
    run();
  }, [weight, dose, tInf, tau, peak, tPeak, trough, tTrough, newDose, newTInf, newTau, mic]);

  useEffect(() => {
    if (!chartRef.current || !res) return;
    if (!chartInst.current) {
      chartInst.current = echarts.init(chartRef.current);
    }
    const textColor = dark ? '#cbd5e1' : '#475569';
    const gridColor = dark ? '#1e293b' : '#e2e8f0';

    chartInst.current.setOption({
      backgroundColor: 'transparent',
      tooltip: {
        trigger: 'axis',
        formatter: (params: unknown) => {
          const arr = params as Array<{ data: [number, number] }>;
          if (!arr?.[0]) return '';
          const [h, c] = arr[0].data;
          return `<div style="font-family:monospace"><strong>t = ${h.toFixed(2)} hr</strong><br/>Conc: <b>${c.toFixed(2)} mg/L</b></div>`;
        },
      },
      grid: { left: 52, right: 24, top: 38, bottom: 42 },
      xAxis: {
        type: 'value',
        name: 'Time (hours)',
        nameLocation: 'middle',
        nameGap: 26,
        min: 0,
        max: 48,
        interval: 6,
        axisLabel: { color: textColor },
        nameTextStyle: { color: textColor },
        splitLine: { lineStyle: { color: gridColor } },
      },
      yAxis: {
        type: 'value',
        name: 'Conc (mg/L)',
        axisLabel: { color: textColor },
        nameTextStyle: { color: textColor },
        splitLine: { lineStyle: { color: gridColor } },
      },
      series: [
        {
          name: 'Vancomycin',
          type: 'line',
          smooth: false,
          showSymbol: false,
          data: res.curve_48h.map((pt) => [pt.hour, pt.conc_mg_l]),
          lineStyle: { width: 2.5, color: '#6366f1' },
          areaStyle: {
            color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
              { offset: 0, color: 'rgba(99, 102, 241, 0.35)' },
              { offset: 1, color: 'rgba(99, 102, 241, 0.02)' },
            ]),
          },
          markArea: {
            silent: true,
            itemStyle: { color: 'rgba(16, 185, 129, 0.12)' },
            data: [[{ yAxis: 10, name: 'Target Trough 10–20' }, { yAxis: 20 }]],
          },
        },
      ],
    });

    const onResize = () => chartInst.current?.resize();
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, [res, dark]);

  useEffect(() => {
    return () => {
      chartInst.current?.dispose();
      chartInst.current = null;
    };
  }, []);

  const aucRatio = res?.simulation.auc24_to_mic_ratio ?? 0;
  const aucStatus =
    aucRatio >= 400 && aucRatio <= 600
      ? { label: 'Optimal (400–600)', ok: true, cls: 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300' }
      : aucRatio < 400
        ? { label: 'Subtherapeutic (< 400)', ok: false, cls: 'bg-amber-500/15 text-amber-700 dark:text-amber-300' }
        : { label: 'Nephrotoxicity Risk (> 600)', ok: false, cls: 'bg-rose-500/15 text-rose-700 dark:text-rose-300' };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white flex items-center gap-2.5">
          <LineChart className="w-6 h-6 text-indigo-500" />
          Vancomycin 2-Point Sawchuk-Zaske PK Simulator
        </h2>
        <p className="text-sm text-slate-500 dark:text-slate-400">
          วิเคราะห์ค่า Ke, t½, Vd, CL จากระดับยา Peak/Trough จริง และจำลองกราฟระดับยา 48 ชั่วโมง (AUC₂₄/MIC)
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {/* Current Observed Regimen */}
        <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-3">
          <div className="text-xs font-bold uppercase tracking-wider text-slate-500">
            1. ข้อมูลมื้อยาเดิม & ระดับยาที่เจาะได้ (Two-Point Steady State)
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
            {[
              ['น้ำหนัก (kg)', weight, setWeight, 1],
              ['Dose (mg)', dose, setDose, 250],
              ['t_inf (hr)', tInf, setTInf, 0.5],
              ['τ Interval (hr)', tau, setTau, 2],
              ['Peak (mg/L)', peak, setPeak, 1],
              ['t_peak (hr)', tPeak, setTPeak, 0.5],
              ['Trough (mg/L)', trough, setTrough, 0.5],
              ['t_trough (hr)', tTrough, setTTrough, 0.5],
            ].map(([label, val, setter, step]) => (
              <label key={label as string} className="space-y-1">
                <span className="text-[11px] font-semibold text-slate-500">{label as string}</span>
                <input
                  type="number"
                  step={step as number}
                  value={val as number}
                  onChange={(e) => (setter as (n: number) => void)(Number(e.target.value))}
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-2.5 py-1.5 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
                />
              </label>
            ))}
          </div>
        </div>

        {/* Proposed New Regimen */}
        <div className="rounded-2xl border border-indigo-200/80 dark:border-indigo-900/60 bg-indigo-50/40 dark:bg-indigo-950/20 p-5 shadow-xs space-y-3">
          <div className="text-xs font-bold uppercase tracking-wider text-indigo-600 dark:text-indigo-400">
            2. จำลองขนาดยาใหม่ (Regimen Simulator)
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
            {[
              ['New Dose (mg)', newDose, setNewDose, 250],
              ['New t_inf (hr)', newTInf, setNewTInf, 0.5],
              ['New τ (hr)', newTau, setNewTau, 2],
              ['MIC (mg/L)', mic, setMic, 0.5],
            ].map(([label, val, setter, step]) => (
              <label key={label as string} className="space-y-1">
                <span className="text-[11px] font-semibold text-indigo-700 dark:text-indigo-300">{label as string}</span>
                <input
                  type="number"
                  step={step as number}
                  value={val as number}
                  onChange={(e) => (setter as (n: number) => void)(Number(e.target.value))}
                  className="w-full rounded-xl border border-indigo-200 dark:border-indigo-800 bg-white dark:bg-slate-900 px-2.5 py-1.5 text-sm font-mono font-semibold focus:outline-none focus:ring-2 focus:ring-indigo-500"
                />
              </label>
            ))}
          </div>
          {res && (
            <div className="pt-2 flex flex-wrap items-center justify-between gap-3 border-t border-indigo-200/60 dark:border-indigo-900/50">
              <div>
                <div className="text-xs text-slate-500">Predicted AUC₂₄ / MIC</div>
                <div className="text-2xl font-bold font-mono tabular-nums text-indigo-700 dark:text-indigo-300">
                  {res.simulation.auc24_to_mic_ratio.toFixed(1)}
                </div>
              </div>
              <span className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-bold ${aucStatus.cls}`}>
                {aucStatus.ok ? <CheckCircle2 className="w-4 h-4" /> : <AlertTriangle className="w-4 h-4" />}
                {aucStatus.label}
              </span>
            </div>
          )}
        </div>
      </div>

      {error && (
        <div className="rounded-2xl border border-rose-200 bg-rose-50 dark:bg-rose-950/40 p-4 text-sm text-rose-700 dark:text-rose-300">
          {error}
        </div>
      )}

      {res && (
        <>
          <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
            {[
              ['Ke', `${res.profile.ke_per_hr.toFixed(4)} hr⁻¹`],
              ['Half-life (t½)', `${res.profile.half_life_hr.toFixed(2)} hr`],
              ['Vd', `${res.profile.vd_l.toFixed(1)} L (${res.profile.vd_l_per_kg.toFixed(2)} L/kg)`],
              ['Clearance', `${res.profile.clearance_l_per_hr.toFixed(2)} L/hr`],
              ['Sim Cmax', `${res.simulation.predicted_cmax.toFixed(1)} mg/L`],
              ['Sim Cmin (Trough)', `${res.simulation.predicted_cmin.toFixed(1)} mg/L`],
            ].map(([k, v]) => (
              <div key={k} className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-4 shadow-xs">
                <div className="text-xs text-slate-500">{k}</div>
                <div className="mt-1 text-base font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                  {v}
                </div>
              </div>
            ))}
          </div>

          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
            <div className="flex items-center justify-between mb-3">
              <div className="text-sm font-bold text-slate-800 dark:text-slate-100">
                48-Hour Steady-State Concentration-Time Curve (Simulated Regimen)
              </div>
              <span className="text-xs text-emerald-600 dark:text-emerald-400 font-medium">
                แถบสีเขียว = Trough Zone 10–20 mg/L
              </span>
            </div>
            <div ref={chartRef} className="w-full h-72" />
          </div>

          <JsonDrawer data={{ profile: res.profile, simulation: res.simulation }} latencyUs={latency} />
        </>
      )}
    </div>
  );
}
