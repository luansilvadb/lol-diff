// The scoreboard: who the player is and how they are doing, kills, objectives, time and item
// gold lead of both teams.
import { useRef } from 'react';
import type { Role } from '../../../../core/data/types.ts';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useEntrance } from '../../../../shared/hooks/useEntrance.ts';
import { fmtMinutes, leadTone } from '../../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { Counter } from '../../../../shared/ui/motion/Counter.tsx';
import { useGameData } from '../../../database/index.ts';
import { itemGoldOf } from '../../chartData.ts';
import { fmtNum, shortKda } from '../../format.ts';
import { titleSize } from '../../headline.ts';
import { useFitName } from '../../hooks/useFitName.ts';
import { KillCount } from './KillCount.tsx';
import { TeamScore } from './TeamScore.tsx';

export function MatchHeader({ game, role }: { game: PlayingGame; role: Role | null }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const name = data.champ(game.me.championId) ? data.champName(game.me.championId) : game.me.championId ?? '';
  const ally = itemGoldOf(game.allies);
  const enemy = itemGoldOf(game.enemies);
  const diff = ally - enemy;
  const title = useFitName(name);
  const lead = (by: number) => (Math.round(by) === 0 ? t('live.goldEven') : t(by > 0 ? 'live.goldAhead' : 'live.goldBehindBy', { n: fmtNum(locale, Math.abs(by)) }));
  const head = useRef<HTMLElement>(null);
  useEntrance(head, null, { from: 'translateY(-12px)' });
  return (
    <section ref={head} className="lv-head" aria-label={t('live.matchLabel')}>
      <div className="lv-me">
        <h1 ref={title} className={`disp ${titleSize(name)}`}>{name}</h1>
        <div>
          <strong>{role ? t('live.roleLevel', { role: t(`role.${role}`), level: game.me.level }) : t('live.levelN', { n: game.me.level })}</strong>
          <span className="num">{t('live.kdaCs', { kda: shortKda(game.me.scores), cs: game.me.scores.creepScore })}</span>
        </div>
      </div>
      <div className="lv-score">
        <TeamScore objectives={game.objectives.ally} side="ally" />
        <KillCount side="ally" kills={game.objectives.ally.kills} />
        <div className="lv-clock" title={t('live.goldTotals', { ally: fmtNum(locale, ally), enemy: fmtNum(locale, enemy) })}>
          <span className="lv-time cap num">{fmtMinutes(game.gameTime)}</span>
          <span className={`lv-lead num ${leadTone(diff)}`}><Counter value={diff} format={lead} /></span>
        </div>
        <KillCount side="enemy" kills={game.objectives.enemy.kills} />
        <TeamScore objectives={game.objectives.enemy} side="enemy" />
      </div>
    </section>
  );
}
