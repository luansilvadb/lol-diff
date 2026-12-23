// The pure part of the release: what the arguments ask for, the next version and the release
// notes.
export type Level = 'patch' | 'minor' | 'major';
export interface ReleaseArgs { publishOnly: boolean; level: Level; dryRun: boolean }

const TARGETS = ['patch', 'minor', 'major', 'publish'];

export function parseArgs(args: string[]): ReleaseArgs {
  const rest = args.filter((arg) => arg !== '--dry-run');
  const [target = 'patch'] = rest;
  if (rest.length > 1 || !TARGETS.includes(target)) {
    throw new Error(`usage: .\\publicar.ps1 [patch|minor|major|publish] [-DryRun] (got: ${args.join(' ')})`);
  }
  return {
    publishOnly: target === 'publish',
    level: target === 'minor' || target === 'major' ? target : 'patch',
    dryRun: rest.length < args.length,
  };
}

export function nextVersion(current: string, level: Level): string {
  const match = /^(\d+)\.(\d+)\.(\d+)$/.exec(current);
  if (!match) throw new Error(`package.json version "${current}" is not x.y.z`);
  const [major, minor, patch] = match.slice(1).map(Number);
  if (level === 'major') return `${major + 1}.0.0`;
  return level === 'minor' ? `${major}.${minor + 1}.0` : `${major}.${minor}.${patch + 1}`;
}

// The commit titles since the last release as a markdown list, without the release commits.
export function releaseNotes(titles: string[]): string {
  return titles.filter((title) => !title.startsWith('Release v')).map((title) => `- ${title}`).join('\n');
}
