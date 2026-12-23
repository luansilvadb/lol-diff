// Lane against lane: one column per role, the player's side on top, the player's lane lit.
import { useRef, type CSSProperties } from 'react';
import type { EnemyKeystone } from '../../../core/engine/runes.ts';
import type { TeamNotes } from '../../../core/engine/team/teamNotes.ts';
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import type { Lane } from '../loadingModel.ts';
import { RosterCard } from './RosterCard.tsx';

interface Props { lanes: Lane[]; notes: TeamNotes; me: RosterEntry | null; opponent: RosterEntry | null; keystone: EnemyKeystone | null }

export function LaneBoard({ lanes, notes, me, opponent, keystone }: Props) {
  const t = useT();
  const board = useRef<HTMLElement>(null);
  useEntrance(board, null, { from: 'translateY(22px)', delay: 0.35 });
  return (
    <section ref={board} className="sup ld-board" aria-label={t('loading.lanesLabel')} style={{ '--lanes': lanes.length } as CSSProperties}>
      {lanes.map((lane, i) => (
        <div key={i} className={`ld-lane ${lane.mine ? 'mine' : ''}`}>
          <h3>{lane.role ? t(`role.${lane.role}`) : t('loading.unknownRole')}</h3>
          {[lane.first, lane.second].map((p, row) => (p ? (
            <RosterCard key={p.puuid ?? row} player={p} side={row ? 'enemy' : 'ally'} me={p === me} column={lane.role}
              brief={p.championId ? notes.briefs[p.championId] ?? null : null} watch={p === opponent ? keystone : null} />
          ) : <div key={row} className="ld-player ld-vacant"><div className="champ-icon empty" /><span className="ld-small">{t('draft.empty')}</span></div>))}
        </div>
      ))}
    </section>
  );
}
