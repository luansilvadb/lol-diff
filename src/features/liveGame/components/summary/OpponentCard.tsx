// The lane opponent: dead or alive, level, item gold and CS against the player's. Its head opens
// them in the Enemies tab.
import * as m from 'motion/react-m';
import type { LivePlayer, PlayingGame } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { POP } from '../../../../shared/ui/motion/transitions.ts';
import { ChampIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';
import { rankName } from '../../loadingText.ts';

export function OpponentCard({ game, opp, onOpen }: { game: PlayingGame; opp: LivePlayer | null; onOpen: () => void }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  if (!opp) {
    return (
      <section className="sup lv-card lv-opp unknown">
        <h2 className="cap">{t('live.oppUnknown')}</h2>
        <p>{t('live.oppUnknownHint')}</p>
        <button type="button" className="btn" onClick={onOpen}>{t('live.seeEnemies')}</button>
      </section>
    );
  }
  const me = game.me;
  const name = data.champName(opp.championId);
  const rank = rankName(opp.rank, t);
  const rows: [string, number, number][] = [
    [t('live.levelWord'), me.level, opp.level], [t('live.itemGold'), me.itemGold, opp.itemGold], [t('live.cs'), me.scores.creepScore, opp.scores.creepScore],
  ];
  return (
    <section className={`sup lv-card lv-opp ${opp.dead ? 'dead' : ''}`} aria-label={t('draft.laneOpponent')}>
      <button type="button" className="lv-opp-head" onClick={onOpen} title={t('live.openEnemy')}>
        <span className="lv-portrait"><ChampIcon id={opp.championId} /></span>
        <span className="lv-opp-name">
          <strong className="cap">{name}</strong>
          <span>{opp.dead ? t('live.deadBack') : rank ? t('live.oppRank', { rank }) : t('draft.laneOpponent')}</span>
        </span>
        {opp.dead ? <m.strong className="lv-respawn cap num" initial={{ scale: 0.5, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} transition={POP}>{t('live.seconds', { n: opp.respawn })}</m.strong> : null}
      </button>
      <table className="lv-duel num" aria-label={t('live.youAnd', { champ: opp.championId ?? t('live.unknownChampion') })}>
        <tbody>
          {rows.map(([label, mine, theirs]) => (
            <tr key={label}><td>{fmtNum(locale, mine)}</td><th scope="row">{label}</th><td>{fmtNum(locale, theirs)}</td></tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
