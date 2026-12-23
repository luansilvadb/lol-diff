// The pool of each role: a click on a champion takes it out, the plus goes to the search.
import { ROLES, type Role } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import type { Pool } from '../pool.ts';
import { PoolLane } from './PoolLane.tsx';

interface Props {
  pool: Pool;
  role: Role;
  onRole: (role: Role) => void;
  onToggle: (role: Role, id: string) => void;
  onAdd: (role: Role) => void;
}

export function PoolPanel({ pool, role, onRole, onToggle, onAdd }: Props) {
  const t = useT();
  return (
    <section className="sup set-panel set-pool" aria-label={t('settings.pool')}>
      <div className="set-pool-head">
        <h2 className="set-h2">{t('settings.pool')}</h2>
        <span className="set-note">{t('settings.poolHint')}</span>
      </div>
      <div className="set-lanes">
        {ROLES.map((r) => (
          <PoolLane key={r} role={r} ids={pool[r] || []} on={r === role} onSelect={() => onRole(r)} onRemove={(id) => onToggle(r, id)} onAdd={() => onAdd(r)} />
        ))}
      </div>
    </section>
  );
}
