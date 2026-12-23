// The match so far in charts: the gold lead with its objectives, both teams' gold and kills,
// item gold per player and the latest events. The three time charts share one cursor.
import { useState } from 'react';
import { AnimatePresence } from 'motion/react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { matchSeries } from '../../chartData.ts';
import { feedKeys } from '../../feedKeys.ts';
import { EventRow } from './EventRow.tsx';
import { LeadChart } from './LeadChart.tsx';
import { PlayerGold } from './PlayerGold.tsx';
import { TeamSeries } from './TeamSeries.tsx';

export function ChartsTab({ game }: { game: PlayingGame }) {
  const t = useT();
  const [index, setIndex] = useState<number | null>(null);
  const cursor = { index, onChange: setIndex };
  const series = matchSeries(game);
  const events = game.feed.slice(0, 25);
  const keys = feedKeys(events);
  const ready = series.t.length > 1;
  return (
    <div className="lv-charts">
      <div className="lv-charts-main">
        {ready ? (
          <>
            <LeadChart game={game} series={series} cursor={cursor} />
            <div className="lv-charts-pair">
              <TeamSeries title={t('live.chartTeamGold')} xs={series.t} ally={series.ally} enemy={series.enemy} floor={1000} cursor={cursor} />
              <TeamSeries title={t('live.chartKills')} xs={series.t} ally={series.allyKills} enemy={series.enemyKills} step cursor={cursor} />
            </div>
          </>
        ) : <section className="sup lv-card lv-wait">{t('live.chartWait')}</section>}
      </div>
      <div className="lv-charts-side">
        <PlayerGold game={game} />
        <section className="sup lv-card lv-feed">
          <h2>{t('live.feed')}</h2>
          {game.feed.length ? (
            <ol tabIndex={0} aria-label={t('live.feed')}>
              <AnimatePresence initial={false}>{events.map((e, i) => <EventRow key={keys[i]} event={e} mine={game.me.championId} />)}</AnimatePresence>
            </ol>
          ) : <p className="lv-note">{t('live.feedEmpty')}</p>}
        </section>
      </div>
    </div>
  );
}
