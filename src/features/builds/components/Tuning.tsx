// How the search for the build goes, in a line: looking for it, looking again while the last one
// stays on screen, or not worked out. Nothing once it is there. `quiet` leaves the mark alone, where
// the question changes every few seconds.
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import type { Found } from '../tuning.ts';

function lineOf({ failed, again, items }: Found): string | null {
  if (failed) return 'build.failed';
  if (again) return 'build.searchingAgain';
  return items ? null : 'build.searching';
}

export function Tuning({ found, quiet = false }: { found: Found; quiet?: boolean }) {
  const t = useT();
  const line = lineOf(found);
  if (!line) return null;
  const mark = quiet && !found.failed;
  return <span className={cx('tuning', !found.failed && 'on')} role="status" title={mark ? t(line) : undefined}>{mark ? <span className="sr-only">{t(line)}</span> : t(line)}</span>;
}
