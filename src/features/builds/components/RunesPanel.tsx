// The recommended rune page in full, with its export button and the player's own page compared
// with it.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import type { LiveRunePage } from '../../../core/live/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useExports } from '../hooks/useExports.ts';
import { CurrentPage } from './CurrentPage.tsx';
import { RunePageView } from './RunePageView.tsx';

interface Props {
  build: Build;
  connected: boolean;
  current?: ClientRunePage | LiveRunePage | null;
  apply?: boolean;
}

export function RunesPanel({ build, connected, current, apply = true }: Props) {
  const t = useT();
  const exports = useExports();
  if (!build.runes) return null;
  return (
    <section className="sup loadout-card">
      <div className="loadout-head">
        <h2 className="cap">{t(apply ? 'loadout.runes' : 'loadout.fullRunes')}</h2>
        {apply ? (
          <button type="button" className="btn small primary" disabled={!connected} title={connected ? undefined : t('build.needClient')}
            onClick={() => { void exports.runes(build); }}>
            {t('loadout.exportRunes')}
          </button>
        ) : null}
      </div>
      {current !== undefined ? <CurrentPage build={build} current={current} /> : null}
      <RunePageView runes={build.runes} />
    </section>
  );
}
