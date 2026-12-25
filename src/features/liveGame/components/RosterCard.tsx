// One player in a lane column: champion, name in the team's colour, rank and the champion in a
// line. Hover previews the full brief; click or Enter opens it.
import type { Role } from '../../../core/data/types.ts';
import type { Brief, EnemyKeystone } from '../../../core/recommendation/generatedTypes.ts';
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { TooltipController } from '../../../shared/ui/overlays/TooltipController.ts';
import { useTooltip } from '../../../shared/ui/overlays/useTooltip.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { playerSubject } from '../loadingDetail.ts';
import { rankName, shortBrief } from '../loadingText.ts';
import { LoadingDetail } from './LoadingDetail.tsx';
import { PlayerBrief } from './PlayerBrief.tsx';

interface Props {
  player: RosterEntry;
  side: 'ally' | 'enemy';
  me: boolean;
  // The role of the column the player sits in; a different own role is written out.
  column: Role | null;
  brief: Brief | null;
  watch: EnemyKeystone | null;
}

export function RosterCard({ player: p, side, me, column, brief, watch }: Props) {
  const t = useT();
  const data = useGameData();
  const modal = useService(ModalController);
  const tooltip = useService(TooltipController);
  const preview = useTooltip(() => <PlayerBrief player={p} side={side} me={me} brief={brief} watch={watch} />);
  const open = () => {
    tooltip.hide();
    modal.open({ title: t('loading.details'), body: <LoadingDetail subject={playerSubject(p)} /> });
  };
  const rank = rankName(p.rank, t);
  const own = column && p.position !== column ? (p.position ? t(`role.${p.position}`) : t('loading.unknownRole')) : '';
  return (
    <div className={`ld-player ${side}`} {...preview}>
      <ChampIcon id={p.championId} />
      <div className="ld-text">
        <button type="button" className="ld-name" onClick={open} aria-haspopup="dialog">
          {me ? t('draft.you') : p.championId ? data.champName(p.championId) : t('draft.empty')}
        </button>
        {rank ? <span className="ld-small">{rank}</span> : null}
        {own ? <span className="ld-small">{own}</span> : null}
        <span className="ld-brief">{shortBrief(brief, t)}</span>
      </div>
    </div>
  );
}
