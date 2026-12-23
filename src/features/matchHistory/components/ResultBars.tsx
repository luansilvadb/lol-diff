// Results as bars around a line: wins above it, losses below, the newest at the right. The
// colour and the side say the same, so the colour is never the only mark. Hovering a bar tells
// the champion, the result and when; the strip's label says the same of every bar.
import { cx } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { useTooltip } from '../../../shared/ui/overlays/useTooltip.ts';
import { whenLabel } from '../historyDates.ts';
import type { MatchRowData } from '../matchList.ts';

// Fewer bars than this would be spread too far apart: they gather at the left.
const SPREAD_FROM = 7;

function Bar({ win, text }: { win: boolean; text: string }) {
  const hint = useTooltip(() => <div>{text}</div>);
  return <span className={win ? 'win' : 'loss'} {...hint}><i /></span>;
}

export function ResultBars({ results }: { results: MatchRowData[] }) {
  const t = useT();
  const { locale } = useTranslator();
  const now = Date.now();
  const bars = results.map(({ g, p }) => {
    const result = t(p.win ? 'history.win' : 'history.loss');
    const text = t('history.barTip', { result, champ: p.champ ?? t('draft.empty'), when: whenLabel(g.created, now, locale, t) });
    return { id: g.id, win: p.win, text };
  });
  return (
    <div className={cx('result-bars', bars.length < SPREAD_FROM && 'few')} role="img"
      aria-label={t('history.stripLabel', { list: bars.map((b) => b.text).join('; ') })}>
      {bars.map((b) => <Bar key={b.id} win={b.win} text={b.text} />)}
    </div>
  );
}
