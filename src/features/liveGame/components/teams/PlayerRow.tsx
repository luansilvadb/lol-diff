// One player of the teams table. A click anywhere on the row opens the player sheet; the name is
// the button the keyboard reaches. Ordered another way, the row moves to its new place.
import * as m from 'motion/react-m';
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { FillBar } from '../../../../shared/ui/motion/FillBar.tsx';
import { GLIDE } from '../../../../shared/ui/motion/transitions.ts';
import { ChampIcon, ItemIcon, useGameData } from '../../../database/index.ts';
import { usePlayerSheet } from '../../../matchHistory/index.ts';
import { csPerMinute, fmtDec, fmtNum, gameName, shortKda } from '../../format.ts';
import { rankText } from '../../rankText.ts';

interface Props { player: LivePlayer; place: number; ally: boolean; who: 'me' | 'opponent' | ''; gameTime: number; maxGold: number }

export function PlayerRow({ player: p, place, ally, who, gameTime, maxGold }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const openPlayer = usePlayerSheet();
  const rank = rankText(t, p.rank);
  const second = who === 'me' ? t('draft.you') : who === 'opponent' ? t('live.nameOpponent', { name: gameName(p.name) }) : gameName(p.name);
  return (
    <m.tr className={`lv-player ${who} ${p.dead ? 'dead' : ''}`} onClick={() => openPlayer(p, { ally })} layout="position" layoutDependency={place} transition={GLIDE}>
      <td>
        <button type="button" className="lv-player-name" title={t('live.clickPlayer')}>
          <ChampIcon id={p.championId} size="sm" />
          <span>
            <span><strong>{data.champName(p.championId)}</strong> <small className="lv-level">{p.level}</small>{p.dead ? <em>{t('live.backIn', { n: p.respawn })}</em> : null}</span>
            <small>{second}</small>
          </span>
        </button>
      </td>
      <td>{p.position ? t(`role.${p.position}`) : ''}</td>
      <td title={rank.title || undefined}>{rank.tier}<small>{rank.detail}</small></td>
      <td>{shortKda(p.scores)}</td>
      <td>{fmtNum(locale, p.scores.creepScore)}<small>{t('live.perMin', { n: fmtDec(locale, csPerMinute(p.scores.creepScore, gameTime)) })}</small></td>
      <td>
        {fmtNum(locale, p.itemGold)}
        <span className={`lv-gold-bar ${ally ? 'ally' : 'enemy'}`} aria-hidden="true"><FillBar share={p.itemGold / maxGold} /></span>
      </td>
      <td>{fmtNum(locale, p.scores.wardScore)}</td>
      <td><span className="lv-items">{data.bought(p.items).map((id, i) => <ItemIcon key={`${id}-${i}`} id={id} size="sm" />)}</span></td>
    </m.tr>
  );
}
