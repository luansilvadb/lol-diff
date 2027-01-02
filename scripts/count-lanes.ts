// Makes lanes.json again from saved matches: what each champion starts from in each lane. It is not
// needed for a new patch: new items and champions enter by themselves, and a line is mended by hand.
//   npm run count-lanes -- <folder of the matches> [--half 0|1 --out <file>]
// `--half` counts half of the matches, to check on the other half what comes of it.
import fs from 'node:fs';
import path from 'node:path';
import { countLanes, written, type Names } from './lib/countLanes.ts';
import { fail, main, root } from './lib/run.ts';

const KEPT = path.join(root, 'src-tauri', 'crates', 'gamedata-builder', 'data', 'lanes.json');

main(() => {
  const [data, ...rest] = process.argv.slice(2);
  const option = (name: string) => (rest.includes(name) ? rest[rest.indexOf(name) + 1] : undefined);
  if (!data) fail('usage: npm run count-lanes -- <folder of the matches> [--half 0|1 --out <file>]');
  const read = (file: string) => JSON.parse(fs.readFileSync(path.join(root, 'resources', 'data', file), 'utf8'));
  const names: Names = { items: read('items.json'), champions: read('champions.json'), runes: read('runes.json'), summoners: read('summoners.json') };
  const half = option('--half');
  const champions = countLanes(data, names, half === undefined ? undefined : (Number(half) as 0 | 1));
  // What was there to be bought: anything else is new to the file.
  const known = names.items.filter((item) => ['legendary', 'boots'].includes(item.category)).map((item) => item.nameEn).sort();
  const out = option('--out') ?? KEPT;
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, written(champions, known));
  const lanes = Object.values(champions).reduce((sum, champion) => sum + Object.keys(champion.lanes).length, 0);
  console.log(`${out}: ${Object.keys(champions).length} champions, ${lanes} lanes`);
});
