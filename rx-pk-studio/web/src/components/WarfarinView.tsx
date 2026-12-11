import { useEffect, useState } from 'react';
import { Pill, AlertOctagon, CalendarDays, Sparkles } from 'lucide-react';
import { apiPost } from '../api';
import { JsonDrawer } from './JsonDrawer';

interface DailyPillSlot {
  day: string;
  strength_mg: number;
  tablets: number;
  dose_mg: number;
}

interface WeeklyRegimenPlan {
  tablet_strength_mg: number;
  secondary_strength_mg: number | null;
  schedule: DailyPillSlot[];
  achieved_weekly_mg: number;
  target_weekly_mg: number;
  deviation_percent: number;
  half_split_days: number;
  quarter_split_days: number;
  skip_days: number;
  daily_dose_spread_mg: number;
  total_tablets_per_week: number;
  penalty_score: number;
}

interface WarfarinInrRec {
  current_inr: number;
  target_inr_range: [number, number];
  action: string;
  recommended_percent_range: [number, number];
  hold_doses_days: number;
  vitamin_k_guidance: string | null;
  recommended_regimen: WeeklyRegimenPlan;
  actual_percent_change: number;
  next_inr_recheck_schedule: string;
  dispensing_tablets_needed: number;
  dispensing_days: number;
  clinical_rationale: string;
}

const DAY_TH: Record<string, string> = {
  Mon: 'จ.',
  Tue: 'อ.',
  Wed: 'พ.',
  Thu: 'พฤ.',
  Fri: 'ศ.',
  Sat: 'ส.',
  Sun: 'อา.',
};

function pillColor(strength: number) {
  if (strength === 2) return 'bg-orange-500 text-white ring-orange-300';
  if (strength === 3) return 'bg-sky-500 text-white ring-sky-300';
  if (strength === 5) return 'bg-pink-500 text-white ring-pink-300';
  return 'bg-indigo-500 text-white ring-indigo-300';
}

function pillColorName(strength: number) {
  if (strength === 2) return 'ส้ม (2 mg)';
  if (strength === 3) return 'ฟ้า (3 mg)';
  if (strength === 5) return 'ชมพู (5 mg)';
  return `${strength} mg`;
}

function SevenDayCalendar({ plan }: { plan: WeeklyRegimenPlan }) {
  return (
    <div className="grid grid-cols-7 gap-2">
      {plan.schedule.map((slot) => (
        <div
          key={slot.day}
          className={`rounded-2xl border p-3 text-center transition-all ${
            slot.tablets === 0
              ? 'border-dashed border-slate-300 dark:border-slate-700 bg-slate-50/70 dark:bg-slate-800/30 opacity-75'
              : 'border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 shadow-xs'
          }`}
        >
          <div className="text-xs font-bold text-slate-500">{DAY_TH[slot.day] ?? slot.day}</div>
          <div className="my-2.5 flex flex-col items-center justify-center min-h-10">
            {slot.tablets === 0 ? (
              <span className="text-[11px] font-semibold text-slate-400">หยุดยา</span>
            ) : (
              <div
                className={`inline-flex items-center justify-center w-9 h-9 rounded-full text-xs font-bold shadow-xs ring-2 ${pillColor(slot.strength_mg)}`}
              >
                {slot.tablets}
              </div>
            )}
          </div>
          <div className="text-xs font-mono font-bold text-slate-800 dark:text-slate-100">
            {slot.dose_mg.toFixed(1)} mg
          </div>
          {slot.tablets > 0 && (
            <div className="text-[10px] text-slate-400 mt-0.5">{slot.strength_mg}mg × {slot.tablets}</div>
          )}
        </div>
      ))}
    </div>
  );
}

export function WarfarinView() {
  const [mode, setMode] = useState<'inr' | 'optimizer'>('inr');

  // INR mode
  const [currentInr, setCurrentInr] = useState(5.2);
  const [targetInr, setTargetInr] = useState<'Standard2_0To3_0' | 'MechanicalValve2_5To3_5'>('Standard2_0To3_0');
  const [currentWeekly, setCurrentWeekly] = useState(21);
  const [bleeding, setBleeding] = useState<'None' | 'MinorBleeding' | 'MajorOrLifeThreateningBleeding'>('None');
  const [followupDays, setFollowupDays] = useState(14);
  const [inrRec, setInrRec] = useState<WarfarinInrRec | null>(null);

  // Optimizer mode
  const [targetWeekly, setTargetWeekly] = useState(18);
  const [allowHalf, setAllowHalf] = useState(true);
  const [preferWeekend, setPreferWeekend] = useState(false);
  const [plans, setPlans] = useState<WeeklyRegimenPlan[]>([]);

  const [latency, setLatency] = useState<number>();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    const run = async () => {
      if (mode === 'inr') {
        if (!Number.isFinite(currentInr) || currentInr <= 0 || !Number.isFinite(currentWeekly) || currentWeekly <= 0) {
          return;
        }
        setError(null);
        const out = await apiPost<unknown, WarfarinInrRec>('/api/warfarin/inr', {
          current_inr: currentInr,
          target_inr: targetInr,
          current_weekly_mg: currentWeekly,
          bleeding_status: bleeding,
          has_reversible_transient_cause: false,
          followup_days: followupDays > 0 ? followupDays : 14,
        });
        if (cancelled) return;
        if (out.ok && out.data) {
          setError(null);
          setInrRec(out.data);
          setLatency(out.latency_us);
        } else {
          setError(out.error ?? 'Error');
        }
      } else {
        if (!Number.isFinite(targetWeekly) || targetWeekly <= 0) {
          return;
        }
        setError(null);
        const out = await apiPost<unknown, { plans: WeeklyRegimenPlan[] }>('/api/warfarin/optimize', {
          target_weekly_mg: targetWeekly,
          allow_half_tablets: allowHalf,
          prefer_weekend_special_days: preferWeekend,
          top_n: 3,
        });
        if (cancelled) return;
        if (out.ok && out.data) {
          setError(null);
          setPlans(out.data.plans);
          setLatency(out.latency_us);
        } else {
          setError(out.error ?? 'Error');
        }
      }
    };
    run();
    return () => {
      cancelled = true;
    };
  }, [mode, currentInr, targetInr, currentWeekly, bleeding, followupDays, targetWeekly, allowHalf, preferWeekend]);

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white flex items-center gap-2.5">
            <Pill className="w-6 h-6 text-indigo-500" />
            Thai Warfarin Pill Optimizer & INR Auto-Decision
          </h2>
          <p className="text-sm text-slate-500 dark:text-slate-400">
            จัดตารางเม็ดยาวาร์ฟารินไทย (2 mg ส้ม / 3 mg ฟ้า / 5 mg ชมพู) พร้อมระบบตัดสินใจปรับขนาดยาตามค่า INR อัตโนมัติ
          </p>
        </div>
        <div className="inline-flex p-1 rounded-2xl bg-slate-200/70 dark:bg-slate-800">
          <button
            type="button"
            onClick={() => setMode('inr')}
            className={`px-4 py-2 rounded-xl text-xs font-bold transition-all cursor-pointer ${
              mode === 'inr' ? 'bg-white dark:bg-slate-900 text-indigo-600 dark:text-indigo-300 shadow-xs' : 'text-slate-600 dark:text-slate-400'
            }`}
          >
            INR Auto-Decision
          </button>
          <button
            type="button"
            onClick={() => setMode('optimizer')}
            className={`px-4 py-2 rounded-xl text-xs font-bold transition-all cursor-pointer ${
              mode === 'optimizer' ? 'bg-white dark:bg-slate-900 text-indigo-600 dark:text-indigo-300 shadow-xs' : 'text-slate-600 dark:text-slate-400'
            }`}
          >
            Weekly Dose Solver
          </button>
        </div>
      </div>

      {mode === 'inr' ? (
        <>
          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
            <div className="grid grid-cols-2 md:grid-cols-5 gap-4">
              <label className="space-y-1.5">
                <span className="text-xs font-semibold text-slate-500">Current INR</span>
                <input
                  type="number"
                  step="0.1"
                  value={currentInr}
                  onChange={(e) => setCurrentInr(Number(e.target.value))}
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-bold"
                />
              </label>
              <label className="space-y-1.5">
                <span className="text-xs font-semibold text-slate-500">Target INR</span>
                <select
                  value={targetInr}
                  onChange={(e) => setTargetInr(e.target.value as 'Standard2_0To3_0' | 'MechanicalValve2_5To3_5')}
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-semibold"
                >
                  <option value="Standard2_0To3_0">2.0 – 3.0 (Standard)</option>
                  <option value="MechanicalValve2_5To3_5">2.5 – 3.5 (Mech Valve)</option>
                </select>
              </label>
              <label className="space-y-1.5">
                <span className="text-xs font-semibold text-slate-500">Weekly Dose เดิม (mg)</span>
                <input
                  type="number"
                  step="0.5"
                  value={currentWeekly}
                  onChange={(e) => setCurrentWeekly(Number(e.target.value))}
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-bold"
                />
              </label>
              <label className="space-y-1.5">
                <span className="text-xs font-semibold text-slate-500">Bleeding Status</span>
                <select
                  value={bleeding}
                  onChange={(e) => setBleeding(e.target.value as 'None' | 'MinorBleeding' | 'MajorOrLifeThreateningBleeding')}
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-semibold"
                >
                  <option value="None">ไม่มีเลือดออก (None)</option>
                  <option value="MinorBleeding">เลือดออกเล็กน้อย (Minor)</option>
                  <option value="MajorOrLifeThreateningBleeding">เลือดออกรุนแรง (Major)</option>
                </select>
              </label>
              <label className="space-y-1.5">
                <span className="text-xs font-semibold text-slate-500">วันนัด (วัน)</span>
                <input
                  type="number"
                  value={followupDays}
                  onChange={(e) => setFollowupDays(Number(e.target.value))}
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-sm font-mono font-bold"
                />
              </label>
            </div>
          </div>

          {error && <div className="rounded-2xl bg-rose-50 text-rose-700 p-4 text-sm">{error}</div>}

          {inrRec && (
            <div className="space-y-5">
              {/* Clinical Decision Alert */}
              <div
                className={`rounded-2xl border p-5 ${
                  inrRec.vitamin_k_guidance || inrRec.hold_doses_days > 0
                    ? 'border-amber-300/80 dark:border-amber-800 bg-amber-50/70 dark:bg-amber-950/30'
                    : 'border-emerald-300/80 dark:border-emerald-800 bg-emerald-50/70 dark:bg-emerald-950/30'
                }`}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2 font-bold text-slate-900 dark:text-white">
                    <AlertOctagon className="w-5 h-5 text-amber-600 dark:text-amber-400" />
                    <span>Action: {inrRec.action}</span>
                  </div>
                  <div className="flex items-center gap-2 text-xs font-mono font-bold">
                    <span className="px-2.5 py-1 rounded-full bg-white/80 dark:bg-slate-900 text-slate-800 dark:text-slate-100">
                      Hold: {inrRec.hold_doses_days} วัน
                    </span>
                    <span className="px-2.5 py-1 rounded-full bg-indigo-600 text-white">
                      {inrRec.actual_percent_change >= 0 ? '+' : ''}
                      {inrRec.actual_percent_change.toFixed(1)}% ({inrRec.recommended_regimen.achieved_weekly_mg.toFixed(1)} mg/wk)
                    </span>
                  </div>
                </div>
                <p className="mt-2.5 text-sm text-slate-700 dark:text-slate-200 leading-relaxed">
                  {inrRec.clinical_rationale}
                </p>
                {inrRec.vitamin_k_guidance && (
                  <div className="mt-3 rounded-xl bg-rose-500/10 border border-rose-500/20 px-3.5 py-2.5 text-xs font-semibold text-rose-700 dark:text-rose-300">
                    Vitamin K: {inrRec.vitamin_k_guidance}
                  </div>
                )}
                <div className="mt-3 flex flex-wrap gap-4 text-xs text-slate-600 dark:text-slate-300">
                  <span>นัดเจาะ INR ซ้ำ: <strong>{inrRec.next_inr_recheck_schedule}</strong></span>
                  <span>จำนวนเม็ดที่ต้องจ่าย ({inrRec.dispensing_days} วัน): <strong className="font-mono text-indigo-700 dark:text-indigo-300">{inrRec.dispensing_tablets_needed} เม็ด</strong> ({pillColorName(inrRec.recommended_regimen.tablet_strength_mg)})</span>
                </div>
              </div>

              <div className="space-y-3">
                <div className="text-sm font-bold text-slate-800 dark:text-slate-100 flex items-center gap-2">
                  <CalendarDays className="w-4 h-4 text-indigo-500" />
                  ตารางเม็ดยารายสัปดาห์ที่แนะนำ ({inrRec.recommended_regimen.achieved_weekly_mg.toFixed(1)} mg/week • เม็ดสี{pillColorName(inrRec.recommended_regimen.tablet_strength_mg)})
                </div>
                <SevenDayCalendar plan={inrRec.recommended_regimen} />
              </div>

              <JsonDrawer data={inrRec} latencyUs={latency} />
            </div>
          )}
        </>
      ) : (
        <>
          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs flex flex-wrap items-end gap-5">
            <label className="space-y-1.5 w-44">
              <span className="text-xs font-semibold text-slate-500">Target Weekly Dose (mg)</span>
              <input
                type="number"
                step="0.5"
                value={targetWeekly}
                onChange={(e) => setTargetWeekly(Number(e.target.value))}
                className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-800 px-3 py-2 text-base font-mono font-bold"
              />
            </label>
            <label className="inline-flex items-center gap-2 text-sm font-medium text-slate-700 dark:text-slate-200 pb-2 cursor-pointer">
              <input type="checkbox" checked={allowHalf} onChange={(e) => setAllowHalf(e.target.checked)} className="rounded accent-indigo-600" />
              อนุญาตหักครึ่งเม็ด (0.5)
            </label>
            <label className="inline-flex items-center gap-2 text-sm font-medium text-slate-700 dark:text-slate-200 pb-2 cursor-pointer">
              <input type="checkbox" checked={preferWeekend} onChange={(e) => setPreferWeekend(e.target.checked)} className="rounded accent-indigo-600" />
              เน้นปรับโดสวันเสาร์–อาทิตย์
            </label>
          </div>

          {error && <div className="rounded-2xl bg-rose-50 text-rose-700 p-4 text-sm">{error}</div>}

          <div className="space-y-5">
            {plans.map((p, idx) => (
              <div key={idx} className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-xs font-bold bg-indigo-600 text-white">
                      <Sparkles className="w-3 h-3" /> Rank #{idx + 1}
                    </span>
                    <span className="font-bold text-slate-900 dark:text-white">
                      {p.achieved_weekly_mg.toFixed(2)} mg/wk • เม็ดสี{pillColorName(p.tablet_strength_mg)}
                    </span>
                  </div>
                  <div className="flex gap-3 text-xs font-mono text-slate-500">
                    <span>Dev: {p.deviation_percent >= 0 ? '+' : ''}{p.deviation_percent.toFixed(1)}%</span>
                    <span>Spread: {p.daily_dose_spread_mg.toFixed(1)} mg</span>
                    <span>{p.total_tablets_per_week} เม็ด/wk</span>
                  </div>
                </div>
                <SevenDayCalendar plan={p} />
              </div>
            ))}
          </div>

          <JsonDrawer data={plans} latencyUs={latency} />
        </>
      )}
    </div>
  );
}
