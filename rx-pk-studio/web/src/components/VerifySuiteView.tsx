import { useEffect, useState } from 'react';
import {
  CheckCircle2,
  XCircle,
  Play,
  ShieldCheck,
  Clock,
  ChevronDown,
  ChevronRight,
  Sparkles,
} from 'lucide-react';
import { apiGet, fmtLatency } from '../api';

interface VerificationCase {
  id: string;
  category: string;
  title: string;
  passed: boolean;
  expected: string;
  actual: string;
  latency_us: number;
  snapshot: unknown;
}

interface VerifySuiteData {
  summary: {
    total: number;
    passed: number;
    failed: number;
    pass_rate_percent: number;
  };
  cases: VerificationCase[];
}

export function VerifySuiteView() {
  const [data, setData] = useState<VerifySuiteData | null>(null);
  const [latency, setLatency] = useState<number>(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [expandedId, setExpandedId] = useState<string | null>(null);
  const [selectedCat, setSelectedCat] = useState<string>('ALL');

  const runSuite = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await apiGet<VerifySuiteData>('/api/verify-suite');
      if (res.ok && res.data) {
        setData(res.data);
        setLatency(res.latency_us);
      } else {
        setError(res.error ?? 'ไม่สามารถเชื่อมต่อ Rust API ได้');
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    runSuite();
  }, []);

  const categories = data
    ? ['ALL', ...Array.from(new Set(data.cases.map((c) => c.category)))]
    : ['ALL'];

  const filtered = data
    ? selectedCat === 'ALL'
      ? data.cases
      : data.cases.filter((c) => c.category === selectedCat)
    : [];

  return (
    <div className="space-y-6">
      {/* Hero Banner */}
      <div className="relative overflow-hidden rounded-3xl bg-gradient-to-br from-indigo-600 via-violet-600 to-sky-600 p-6 md:p-8 text-white shadow-lg shadow-indigo-500/15">
        <div className="relative z-10 flex flex-col md:flex-row md:items-center justify-between gap-5">
          <div>
            <div className="inline-flex items-center gap-1.5 rounded-full bg-white/15 backdrop-blur-md px-3 py-1 text-xs font-semibold tracking-wide mb-3">
              <Sparkles className="w-3.5 h-3.5" />
              LIVE RUST ENGINE VERIFICATION • rx-pk v0.4.4
            </div>
            <h1 className="text-2xl md:text-3xl font-bold tracking-tight">
              ศูนย์ตรวจความถูกต้องทางคลินิกอัตโนมัติ
            </h1>
            <p className="mt-1.5 text-sm md:text-base text-indigo-100 max-w-2xl">
              ยิงเคสทดสอบมาตรฐานตรงเข้า Rust crate <code className="font-mono bg-white/15 px-1.5 py-0.5 rounded">rx-pk</code> แบบเรียลไทม์ ครอบคลุม Renal, Vancomycin PK, Hartford, Phenytoin, Warfarin INR, IV Guardrails, AFib Scores และ Acid-Base Labs
            </p>
          </div>
          <button
            type="button"
            onClick={runSuite}
            disabled={loading}
            className="shrink-0 inline-flex items-center justify-center gap-2 rounded-2xl bg-white text-indigo-700 hover:bg-indigo-50 px-5 py-3 text-sm font-bold shadow-md transition-all active:scale-95 disabled:opacity-60 cursor-pointer"
          >
            <Play className={`w-4 h-4 ${loading ? 'animate-spin' : ''}`} />
            {loading ? 'กำลังตรวจ...' : 'รันการตรวจทั้งหมดใหม่'}
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-2xl border border-rose-200 bg-rose-50 dark:bg-rose-950/40 dark:border-rose-900 p-4 text-sm text-rose-700 dark:text-rose-300">
          {error}
        </div>
      )}

      {/* KPI Summary Cards */}
      {data && (
        <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
            <div className="text-xs font-semibold uppercase tracking-wider text-slate-500">
              Clinical Cases
            </div>
            <div className="mt-2 flex items-baseline gap-2">
              <span className="text-3xl font-bold tabular-nums text-slate-900 dark:text-white">
                {data.summary.total}
              </span>
              <span className="text-xs text-slate-400">ชุดตรวจ</span>
            </div>
          </div>

          <div className="rounded-2xl border border-emerald-200/80 dark:border-emerald-900/60 bg-emerald-50/50 dark:bg-emerald-950/20 p-5 shadow-xs">
            <div className="text-xs font-semibold uppercase tracking-wider text-emerald-700 dark:text-emerald-400 flex items-center gap-1.5">
              <ShieldCheck className="w-4 h-4" /> ผ่านเกณฑ์
            </div>
            <div className="mt-2 flex items-baseline gap-2">
              <span className="text-3xl font-bold tabular-nums text-emerald-700 dark:text-emerald-300">
                {data.summary.passed}/{data.summary.total}
              </span>
              <span className="text-xs font-semibold text-emerald-600 dark:text-emerald-400">
                ({data.summary.pass_rate_percent.toFixed(0)}%)
              </span>
            </div>
          </div>

          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
            <div className="text-xs font-semibold uppercase tracking-wider text-slate-500">
              ไม่ผ่านเกณฑ์
            </div>
            <div className="mt-2 flex items-baseline gap-2">
              <span
                className={`text-3xl font-bold tabular-nums ${
                  data.summary.failed === 0
                    ? 'text-slate-900 dark:text-white'
                    : 'text-rose-600'
                }`}
              >
                {data.summary.failed}
              </span>
              <span className="text-xs text-slate-400">รายการ</span>
            </div>
          </div>

          <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs">
            <div className="text-xs font-semibold uppercase tracking-wider text-slate-500 flex items-center gap-1.5">
              <Clock className="w-4 h-4 text-indigo-500" /> Rust Compute Time
            </div>
            <div className="mt-2 flex items-baseline gap-2">
              <span className="text-3xl font-bold tabular-nums font-mono text-indigo-600 dark:text-indigo-400">
                {fmtLatency(latency)}
              </span>
              <span className="text-xs text-slate-400">รวมทุกเคส</span>
            </div>
          </div>
        </div>
      )}

      {/* Category Filter Pills */}
      <div className="flex flex-wrap gap-2">
        {categories.map((cat) => (
          <button
            key={cat}
            type="button"
            onClick={() => setSelectedCat(cat)}
            className={`px-3.5 py-1.5 rounded-full text-xs font-semibold transition-all cursor-pointer ${
              selectedCat === cat
                ? 'bg-indigo-600 text-white shadow-sm'
                : 'bg-white dark:bg-slate-800 text-slate-700 dark:text-slate-200 border border-slate-200 dark:border-slate-700 hover:border-indigo-400'
            }`}
          >
            {cat === 'ALL' ? 'ทั้งหมด' : cat}
          </button>
        ))}
      </div>

      {/* Verification Table */}
      <div className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white dark:bg-slate-900 shadow-xs overflow-hidden">
        <div className="divide-y divide-slate-100 dark:divide-slate-800/80">
          {filtered.map((c) => {
            const isOpen = expandedId === c.id;
            return (
              <div key={c.id} className="transition-colors">
                <button
                  type="button"
                  onClick={() => setExpandedId(isOpen ? null : c.id)}
                  className="w-full px-5 py-4 flex flex-col md:flex-row md:items-center justify-between gap-3 text-left hover:bg-slate-50/80 dark:hover:bg-slate-800/40 cursor-pointer"
                >
                  <div className="flex items-start gap-3">
                    {c.passed ? (
                      <CheckCircle2 className="w-5 h-5 text-emerald-500 shrink-0 mt-0.5" />
                    ) : (
                      <XCircle className="w-5 h-5 text-rose-500 shrink-0 mt-0.5" />
                    )}
                    <div>
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="font-mono text-xs font-bold px-2 py-0.5 rounded-md bg-slate-100 dark:bg-slate-800 text-slate-700 dark:text-slate-300">
                          {c.id}
                        </span>
                        <span className="text-xs font-medium text-indigo-600 dark:text-indigo-400">
                          {c.category}
                        </span>
                      </div>
                      <div className="mt-1 font-semibold text-sm text-slate-900 dark:text-slate-100">
                        {c.title}
                      </div>
                      <div className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-xs text-slate-500 dark:text-slate-400">
                        <span>
                          Expected: <strong className="text-slate-700 dark:text-slate-200">{c.expected}</strong>
                        </span>
                        <span>
                          Actual:{' '}
                          <strong className="font-mono text-emerald-700 dark:text-emerald-400">
                            {c.actual}
                          </strong>
                        </span>
                      </div>
                    </div>
                  </div>
                  <div className="flex items-center gap-3 self-end md:self-center shrink-0">
                    <span className="font-mono text-xs text-slate-400">
                      {fmtLatency(c.latency_us)}
                    </span>
                    <span
                      className={`px-2.5 py-1 rounded-full text-xs font-bold ${
                        c.passed
                          ? 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-300'
                          : 'bg-rose-500/10 text-rose-700 dark:text-rose-300'
                      }`}
                    >
                      {c.passed ? 'PASS' : 'FAIL'}
                    </span>
                    {isOpen ? (
                      <ChevronDown className="w-4 h-4 text-slate-400" />
                    ) : (
                      <ChevronRight className="w-4 h-4 text-slate-400" />
                    )}
                  </div>
                </button>
                {isOpen && (
                  <div className="px-5 pb-4">
                    <pre className="rounded-xl bg-slate-950 text-slate-100 p-4 text-xs font-mono overflow-x-auto max-h-72">
                      {JSON.stringify(c.snapshot, null, 2)}
                    </pre>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
