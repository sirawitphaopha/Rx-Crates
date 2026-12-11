import { useState } from 'react';
import { Code2, Copy, Check, ChevronDown, ChevronRight, Zap } from 'lucide-react';
import { fmtLatency } from '../api';

interface Props {
  title?: string;
  data: unknown;
  latencyUs?: number;
}

export function JsonDrawer({ title = 'Rust serde_json Payload', data, latencyUs }: Props) {
  const [open, setOpen] = useState(false);
  const [copied, setCopied] = useState(false);

  if (!data) return null;

  const text = JSON.stringify(data, null, 2);

  const handleCopy = () => {
    navigator.clipboard?.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  return (
    <div className="mt-5 rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white/80 dark:bg-slate-900/70 overflow-hidden shadow-xs">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="w-full flex items-center justify-between px-4 py-3 text-left hover:bg-slate-50/80 dark:hover:bg-slate-800/50 transition-colors cursor-pointer"
      >
        <div className="flex items-center gap-2.5 text-sm font-semibold text-slate-700 dark:text-slate-200">
          {open ? <ChevronDown className="w-4 h-4 text-indigo-500" /> : <ChevronRight className="w-4 h-4 text-slate-400" />}
          <Code2 className="w-4 h-4 text-indigo-500" />
          <span>{title}</span>
        </div>
        <div className="flex items-center gap-2">
          {latencyUs !== undefined && (
            <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/10 text-emerald-700 dark:text-emerald-300 px-2.5 py-0.5 text-xs font-mono font-medium">
              <Zap className="w-3 h-3" />
              {fmtLatency(latencyUs)}
            </span>
          )}
          <span className="text-xs text-slate-400">{open ? 'ซ่อน' : 'ดู JSON ดิบ'}</span>
        </div>
      </button>
      {open && (
        <div className="relative border-t border-slate-200/80 dark:border-slate-800 bg-slate-950 text-slate-100">
          <button
            type="button"
            onClick={handleCopy}
            className="absolute top-3 right-3 inline-flex items-center gap-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 px-2.5 py-1.5 text-xs font-medium text-slate-200 transition-colors cursor-pointer"
          >
            {copied ? <Check className="w-3.5 h-3.5 text-emerald-400" /> : <Copy className="w-3.5 h-3.5" />}
            {copied ? 'คัดลอกแล้ว' : 'Copy JSON'}
          </button>
          <pre className="p-4 pr-28 text-xs font-mono leading-relaxed overflow-x-auto max-h-96">
            {text}
          </pre>
        </div>
      )}
    </div>
  );
}
