// Item gold of the ten players, richest first. The mark before each name says the side.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';

export function PlayerGold({ game }: { game: PlayingGame }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const players = [...game.allies.map((p) => ({ p, side: 'ally' })), ...game.enemies.map((p) => ({ p, side: 'enemy' }))].sort((a, b) => b.p.itemGold - a.p.itemGold);
  const top = Math.max(1, ...players.map(({ p }) => p.itemGold));
  return (
    <section className="sup lv-card lv-player-gold">
      <div className="lv-series-head">
        <h2>{t('live.chartPlayers')}</h2>
        <span className="lv-legend"><span><i className="dot ally" />{t('draft.allies')}</span><span><i className="dot enemy" />{t('draft.enemies')}</span></span>
      </div>
      <ul className="num">
        {players.map(({ p, side }) => {
          const me = p.name === game.me.name;
          return (
            <li key={p.name} className={`${side} ${me ? 'me' : ''}`}>
              <ChampIcon id={p.championId} size="xs" />
              <i className={`dot ${side}`} aria-label={t(side === 'ally' ? 'draft.allies' : 'draft.enemies')} role="img" />
              <span>{me ? t('draft.you') : data.champName(p.championId)}</span>
              <span className="lv-bar"><i style={{ width: `${(p.itemGold / top) * 100}%` }} /></span>
              <span>{fmtNum(locale, p.itemGold)}</span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
