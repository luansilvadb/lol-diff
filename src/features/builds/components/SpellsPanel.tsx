// Recommended summoner spells with the export (champion select only) and the player's own
// spells compared with them.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { joinList, SummonerIcon, useGameData } from '../../database/index.ts';
import { useExports } from '../hooks/useExports.ts';
import { spellVerdict } from '../verdicts.ts';

interface Props { build: Build; inChampSelect: boolean; current?: (number | null)[] | null }

export function SpellsPanel({ build, inChampSelect, current }: Props) {
  const t = useT();
  const data = useGameData();
  const exports = useExports();
  const v = current !== undefined ? spellVerdict(build.spells.ids, current) : null;
  return (
    <section className="sup loadout-card">
      <div className="loadout-head">
        <h2 className="cap">{t('loadout.spells')}</h2>
        <button type="button" className="btn small" disabled={!inChampSelect} title={inChampSelect ? undefined : t('loadout.needChampSelect')}
          onClick={() => { void exports.spells(build); }}>
          {t('loadout.exportSpells')}
        </button>
      </div>
      {v && current ? (
        <div className={`loadout-current ${v}`}>
          <span className="muted">{t('loadout.yourSpells')}</span>
          {current.map((id, i) => <span key={i} className="spell-slot"><SummonerIcon id={id} /><kbd>{i ? 'F' : 'D'}</kbd></span>)}
          <span className="loadout-verdict">{t(`loadout.${v}`)}</span>
        </div>
      ) : null}
      <div className="loadout-spells">
        {build.spells.ids.map((id) => <SummonerIcon key={id} id={id} />)}
        <div>
          <strong>{joinList(build.spells.ids.map((id) => data.summoner(id)?.name || '').filter(Boolean), t('champion.and'))}</strong>
          <span>{t(build.spells.reason)}</span>
        </div>
      </div>
    </section>
  );
}
