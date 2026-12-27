// Recommended summoner spells with the export (champion select only) and the player's own
// spells compared with them.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { joinList, SummonerIcon, useGameData } from '../../database/index.ts';
import { useExports } from '../hooks/useExports.ts';
import type { Found } from '../tuning.ts';
import { CurrentSpells } from './CurrentSpells.tsx';
import { Ghost } from './Ghost.tsx';

interface Props { build: Build | null; found: Found; inChampSelect: boolean; current?: (number | null)[] | null }

export function SpellsPanel({ build, found, inChampSelect, current }: Props) {
  const t = useT();
  const data = useGameData();
  const exports = useExports();
  const ids = found.runes && build ? build.spells.ids : null;
  return (
    <section className="sup loadout-card" aria-busy={!ids}>
      <div className="loadout-head">
        <h2 className="cap">{t('loadout.spells')}</h2>
        <button type="button" className="btn small" disabled={!inChampSelect || !ids || found.again} title={inChampSelect ? undefined : t('loadout.needChampSelect')}
          onClick={() => { if (build) void exports.spells(build); }}>
          {t('loadout.exportSpells')}
        </button>
      </div>
      {ids ? <CurrentSpells ids={ids} current={current} /> : null}
      <div className="loadout-spells">
        {ids ? ids.map((id) => <SummonerIcon key={id} id={id} />) : <Ghost shape="item-icon" count={2} />}
        {ids ? <strong>{joinList(ids.map((id) => data.summoner(id)?.name || '').filter(Boolean), t('champion.and'))}</strong> : <Ghost shape="line" />}
      </div>
    </section>
  );
}
