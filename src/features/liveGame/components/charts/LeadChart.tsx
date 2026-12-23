// The item gold lead over the match, with the objectives that happened along the way.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { fmtMinutes, leadTone } from '../../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { LeadPlot } from '../../../../shared/ui/charts/LeadPlot.tsx';
import type { PlotCursor } from '../../../../shared/ui/charts/PlotFrame.tsx';
import { timeTicks } from '../../../../shared/ui/charts/plot.ts';
import { useWidth } from '../../../../shared/ui/charts/useWidth.ts';
import { markedEvents, type MatchSeries } from '../../chartData.ts';
import { fmtSigned } from '../../format.ts';
import { ChartMarkers } from './ChartMarkers.tsx';

const LEFT = 50;
const HEADROOM = 40;
// An event this close to the instant being read is named in the reading.
const NEAR = 15;

export function LeadChart({ game, series, cursor }: { game: PlayingGame; series: MatchSeries; cursor: PlotCursor }) {
  const t = useT();
  const { locale } = useTranslator();
  const [ref, width] = useWidth<HTMLDivElement>();
  const xs = series.t;
  const last = xs.length - 1;
  const index = cursor.index !== null && cursor.index <= last ? cursor.index : last;
  const events = markedEvents(game.feed, xs[0], xs[last]);
  const names = events.map((e) => (e.type === 'dragons' ? t(`dragon.${e.dragon}`) : t(`obj.${e.type}`)));
  const near = cursor.index === null ? [] : events.flatMap((e, i) => (Math.abs(e.t - xs[index]) <= NEAR ? [`${names[i]} (${t(e.team === 'enemy' ? 'draft.enemies' : 'draft.allies')})`] : []));
  const value = (i: number) => fmtSigned(locale, series.lead[i]);
  return (
    <section className="sup lv-card lv-chart-lead">
      <div className="lv-chart-head" title={t('live.chartLeadHint')}>
        <h2>{t('live.chartLead')}</h2>
        <span className="lv-legend"><span><i className="square ally" />{t('live.youAhead')}</span><span><i className="square enemy" />{t('live.theyAhead')}</span></span>
        <span className="lv-reading num">
          {near.length ? <em>{near.join(', ')}</em> : null}{fmtMinutes(xs[index])} <strong className={`cap ${leadTone(series.lead[index])}`}>{value(index)}</strong>
        </span>
      </div>
      <div className="lv-plot-box" ref={ref}>
        <LeadPlot xs={xs} ys={series.lead} cursor={cursor} label={t('live.chartLead')} left={LEFT} headroom={HEADROOM} yFormat={(v) => fmtSigned(locale, v)}
          valueText={(i) => `${fmtMinutes(xs[i])}, ${value(i)}`}
          xTicks={[...timeTicks([xs[0], xs[last]], 6).map((v) => ({ value: v, text: fmtMinutes(v) })), { value: xs[last], text: fmtMinutes(game.gameTime), edge: 'end' as const }]}
          over={(x) => <ChartMarkers events={events} names={names} x={x} width={width - LEFT} headroom={HEADROOM} />} />
      </div>
    </section>
  );
}
