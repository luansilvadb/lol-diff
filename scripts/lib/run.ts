// Shared by `npm run dist` and the release: running tools and saying which step failed.
// Tools run without a shell, so arguments such as "LoL Diff.exe" arrive as written; npm is
// started from its JS entry point because npm.cmd would need a shell.
import { spawnSync } from 'node:child_process';
import path from 'node:path';

export const root = path.join(import.meta.dirname, '..', '..');

// Throws instead of exiting, so a release can put its files back.
export function fail(message: string): never {
  throw new Error(message);
}

export const commandLine = (command: string, args: string[]) =>
  [command, ...args].map((arg) => (arg.includes(' ') ? `"${arg}"` : arg)).join(' ');

// Shows the tool's own output. `env` adds variables: tokens never go on a command line.
export function run(command: string, args: string[], env: Record<string, string> = {}, step = commandLine(command, args)) {
  console.log(`\n> ${step}`);
  const { status, signal, error } = spawnSync(command, args, { cwd: root, stdio: 'inherit', env: { ...process.env, ...env } });
  if (error) fail(`${step} could not start: ${error.message}`);
  if (status !== 0) fail(`${step} failed (${signal ?? `exit code ${status}`})`);
}

export function npm(...args: string[]) {
  const cli = process.env.npm_execpath ?? fail('start this script with npm run');
  run(process.execPath, [cli, ...args], {}, commandLine('npm', args));
}

// The output of a query that must succeed, not shown (it may be a token).
export function capture(command: string, args: string[]): string {
  const { status, stdout, stderr, error } = spawnSync(command, args, { cwd: root, encoding: 'utf8' });
  if (error) fail(`${command} could not start: ${error.message}`);
  if (status !== 0) fail(`${commandLine(command, args)} failed: ${stderr.trim()}`);
  return stdout.trim();
}

export function main(task: () => void) {
  try {
    task();
  } catch (e) {
    console.error(`\n✖ ${(e as Error).message}`);
    process.exitCode = 1;
  }
}
