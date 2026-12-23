// A player in the lane table: champion, name and level. A click opens the player sheet.
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../../database/index.ts';
import { usePlayerSheet } from '../../../matchHistory/index.ts';
import { gameName } from '../../format.ts';

export function LaneCell({ player: p, ally, me }: { player: LivePlayer; ally: boolean; me: boolean }) {
  const t = useT();
  const data = useGameData();
  const openPlayer = usePlayerSheet();
  const name = data.champName(p.championId);
  const title = [gameName(p.name), p.dead ? t('live.backIn', { n: p.respawn }) : ''].filter(Boolean).join(' · ');
  return (
    <button type="button" className={`lv-cell ${p.dead ? 'dead' : ''}`} title={title} onClick={() => openPlayer(p, { ally })}>
      <ChampIcon id={p.championId} size="sm" />
      <span>{me ? <strong>{t('draft.you')}</strong> : name} <small className="num">{p.level}</small></span>
    </button>
  );
}
