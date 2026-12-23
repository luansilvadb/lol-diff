// Both teams' totals over the match, read at the cursor the charts share.
import { fmtMinutes } from '../../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import type { PlotCursor } from '../../../../shared/ui/charts/PlotFrame.tsx';
import { timeTicks } from '../../../../shared/ui/charts/plot.ts';
import { SeriesPlot } from '../../../../shared/ui/charts/SeriesPlot.tsx';
import { fmtNum } from '../../format.ts';

interface Props { title: string; xs: number[]; ally: number[]; enemy: number[]; step?: boolean; floor?: number; cursor: PlotCursor }

export function TeamSeries({ title, xs, ally, enemy, step, floor, cursor }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const last = xs.length - 1;
  const index = cursor.index !== null && cursor.index <= last ? cursor.index : last;
  const format = (v: number) => fmtNum(locale, v);
  return (
    <section className="sup lv-card lv-series">
      <div className="lv-series-head">
        <h2>{title}</h2>
        <span className="lv-reading num">
          {fmtMinutes(xs[index])} <i className="line ally" />{format(ally[index])} <i className="line enemy" />{format(enemy[index])}
        </span>
      </div>
      <span className="lv-legend"><span><i className="line ally" />{t('draft.allies')}</span><span><i className="line enemy" />{t('draft.enemies')}</span></span>
      <SeriesPlot xs={xs} first={ally} second={enemy} step={step} floor={floor} cursor={cursor} label={title} format={format}
        valueText={(i) => `${fmtMinutes(xs[i])}, ${t('draft.allies')} ${format(ally[i])}, ${t('draft.enemies')} ${format(enemy[i])}`}
        xTicks={timeTicks([xs[0], xs[last]], 4).map((v) => ({ value: v, text: fmtMinutes(v) })).concat({ value: xs[last], text: fmtMinutes(xs[last]) })} />
    </section>
  );
}
