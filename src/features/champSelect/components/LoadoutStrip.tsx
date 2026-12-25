// Keystone, summoner spells and starting items of the champion in focus, with what can be done
// with them: apply the runes and, in champion select, the spells (by hand: see the build).
import { useRef } from 'react';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useExports } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { ItemIcon, SummonerIcon } from '../../database/index.ts';
import { KitRunes } from './KitRunes.tsx';

interface Props { build: Build | null; live: boolean; onDetails: () => void; onBuild: () => void }

export function LoadoutStrip({ build, live, onDetails, onBuild }: Props) {
  const t = useT();
  const exports = useExports();
  const strip = useRef<HTMLDivElement>(null);
  // The same setup for another champion has nothing new to show.
  const setup = build ? [build.runes?.selectedPerkIds[0], ...build.spells.ids, ...build.starters.map((s) => s.id)].join() : '';
  useEntrance(strip, setup, { items: '.rune-icon, .draft-kit-icons > *', from: 'scale(0.7)' });
  useEntrance(strip, setup, { items: '.draft-kit-runes strong, .draft-kit-runes span', from: 'translateX(-10px)' });
  const { connected } = useStore(useService(ClientService).store).lcu;
  return (
    <div ref={strip} className="sup draft-kit">
      <KitRunes runes={build?.runes} onDetails={onDetails} />
      <div className="draft-kit-icons">
        {build?.spells.ids.map((id) => <SummonerIcon key={id} id={id} />)}
        <span className="draft-kit-gap" />
        {build?.starters.map((s) => <ItemIcon key={s.id} id={s.id} size="sm" count={s.count} />)}
      </div>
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
        ) : <button type="button" className="btn" disabled={!build} onClick={onBuild}>{t('draft.showBuild')}</button>}
      </div>
    </div>
  );
}
