export interface ApiEnvelope<T> {
  ok: boolean;
  latency_us: number;
  data: T | null;
  error: string | null;
}

export async function apiGet<T>(path: string): Promise<ApiEnvelope<T>> {
  const res = await fetch(path);
  return res.json();
}

export async function apiPost<TReq, TRes>(
  path: string,
  body: TReq,
): Promise<ApiEnvelope<TRes>> {
  const res = await fetch(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  return res.json();
}

export function fmtLatency(us?: number): string {
  if (us === undefined || us === null) return '—';
  if (us < 1000) return `${us} µs`;
  return `${(us / 1000).toFixed(2)} ms`;
}
