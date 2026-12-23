// The player's role and the reset of a draft set by hand. With a role assigned by the client
// there is nothing to choose.
import { ROLES, type Role } from '../../../core/data/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import type { DraftModel } from '../types.ts';

export function DraftControls({ model, onChange }: { model: DraftModel; onChange: () => void }) {
  const t = useT();
  const service = useService(ChampSelectService);
  if (model.roleFixed) return null;
  return (
    <>
      <label className="draft-role">
        {t('draft.myRole')}
        <select className="select" value={model.myRole} onChange={(e) => { service.setRole(e.target.value as Role); onChange(); }}>
          {ROLES.map((r) => <option key={r} value={r}>{t(`role.${r}`)}</option>)}
        </select>
      </label>
      {model.live ? null : <button type="button" className="btn ghost draft-reset" onClick={() => { service.reset(); onChange(); }}>{t('draft.reset')}</button>}
    </>
  );
}
