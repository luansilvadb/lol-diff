// What `npm run fetch-data` does: the published database from gamedata-client or, with --local,
// one built here by gamedata-builder and sealed as release 0.
import fs from 'node:fs';
import path from 'node:path';
import { fail } from './run.ts';

export interface FetchOptions { local: boolean; url: string | null }

export function parseFetchArgs(args: string[]): FetchOptions {
  const options: FetchOptions = { local: false, url: null };
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--local') options.local = true;
    else if (args[i] === '--url' && args[i + 1]) options.url = args[++i];
    else fail('usage: npm run fetch-data -- [--local | --url <base>]');
  }
  if (options.local && options.url) fail('--local downloads nothing: it takes no --url');
  return options;
}

export interface Folders { out: string; work: string }
export type Cargo = (crate: 'gamedata-client' | 'gamedata-builder', args: string[]) => void;

export function fetchData({ local, url }: FetchOptions, { out, work }: Folders, cargo: Cargo) {
  if (!local) return cargo('gamedata-client', ['--out', out, ...(url ? ['--url', url] : [])]);
  // Built aside: a source that fails must not damage the database already there.
  fs.rmSync(work, { recursive: true, force: true });
  cargo('gamedata-builder', ['--out', work]);
  cargo('gamedata-client', ['--seal', work]);
  fs.rmSync(out, { recursive: true, force: true });
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.renameSync(work, out);
}
