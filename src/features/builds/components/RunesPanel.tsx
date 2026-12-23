// The recommended rune page in full, with its export button, the player's own page compared
// with it, the keystone guide and the enemies' keystones.
import type { RuneGuide } from '../../../core/engine/runes.ts';
import type { Build } from '../../../core/engine/types.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import type { LiveRunePage } from '../../../core/live/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useExports } from '../hooks/useExports.ts';
import { CurrentPage } from './CurrentPage.tsx';
import { RunePageView } from './RunePageView.tsx';
import { WatchList } from './WatchList.tsx';

interface Props {
  build: Build;
  connected: boolean;
  current?: ClientRunePage | LiveRunePage | null;
  guide?: RuneGuide | null;
  apply?: boolean;
}

export function RunesPanel({ build, connected, current, guide, apply = true }: Props) {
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
      <RunePageView runes={build.runes} tip={guide ? guide.tips[build.runes.selectedPerkIds[0]] : null} />
      {guide ? <WatchList entries={guide.enemies} /> : null}
      {build.runes.reasons.length ? <ul className="loadout-reasons">{build.runes.reasons.map((k) => <li key={k}>{t(k)}</li>)}</ul> : null}
    </section>
  );
}
