// One row per thing, with how many times it came up: `Z81Q (5)`.
//
// Shared by Spots and Alerts so a repeat means the same on both. The MQTT
// status publisher folds the same way for dashboards — see `fold_alerts` in
// crates/dxca-server/src/statuspub.rs, and keep the two in step.

/// Copies of one spot this close together are the same transmission heard by
/// several receivers. They are dropped and NOT counted.
export const SAME_SPOT_SECS = 60;

/// A repeated ALERT folds only this far back, because the alert history spans
/// weeks and its Time column carries no date: yesterday's opening is its own
/// row. Spots need no such limit — the page holds minutes of them.
export const ALERT_FOLD_SECS = 12 * 3600;

export type Folded<T> = { row: T; count: number; firstUnix: number };

/// Drop copies within `secs` of the one kept, walking newest to oldest.
/// `rows` must be newest first. A null key is never a copy of anything.
export function dropCopies<T extends { time_unix: number }>(
  rows: T[],
  key: (r: T) => string | null,
  secs = SAME_SPOT_SECS,
): T[] {
  const kept = new Map<string, number>();
  return rows.filter((r) => {
    const k = key(r);
    if (k === null) return true;
    const prev = kept.get(k);
    if (prev !== undefined && prev - r.time_unix < secs) return false;
    kept.set(k, r.time_unix);
    return true;
  });
}

/// Fold what is left into one entry per key: the newest row, how many there
/// were, and when the first one was. `rows` must be newest first.
export function foldRepeats<T extends { time_unix: number }>(
  rows: T[],
  key: (r: T) => string | null,
  withinSecs = Infinity,
): Folded<T>[] {
  const open = new Map<string, Folded<T>>();
  const out: Folded<T>[] = [];
  for (const r of rows) {
    const k = key(r);
    const g = k === null ? undefined : open.get(k);
    if (g && g.row.time_unix - r.time_unix < withinSecs) {
      g.count += 1;
      g.firstUnix = r.time_unix;
      continue;
    }
    const fresh = { row: r, count: 1, firstUnix: r.time_unix };
    out.push(fresh);
    if (k !== null) open.set(k, fresh);
  }
  return out;
}
