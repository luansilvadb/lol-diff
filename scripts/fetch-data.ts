// Puts the database that ships with the installer into resources/data, with its manifest.json
// (needs Rust). `npm run fetch-data` downloads the published one; `npm run fetch-data -- --local`
// builds it from the sources, for while there is nothing published or to see it in `npm start`,
// which then shows it whatever was downloaded.
import path from 'node:path';
import { fetchData, parseFetchArgs } from './lib/fetchData.ts';
import { main, root, run } from './lib/run.ts';

main(() => {
  // `npm run fetch-data --local` (without "--") is taken by npm: the meaning is the same.
  const npmLocal = process.env.npm_config_local === 'true' ? ['--local'] : [];
  const options = parseFetchArgs([...new Set([...process.argv.slice(2), ...npmLocal])]);
  const folders = { out: path.join(root, 'resources', 'data'), work: path.join(root, 'src-tauri', 'target', 'fetch-data') };
  fetchData(options, folders, (crate, args) => {
    run('cargo', ['run', '--release', '--manifest-path', 'src-tauri/Cargo.toml', '-p', crate, '--', ...args]);
  });
});
