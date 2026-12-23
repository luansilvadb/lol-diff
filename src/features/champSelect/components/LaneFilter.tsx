// The lane filter of the champion selector.
import { ROLES, type Role } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function LaneFilter({ value, onChange }: { value: Role | null; onChange: (role: Role | null) => void }) {
  const t = useT();
  return (
    <div className="draft-lanes" role="group" aria-label={t('draft.laneFilter')}>
      {[null, ...ROLES].map((r) => (
        <button key={r ?? 'all'} type="button" className="draft-lane" aria-pressed={value === r} onClick={() => onChange(r)}>
          {t(r ? `role.${r}` : 'draft.allLanes')}
          {value === r ? <span className="hz" aria-hidden="true" /> : null}
        </button>
      ))}
    </div>
  );
}
