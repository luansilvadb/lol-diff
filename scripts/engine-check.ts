// `node --experimental-strip-types scripts/engine-check.ts <database folder> [published folder]`
// Prints the result of lib/engineCheck.ts as JSON; the data robot (gamedata-publisher) reads it.
import { checkEngine, readDatabase } from './lib/engineCheck.ts';

const [candidate, published] = process.argv.slice(2);
if (!candidate) {
  console.error('usage: engine-check.ts <database folder> [published database folder]');
  process.exit(2);
}
const before = published ? await readDatabase(published) : null;
process.stdout.write(JSON.stringify(checkEngine(await readDatabase(candidate), before)));
