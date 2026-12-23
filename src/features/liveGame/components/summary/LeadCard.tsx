// The item gold lead so far: above the line the player's team, below it the enemies, with the
// largest of each written in and the instant under the cursor read above.
import { useState } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { fmtMinutes, leadTone } from '../../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { LeadPlot } from '../../../../shared/ui/charts/LeadPlot.tsx';
import { percent } from '../../../../shared/ui/charts/PlotFrame.tsx';
import { fractionOf, type Domain } from '../../../../shared/ui/charts/plot.ts';
import { extremes, matchSeries } from '../../chartData.ts';
import { fmtSigned } from '../../format.ts';

// The height of the label written above the largest lead.
const LABEL = 16;

export function LeadCard({ game }: { game: PlayingGame }) {
  const t = useT();
  const { locale } = useTranslator();
  const [cursor, setCursor] = useState<number | null>(null);
  const series = matchSeries(game);
  const ready = series.t.length > 1;
  const index = cursor !== null && cursor < series.t.length ? cursor : series.t.length - 1;
  const { max, min, maxAt, minAt } = extremes(series.lead);
  // Beside its peak, clear of the label of the side and of the card's edge.
  const beside = (i: number, x: Domain) => ({ left: percent(Math.min(0.86, Math.max(0.3, fractionOf(series.t[i], x)))) });
  const value = (i: number) => fmtSigned(locale, series.lead[i]);
  return (
    <section className="sup lv-card lv-lead-card" aria-label={t('live.chartLead')}>
      <div className="lv-chart-head">
        <h2>{t('live.chartLead')}</h2>
        {ready ? <span className="num">{fmtMinutes(series.t[index])} <strong className={`cap ${leadTone(series.lead[index])}`}>{value(index)}</strong></span> : null}
      </div>
      {ready ? (
        <LeadPlot xs={series.t} ys={series.lead} cursor={{ index: cursor, onChange: setCursor }} label={t('live.chartLead')} headroom={LABEL}
          valueText={(i) => `${fmtMinutes(series.t[i])}, ${value(i)}`}
          xTicks={[{ value: series.t[0], text: fmtMinutes(series.t[0]), edge: 'start' }, { value: series.t[series.t.length - 1], text: fmtMinutes(game.gameTime), edge: 'end' }]}
          over={(x) => (
            <>
              {max > 0 || min >= 0 ? <span className="lv-side-label top">{t('live.youAhead')}</span> : null}
              {min < 0 || max <= 0 ? <span className="lv-side-label bottom">{t('live.theyAhead')}</span> : null}
              {max > 0 ? <span className="lv-peak top num" style={beside(maxAt, x)}>{fmtSigned(locale, max)}</span> : null}
              {min < 0 ? <span className="lv-peak bottom num" style={beside(minAt, x)}>{fmtSigned(locale, min)}</span> : null}
            </>
          )} />
      ) : <p className="muted">{t('live.chartWait')}</p>}
    </section>
  );
}
