// The match's charts in one panel: who was ahead in gold (items, from the app's record; earned,
// from the client), the player against the lane opponent, and damage. Only those with data show.
import { useState } from 'react';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { leadReading, offeredViews, shownView, type ChartView, type LeadReading } from '../chartViews.ts';
import type { GoldViews } from '../goldViews.ts';
import type { PostTeam } from '../postGameModel.ts';
import { ChartFoot } from './ChartFoot.tsx';
import { ChartPlot } from './ChartPlot.tsx';

const TITLES: Record<ChartView, string> = { items: 'chartItems', team: 'chartTeam', duel: 'chartDuel', damage: 'chartDamage' };
// The player's side first.
const LEGENDS: Record<ChartView, string[]> = {
  items: ['postgame.aheadAlly', 'postgame.aheadEnemy'],
  team: ['postgame.aheadAlly', 'postgame.aheadEnemy'],
  duel: ['postgame.aheadYou', 'postgame.aheadRival'],
  damage: ['draft.allies', 'draft.enemies'],
};

interface Props { views: GoldViews; teams: PostTeam[]; damage: boolean; waiting: boolean }

export function PostGameChart({ views, teams, damage, waiting }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const [chosen, setChosen] = useState<ChartView | null>(null);
  const [picked, setPicked] = useState<number | null>(null);
  const offered = offeredViews(views, damage);
  const view = shownView(chosen, offered);
  const lead = leadReading(views, view, picked, locale);
  const rival = views.duel?.rival ? data.champName(views.duel.rival) : '';
  const title = t(`postgame.${TITLES[view ?? 'team']}`, { champ: rival });
  const choose = (next: ChartView) => { setChosen(next); setPicked(null); };

  return (
    <section className="sup pg-chart" aria-label={title}>
      <div className="pg-chart-head">
        <h2>{title}</h2>
        {view ? <ChartLegend view={view} rival={rival} /> : null}
        {lead ? <ChartPoint lead={lead} /> : null}
      </div>
      <ChartPlot lead={lead} view={view} label={title} teams={teams} waiting={waiting} onPick={setPicked} />
      <ChartFoot points={lead?.points} offered={offered} view={view} rival={rival} onChoose={choose} />
    </section>
  );
}

function ChartLegend({ view, rival }: { view: ChartView; rival: string }) {
  const t = useT();
  return LEGENDS[view].map((key, i) => <span key={key} className={`pg-legend ${i ? 'enemy' : 'ally'}`}>{t(key, { champ: rival })}</span>);
}

function ChartPoint({ lead: { moment, pair, value, tone } }: { lead: LeadReading }) {
  return <span className="num pg-point">{moment}{pair ? <span>{pair}</span> : null}<strong className={`cap ${tone}`}>{value}</strong></span>;
}
