// The git side of a release: where it may start from, what goes into the notes, and the commit,
// tag and push, undone when one of them fails so nothing half-released stays behind.
import { capture, fail, run } from './run.ts';

export const VERSION_FILES = ['package.json', 'package-lock.json'];

export const head = () => capture('git', ['rev-parse', 'HEAD']);

export const tagOnOrigin = (tag: string) => capture('git', ['ls-remote', '--tags', 'origin', `refs/tags/${tag}`]) !== '';

const localTag = (tag: string) => capture('git', ['tag', '--list', tag]) !== '';

export function checkRepository(tag: string) {
  if (capture('git', ['branch', '--show-current']) !== 'main') fail('releases are made from the main branch');
  if (capture('git', ['status', '--porcelain']) !== '') fail('there are uncommitted changes; commit or stash them first');
  run('git', ['fetch', 'origin', '--tags']);
  if (capture('git', ['rev-list', '--count', 'HEAD..origin/main']) !== '0') fail('main is behind origin/main; pull first');
  if (localTag(tag) || tagOnOrigin(tag)) fail(`tag ${tag} already exists`);
}

export function titlesSinceLastRelease(): string[] {
  const [last] = capture('git', ['tag', '--merged', 'HEAD', '--list', 'v*', '--sort=-v:refname']).split('\n');
  return capture('git', ['log', '--format=%s', last ? `${last}..HEAD` : 'HEAD']).split('\n').filter(Boolean);
}

export const releaseSteps = (tag: string): string[][] => [
  ['commit', '-m', `Release ${tag}`, '--', ...VERSION_FILES],
  ['tag', '-a', tag, '-m', `Release ${tag}`],
  ['push', '--atomic', 'origin', 'main', tag],
];

// `base` is the commit the release was built from: the tag must not point at anything else.
export function commitTagPush(tag: string, base: string) {
  const changed = capture('git', ['status', '--porcelain']).split('\n').map((line) => line.trim().split(/\s+/).pop() ?? '');
  if (head() !== base || changed.some((file) => !VERSION_FILES.includes(file))) {
    fail('the repository changed during the build; nothing was committed');
  }
  try {
    for (const args of releaseSteps(tag)) run('git', args);
  } catch (e) {
    if (head() !== base && capture('git', ['rev-parse', 'HEAD~1']) === base) run('git', ['reset', '-q', 'HEAD~1']);
    if (localTag(tag)) run('git', ['tag', '-d', tag]);
    run('git', ['reset', '-q', '--', ...VERSION_FILES]);
    throw e;
  }
}
