// Results as bars around a line: wins above it, losses below, the newest at the right. The
// colour and the side say the same, so the colour is never the only mark.
import { cx } from '../../../shared/lib/format.ts';
import { useT } from '../../../shared/i18n/useT.ts';

// Fewer bars than this would be spread too far apart: they gather at the left.
const SPREAD_FROM = 7;

export function ResultBars({ results }: { results: boolean[] }) {
  const t = useT();
  const list = results.map((win) => t(win ? 'history.win' : 'history.loss').toLocaleLowerCase()).join(', ');
  return (
    <div className={cx('result-bars', results.length < SPREAD_FROM && 'few')} role="img" aria-label={t('history.stripLabel', { list })}>
      {results.map((win, i) => <span key={i} className={win ? 'win' : 'loss'}><i /></span>)}
    </div>
  );
}
