import { useEffect, useState } from 'react';
import {
  ShieldCheck,
  Activity,
  LineChart,
  Pill,
  Syringe,
  HeartPulse,
  Moon,
  Sun,
  Cpu,
} from 'lucide-react';
import { apiGet } from './api';
import { VerifySuiteView } from './components/VerifySuiteView';
import { RenalView } from './components/RenalView';
import { VancomycinView } from './components/VancomycinView';
import { WarfarinView } from './components/WarfarinView';
import { IvPrepView } from './components/IvPrepView';
import { ScoresLabsView } from './components/ScoresLabsView';

type TabId = 'verify' | 'renal' | 'vancomycin' | 'warfarin' | 'iv_prep' | 'scores_labs';

const NAV_ITEMS: Array<{ id: TabId; label: string; sub: string; icon: typeof ShieldCheck }> = [
  { id: 'verify', label: 'Auto-Verify Suite', sub: 'ตรวจสูตรทั้งหมดอัตโนมัติ', icon: ShieldCheck },
  { id: 'renal', label: 'Renal & Body', sub: 'CG • CKD-EPI • BSA', icon: Activity },
  { id: 'vancomycin', label: 'Vancomycin PK', sub: '2-Point • AUC₂₄/MIC', icon: LineChart },
  { id: 'warfarin', label: 'Thai Warfarin', sub: 'Pill Solver • INR Auto', icon: Pill },
  { id: 'iv_prep', label: 'IV Prep & HAD', sub: 'ICU Recipes • Guardrails', icon: Syringe },
  { id: 'scores_labs', label: 'Scores & Labs', sub: 'AFib • AG • Winter’s', icon: HeartPulse },
];

export default function App() {
  const [tab, setTab] = useState<TabId>('verify');
  const [dark, setDark] = useState(false);
  const [engineInfo, setEngineInfo] = useState<{ version: string; status: string } | null>(null);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', dark);
  }, [dark]);

  useEffect(() => {
    apiGet<{ version: string; status: string }>('/api/health')
      .then((r) => {
        if (r.ok && r.data) setEngineInfo(r.data);
      })
      .catch(() => setEngineInfo(null));
  }, []);

  return (
    <div className="min-h-screen bg-slate-50 dark:bg-slate-950 text-slate-900 dark:text-slate-100 transition-colors">
      <div className="flex min-h-screen">
        {/* Sidebar */}
        <aside className="hidden md:flex md:w-68 flex-col border-r border-slate-200/80 dark:border-slate-800/80 bg-white/90 dark:bg-slate-900/90 backdrop-blur-xl sticky top-0 h-screen">
          <div className="p-5 border-b border-slate-200/80 dark:border-slate-800/80">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-2xl bg-gradient-to-br from-indigo-600 to-violet-600 flex items-center justify-center text-white shadow-md shadow-indigo-500/25">
                <Cpu className="w-5 h-5" />
              </div>
              <div>
                <div className="font-extrabold tracking-tight text-base text-slate-900 dark:text-white">
                  rx-pk Studio
                </div>
                <div className="text-[11px] font-mono text-slate-500">
                  Rust Clinical Workbench
                </div>
              </div>
            </div>
          </div>

          <nav className="flex-1 p-3 space-y-1 overflow-y-auto">
            {NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              const active = tab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setTab(item.id)}
                  className={`w-full flex items-center gap-3 px-3.5 py-2.5 rounded-2xl text-left transition-all cursor-pointer ${
                    active
                      ? 'bg-indigo-600 text-white shadow-sm shadow-indigo-500/20'
                      : 'text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800/70'
                  }`}
                >
                  <Icon className={`w-5 h-5 shrink-0 ${active ? 'text-white' : 'text-indigo-500'}`} />
                  <div className="min-w-0">
                    <div className="text-sm font-bold leading-tight truncate">{item.label}</div>
                    <div className={`text-[11px] truncate ${active ? 'text-indigo-100' : 'text-slate-400'}`}>
                      {item.sub}
                    </div>
                  </div>
                </button>
              );
            })}
          </nav>

          <div className="p-4 border-t border-slate-200/80 dark:border-slate-800/80 space-y-3">
            <div className="flex items-center justify-between rounded-xl bg-slate-100/80 dark:bg-slate-800/80 px-3 py-2 text-xs">
              <span className="flex items-center gap-2 font-medium text-slate-600 dark:text-slate-300">
                <span
                  className={`w-2 h-2 rounded-full ${
                    engineInfo ? 'bg-emerald-500 animate-pulse' : 'bg-rose-500'
                  }`}
                />
                {engineInfo ? `rx-pk v${engineInfo.version}` : 'Offline'}
              </span>
              <span className="font-mono text-[10px] text-slate-400">RUST LIVE</span>
            </div>
            <button
              type="button"
              onClick={() => setDark((d) => !d)}
              className="w-full flex items-center justify-center gap-2 rounded-xl border border-slate-200 dark:border-slate-700 py-2 text-xs font-semibold text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
            >
              {dark ? <Sun className="w-4 h-4 text-amber-400" /> : <Moon className="w-4 h-4 text-indigo-500" />}
              {dark ? 'Switch to Light Mode' : 'Switch to Dark Mode'}
            </button>
          </div>
        </aside>

        {/* Main Content */}
        <div className="flex-1 flex flex-col min-w-0">
          {/* Mobile Header */}
          <header className="md:hidden sticky top-0 z-20 bg-white/90 dark:bg-slate-900/90 backdrop-blur-md border-b border-slate-200 dark:border-slate-800 px-4 py-3 flex items-center justify-between">
            <div className="font-extrabold text-base flex items-center gap-2">
              <Cpu className="w-5 h-5 text-indigo-600" /> rx-pk Studio
            </div>
            <button
              type="button"
              onClick={() => setDark((d) => !d)}
              className="p-2 rounded-xl bg-slate-100 dark:bg-slate-800"
            >
              {dark ? <Sun className="w-4 h-4 text-amber-400" /> : <Moon className="w-4 h-4 text-indigo-500" />}
            </button>
          </header>

          {/* Mobile Tab Strip */}
          <div className="md:hidden flex gap-1.5 overflow-x-auto px-4 py-2.5 bg-white dark:bg-slate-900 border-b border-slate-200 dark:border-slate-800">
            {NAV_ITEMS.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => setTab(item.id)}
                className={`shrink-0 px-3 py-1.5 rounded-full text-xs font-bold ${
                  tab === item.id
                    ? 'bg-indigo-600 text-white'
                    : 'bg-slate-100 dark:bg-slate-800 text-slate-600 dark:text-slate-300'
                }`}
              >
                {item.label}
              </button>
            ))}
          </div>

          <main className="flex-1 p-5 md:p-8 max-w-6xl w-full mx-auto">
            {tab === 'verify' && <VerifySuiteView />}
            {tab === 'renal' && <RenalView />}
            {tab === 'vancomycin' && <VancomycinView dark={dark} />}
            {tab === 'warfarin' && <WarfarinView />}
            {tab === 'iv_prep' && <IvPrepView />}
            {tab === 'scores_labs' && <ScoresLabsView />}
          </main>
        </div>
      </div>
    </div>
  );
}
