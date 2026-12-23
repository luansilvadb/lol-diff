// Everything known about a player before the match: champion, role, rank with record, the full
// champion brief and, for the lane opponent, the keystone to watch out for.
import type { EnemyKeystone } from '../../../core/engine/runes.ts';
import type { Brief } from '../../../core/engine/team/briefs.ts';
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RankBadge } from '../../../shared/ui/RankBadge.tsx';
import { RoleBadge } from '../../../shared/ui/RoleBadge.tsx';
import { WatchLine } from '../../builds/index.ts';
import { BriefLine } from '../../champSelect/index.ts';
import { useGameData } from '../../database/index.ts';

interface Props { player: RosterEntry; side: 'ally' | 'enemy'; me: boolean; brief: Brief | null; watch: EnemyKeystone | null }

export function PlayerBrief({ player: p, side, me, brief, watch }: Props) {
  const t = useT();
  const data = useGameData();
  return (
    <div className="ld-detail">
      <h3 className={`ld-${side}`}>{p.championId ? data.champName(p.championId) : t('draft.empty')}{me ? <span className="chip teal">{t('draft.you')}</span> : null}</h3>
      <div className="ld-detail-line">
        <RoleBadge role={p.position} />
        <RankBadge rank={p.rank} />
      </div>
      <BriefLine brief={brief} />
      <WatchLine entry={watch} />
    </div>
  );
}
