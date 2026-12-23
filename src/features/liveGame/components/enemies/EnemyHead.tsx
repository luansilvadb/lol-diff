// Who the chosen enemy is: player name and rank, respawn, keystone and spells, and their sheet.
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { RuneIcon, SummonerIcon, useGameData } from '../../../database/index.ts';
import { usePlayerSheet } from '../../../matchHistory/index.ts';
import { gameName } from '../../format.ts';
import { rankText } from '../../rankText.ts';

export function EnemyHead({ player: p, opponent }: { player: LivePlayer; opponent: boolean }) {
  const t = useT();
  const data = useGameData();
  const openPlayer = usePlayerSheet();
  const rank = rankText(t, p.rank);
  const name = data.champName(p.championId);
  const role = p.position ? t('live.roleLevel', { role: t(`role.${p.position}`), level: p.level }) : t('live.levelN', { n: p.level });
  return (
    <div className="lv-enemy-head">
      <h2 className="disp">{name}</h2>
      <div className="lv-enemy-id" title={rank.title || undefined}>
        <strong>{opponent ? t('live.yourOpponent') : role}</strong>
        <span>{[gameName(p.name), rank.tier, rank.detail].filter(Boolean).join(', ')}</span>
      </div>
      {p.dead ? (
        <div className="lv-enemy-dead"><span>{t('live.deadBack')}</span><strong className="cap num">{t('live.seconds', { n: p.respawn })}</strong></div>
      ) : null}
      <div className="lv-enemy-loadout">
        {p.keystone ? <RuneIcon id={p.keystone} /> : null}
        {p.spells.map((id, i) => <SummonerIcon key={i} id={id} />)}
      </div>
      <button type="button" className="btn" onClick={() => openPlayer(p, { ally: false })}>{t('live.openProfile')}</button>
    </div>
  );
}
