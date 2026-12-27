// What the build is for (opponent and role) and what can be sent to the client, with why not
// when it cannot. Only what was worked out for this very question is sent.
import { ROLES, type Role } from '../../../core/data/types.ts';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import type { BuildTarget } from '../BuildService.ts';
import { useExports } from '../hooks/useExports.ts';
import type { Found } from '../tuning.ts';
import { OpponentSelect } from './OpponentSelect.tsx';

interface Props {
  choice: BuildTarget;
  choose: (patch: Partial<BuildTarget>) => void;
  build: Build | null;
  found: Found;
  connected: boolean;
  inChampSelect: boolean;
}

export function BuildActions({ choice, choose, build, found, connected, inChampSelect }: Props) {
  const t = useT();
  const exports = useExports();
  const [items, runes] = [found.items && !found.again, found.runes && !found.again];
  const why = !connected ? t('build.needClient') : inChampSelect ? null : t('loadout.needChampSelect');
  return (
    <div className="cp-actions">
      <OpponentSelect choice={choice} choose={choose} />
      <label className="cp-field">
        {t('champions.role')}
        <select value={choice.role ?? ''} onChange={(e) => choose({ role: e.target.value as Role })}>
          {ROLES.map((r) => <option key={r} value={r}>{t(`role.${r}`)}</option>)}
        </select>
      </label>
      <button type="button" className="btn primary" disabled={!connected || !items} onClick={() => { if (build) void exports.itemSet(build); }}>
        {t('build.export')}
      </button>
      <button type="button" className="btn" disabled={!connected || !runes || !build?.runes} onClick={() => { if (build) void exports.runes(build); }}>
        {t('build.applyRunes')}
      </button>
      <button type="button" className="btn" disabled={!inChampSelect || !runes} onClick={() => { if (build) void exports.spells(build); }}>
        {t('loadout.exportSpells')}
      </button>
      {why ? <p className="cp-why">{why}</p> : null}
    </div>
  );
}
