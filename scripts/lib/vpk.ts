// vpk, the Velopack CLI: the global .NET tool, kept at the version of the velopack crate, which
// is the only place that version is written.
import fs from 'node:fs';
import path from 'node:path';
import { capture, commandLine, root, run } from './run.ts';

export function crateVersion(cargoToml: string): string {
  const version = /^velopack\s*=\s*"=(\d+\.\d+\.\d+(?:-[\w.-]+)?)"/m.exec(cargoToml)?.[1];
  if (!version) throw new Error('src-tauri/Cargo.toml needs the line velopack = "=x.y.z" (an exact version)');
  return version;
}

// Reads `dotnet tool list --global`: the headers are translated, the rows are "id version command".
export function toolVersion(list: string, id: string): string | null {
  const row = list.split('\n').map((line) => line.trim().split(/\s+/)).find(([name]) => name.toLowerCase() === id);
  return row?.[1] ?? null;
}

// Called once, before a script changes any file. A dry run only says what it would run, and
// returns that command so it can be listed with the others.
export function ensureVpk(dryRun = false): string | null {
  const wanted = crateVersion(fs.readFileSync(path.join(root, 'src-tauri', 'Cargo.toml'), 'utf8'));
  const installed = toolVersion(capture('dotnet', ['tool', 'list', '--global']), 'vpk');
  if (installed === wanted) return null;
  // `update` also installs a missing tool; .NET 8 refuses an older version without the flag.
  const args = ['tool', 'update', '--global', 'vpk', '--version', wanted, '--allow-downgrade'];
  const state = `vpk ${installed ?? 'is not installed'}, Cargo.toml asks for ${wanted}`;
  if (dryRun) console.log(`${state}: a real run would install it.`);
  else run('dotnet', args, {}, `${state}: installing it`);
  return dryRun ? commandLine('dotnet', args) : null;
}

export const vpk = (args: string[], env?: Record<string, string>) => run('vpk', args, env);
