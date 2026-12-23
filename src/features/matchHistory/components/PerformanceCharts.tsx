// How the account did over time, per queue and per role.
import type { Analysis } from '../../../core/matches/analyzeGames.ts';
import { pct } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { BarList } from '../../../shared/ui/charts/BarList.tsx';
import { COLORS } from '../../../shared/ui/charts/chartLayout.ts';
import { LineChart } from '../../../shared/ui/charts/LineChart.tsx';
import { RoleBadge } from '../../../shared/ui/RoleBadge.tsx';

export function PerformanceCharts({ analysis: a }: { analysis: Analysis }) {
  const t = useT();
  const { locale } = useTranslator();
  const bar = (games: number, winrate: number | null) => ({ value: games, color: COLORS.gold, text: `${games} · ${pct(winrate)}` });
  return (
    <>
      <div className="hs-two">
        <section className="sup hs-box" aria-label={t('history.chartWinrate')}>
          <h2>{t('history.chartWinrate')}</h2>
          <LineChart series={[{ label: t('history.rolling'), color: COLORS.gold, points: a.trend.map((x, i) => [i + 1, Math.round((x.winrate || 0) * 100)]) }]}
            yMin={0} yMax={100} yFmt={(v) => `${v}%`} xFmt={(v) => `#${v}`} />
          <p className="hs-soft">{t('history.chartWinrateHint')}</p>
        </section>
        <section className="sup hs-box" aria-label={t('history.chartKda')}>
          <h2>{t('history.chartKda')}</h2>
          <LineChart series={[{ label: 'KDA', color: COLORS.ally, points: a.trend.map((x, i) => [i + 1, x.kda || 0]) }]} yMin={0} xFmt={(v) => `#${v}`}
            yFmt={(v) => v.toLocaleString(locale)} />
        </section>
      </div>
      <div className="hs-two">
        <section className="sup hs-box" aria-label={t('history.byType')}>
          <h2>{t('history.byType')}</h2>
          <BarList rows={a.byType.map((x) => ({ label: t(`queue.${x.key}`), ...bar(x.games, x.winrate) }))} />
        </section>
        <section className="sup hs-box" aria-label={t('player.roles')}>
          <h2>{t('player.roles')}</h2>
          {a.byRole.length ? <BarList rows={a.byRole.map((x) => ({ label: <RoleBadge role={x.key} />, ...bar(x.games, x.winrate) }))} />
            : <p className="hs-soft">{t('history.noRoles')}</p>}
        </section>
      </div>
    </>
  );
}
