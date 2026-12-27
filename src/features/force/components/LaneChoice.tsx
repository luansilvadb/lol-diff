// The five lanes. The ones still to be proven can be chosen too: the list says why it is empty.
import { ROLES, type Role } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';

export function LaneChoice({ value, onChange }: { value: Role; onChange: (role: Role) => void }) {
  const t = useT();
  return (
    <div className="force-lanes" role="group" aria-label={t('draft.laneFilter')}>
      {ROLES.map((role) => (
        <FilterChip key={role} group="force-lane" active={role === value} onClick={() => onChange(role)}>{t(`role.${role}`)}</FilterChip>
      ))}
    </div>
  );
}
