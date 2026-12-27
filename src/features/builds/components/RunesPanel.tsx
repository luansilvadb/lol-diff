// The recommended rune page in full, with its export button and the player's own page compared
// with it.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import type { LiveRunePage } from '../../../core/live/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useExports } from '../hooks/useExports.ts';
import type { Found } from '../tuning.ts';
import { CurrentPage } from './CurrentPage.tsx';
import { Ghost } from './Ghost.tsx';
import { GhostPage } from './GhostPage.tsx';
import { RunePageView } from './RunePageView.tsx';

interface Props {
  build: Build | null;
  found: Found;
  connected: boolean;
  current?: ClientRunePage | LiveRunePage | null;
  apply?: boolean;
}

export function RunesPanel({ build: known, found, connected, current, apply = true }: Props) {
  const t = useT();
  const exports = useExports();
  const build = found.runes ? known : null;
  if (build && !build.runes) return null;
  return (
    <section className="sup loadout-card" aria-busy={!build}>
      <div className="loadout-head">
        <h2 className="cap">{t(apply ? 'loadout.runes' : 'loadout.fullRunes')}</h2>
        {apply ? (
          <button type="button" className="btn small primary" disabled={!connected || !build || found.again} title={connected ? undefined : t('build.needClient')}
            onClick={() => { if (build) void exports.runes(build); }}>
            {t('loadout.exportRunes')}
          </button>
        ) : null}
      </div>
      {build && current !== undefined ? <CurrentPage build={build} current={current} /> : null}
      {build?.runes ? <RunePageView runes={build.runes} /> : <><GhostPage /><Ghost shape="line wide" /></>}
      {build?.runes?.reasons.length ? <ul className="loadout-reasons">{build.runes.reasons.map((k) => <li key={k}>{t(k)}</li>)}</ul> : null}
    </section>
  );
}
