// What can be done with the setup of the strip: apply the runes and, in champion select, the spells
// (by hand: see the build).
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { useExports } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';

interface Props { build: Build | null; live: boolean; onBuild: () => void }

export function KitActions({ build, live, onBuild }: Props) {
  const t = useT();
  const exports = useExports();
  const { connected } = useStore(useService(ClientService).store).lcu;
  return (
    <div className="draft-kit-actions">
      <button type="button" className="btn primary" disabled={!connected || !build?.runes} title={connected ? undefined : t('build.needClient')}
        onClick={() => { if (build) void exports.runes(build); }}>
        {t('draft.applyRunes')}
      </button>
      {live ? (
        <button type="button" className="btn" disabled={!connected || !build} title={connected ? undefined : t('loadout.needChampSelect')}
          onClick={() => { if (build) void exports.spells(build); }}>
          {t('loadout.exportSpells')}
        </button>
      ) : <button type="button" className="btn" onClick={onBuild}>{t('draft.showBuild')}</button>}
    </div>
  );
}
