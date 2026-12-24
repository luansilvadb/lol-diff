// `npm run dist`: builds the installer into release/ (needs Rust + MSVC and the .NET 8 SDK).
// Publishes nothing: publicar.ps1 does.
import fs from 'node:fs';
import path from 'node:path';
import { emptyReleaseDir, pack, readPackage, RELEASE_DIR } from './lib/pack.ts';
import { main, root } from './lib/run.ts';
import { runTests } from './lib/runTests.ts';
import { ensureVpk } from './lib/vpk.ts';

main(() => {
  ensureVpk();
  runTests({ publishing: false });
  emptyReleaseDir();
  pack(readPackage().version);
  const out = path.join(root, RELEASE_DIR);
  console.log(`\n${RELEASE_DIR}/ ready:`);
  for (const name of fs.readdirSync(out)) console.log(`  ${name} (${fs.statSync(path.join(out, name)).size} bytes)`);
});
