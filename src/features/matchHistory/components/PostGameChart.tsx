// The match's charts in one panel: who was ahead in gold (items, from the app's record; earned,
// from the client), the player against the lane opponent, and damage. Only those with data show.
import { useState } from 'react';
import { fmtMinutes } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import type { GoldViews, LeadPoint } from '../goldViews.ts';
import type { PostTeam } from '../postGameModel.ts';
import { fmtInt, fmtLead } from '../postGameText.ts';
import { DamageBars } from './DamageBars.tsx';
import { LeadChart } from './LeadChart.tsx';

type View = 'items' | 'team' | 'duel' | 'damage';
const TITLES: Record<View, string> = { items: 'chartItems', team: 'chartTeam', duel: 'chartDuel', damage: 'chartDamage' };

interface Props { views: GoldViews; teams: PostTeam[]; damage: boolean; waiting: boolean }

export function PostGameChart({ views, teams, damage, waiting }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const [chosen, setChosen] = useState<View | null>(null);
  const [picked, setPicked] = useState<number | null>(null);
  const offered: View[] = [views.items && 'items', views.team && 'team', views.duel && 'duel', damage && 'damage'].filter((v): v is View => !!v);
  const view = chosen && offered.includes(chosen) ? chosen : offered[0] ?? null;
  const points: LeadPoint[] | null = view === 'items' ? views.items : view === 'team' ? views.team : view === 'duel' ? views.duel?.lead ?? null : null;
  const rival = views.duel?.rival ? data.champName(views.duel.rival) : '';
  const title = t(`postgame.${TITLES[view ?? 'team']}`, { champ: rival });
  const legend = view === 'damage' ? ['draft.allies', 'draft.enemies'] : view === 'duel' ? ['postgame.aheadYou', 'postgame.aheadRival'] : ['postgame.aheadAlly', 'postgame.aheadEnemy'];
  const index = points && picked !== null ? Math.min(picked, points.length - 1) : null;
  const shown = points ? index ?? points.length - 1 : 0;
  const amounts = view === 'duel' ? views.duel?.amounts[shown] : undefined;
  const moment = points ? fmtMinutes(points[shown][0] * 60) : '';
  const value = points ? fmtLead(points[shown][1], locale) : '';
  const pair = amounts ? `${fmtInt(amounts.mine, locale)} x ${fmtInt(amounts.theirs, locale)}` : '';

  return (
    <section className="sup pg-chart" aria-label={title}>
      <div className="pg-chart-head">
        <h2>{title}</h2>
        {view ? legend.map((key, i) => <span key={key} className={`pg-legend ${i ? 'enemy' : 'ally'}`}>{t(key, { champ: rival })}</span>) : null}
        {points ? <span className="num pg-point">{moment}{pair ? <span>{pair}</span> : null}<strong className="cap">{value}</strong></span> : null}
      </div>
      {points ? <LeadChart points={points} label={title} index={index} valueText={[moment, pair, value].filter(Boolean).join(', ')} onPick={setPicked} />
        : view === 'damage' ? <DamageBars teams={teams} />
          : <div className="pg-plot pg-no-chart">{waiting ? <><span className="pg-wait" /><span className="sr-only">{t('player.loading')}</span></> : <p>{t('history.noTimeline')}</p>}</div>}
      <div className="num pg-chart-foot">
        <span>{points ? fmtMinutes(points[0][0] * 60) : ''}</span>
        {offered.length > 1 ? (
          <div className="pg-views">
            {offered.map((v) => (
              <button type="button" key={v} aria-pressed={v === view} onClick={() => { setChosen(v); setPicked(null); }}>
                {t(`postgame.view.${v}`, { champ: rival })}
              </button>
            ))}
          </div>
        ) : null}
        <span>{points ? fmtMinutes(points[points.length - 1][0] * 60) : ''}</span>
      </div>
    </section>
  );
}
