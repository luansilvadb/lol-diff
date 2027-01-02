// Recommended summoner spells with the export (champion select only) and the player's own
// spells compared with them.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { joinList, SummonerIcon, useGameData } from '../../database/index.ts';
import { useExports } from '../hooks/useExports.ts';
import { CurrentSpells } from './CurrentSpells.tsx';

interface Props { build: Build; inChampSelect: boolean; current?: (number | null)[] | null }

export function SpellsPanel({ build, inChampSelect, current }: Props) {
  const t = useT();
  const data = useGameData();
  const exports = useExports();
  const { ids } = build.spells;
  return (
    <section className="sup loadout-card">
      <div className="loadout-head">
        <h2 className="cap">{t('loadout.spells')}</h2>
        <button type="button" className="btn small" disabled={!inChampSelect} title={inChampSelect ? undefined : t('loadout.needChampSelect')}
          onClick={() => { void exports.spells(build); }}>
          {t('loadout.exportSpells')}
        </button>
      </div>
      <CurrentSpells ids={ids} current={current} />
      <div className="loadout-spells">
        {ids.map((id) => <SummonerIcon key={id} id={id} />)}
        <strong>{joinList(ids.map((id) => data.summoner(id)?.name || '').filter(Boolean), t('champion.and'))}</strong>
      </div>
    </section>
  );
}
