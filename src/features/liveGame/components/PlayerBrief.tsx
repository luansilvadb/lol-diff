// What is known about a player before the match: champion, role and rank with their record.
import { useT } from '../../../shared/i18n/useT.ts';
import { RankBadge } from '../../../shared/ui/RankBadge.tsx';
import { RoleBadge } from '../../../shared/ui/RoleBadge.tsx';
import { useGameData } from '../../database/index.ts';
import type { Detail } from '../loadingDetail.ts';

export function PlayerBrief({ player: p, side, me }: Detail) {
  const t = useT();
  const data = useGameData();
  return (
    <div className="ld-detail">
      <h3 className={`ld-${side}`}>{p.championId ? data.champName(p.championId) : t('draft.empty')}{me ? <span className="chip">{t('draft.you')}</span> : null}</h3>
      <div className="ld-detail-line">
        <RoleBadge role={p.position} />
        <RankBadge rank={p.rank} />
      </div>
    </div>
  );
}
