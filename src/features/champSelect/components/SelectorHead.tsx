// Which slot the champion selector is filling, with the ways out of it.
import { ROLES } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { CloseButton } from '../../../shared/ui/CloseButton.tsx';
import type { Target } from '../types.ts';

interface Props { target: Target; mine: boolean; filled: boolean; onClear: () => void; onClose: () => void }

export function SelectorHead({ target, mine, filled, onClear, onClose }: Props) {
  const t = useT();
  const lane = t(`role.${ROLES[target.index]}`).toLowerCase();
  const title = target.kind === 'ban'
    ? t(target.side === 'ally' ? 'draft.banAlly' : 'draft.banEnemy')
    : t(mine ? 'draft.pickerMine' : target.side === 'ally' ? 'draft.pickerAlly' : 'draft.pickerEnemy', { role: lane });
  return (
    <div className="draft-picker-head">
      <h2 className="cap">{title}</h2>
      <span className="spacer" />
      {filled ? <button type="button" className="btn small ghost" onClick={onClear}>{t('picker.clear')}</button> : null}
      <CloseButton onClick={onClose} />
    </div>
  );
}
