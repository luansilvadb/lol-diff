// Temporary. The small part of the comparison that stays in the crate: a few cases of every
// function, spread over what was generated against the slim database.
import fs from 'node:fs';

const LONGEST = 9000;
const QUOTAS: Record<string, number> = {
  recommendBuild: 90, suggestCounters: 30, championMatchups: 15, teamNotes: 25, scoreItems: 3, skillOrder: 20,
};
const OTHERS = 20;
const ERRORS = 3;

export function writeSample(from: string, to: string, budget: number) {
  const byFn = new Map<string, string[]>();
  for (const line of fs.readFileSync(from, 'utf8').split('\n')) {
    if (!line || line.length > LONGEST) continue;
    const fn = line.slice(7, line.indexOf('"', 7));
    const list = byFn.get(fn) ?? [];
    list.push(line);
    byFn.set(fn, list);
  }
  const chosen: string[] = [];
  for (const [fn, lines] of [...byFn].sort()) {
    const quota = QUOTAS[fn] ?? OTHERS;
    const ok = lines.filter((line) => !line.includes(',"err":'));
    const step = Math.max(1, Math.floor(ok.length / quota));
    chosen.push(...ok.filter((_, i) => i % step === 0).slice(0, quota));
    chosen.push(...lines.filter((line) => line.includes(',"err":')).slice(0, ERRORS));
  }
  // Over budget, drop every seventh case until it fits.
  let out = chosen;
  while (Buffer.byteLength(out.join('\n')) > budget) out = out.filter((_, i) => i % 7 !== 3);
  fs.writeFileSync(to, `${out.join('\n')}\n`);
  return out.length;
}
