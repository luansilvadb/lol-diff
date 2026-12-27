// The player's summoner spells and how they compare with the ones suggested for this match, if any.
// Spells can only be set in champion select, which the tooltip says.
import type { Build } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { SummonerIcon, useGameData } from '../../../database/index.ts';

export function SpellsRow({ spells, current }: { spells: Build['spells'] | null; current: (number | null)[] }) {
  const t = useT();
  const data = useGameData();
  const name = (id: number | null) => data.summoner(id)?.name ?? '';
  const ids = spells?.ids ?? current;
  const same = current.length === ids.length && ids.every((id) => current.includes(id));
  const both = t('live.and', { a: name(ids[0]), b: name(ids[1]) });
  return (
    <div className="lv-spells" title={t('loadout.needChampSelect')}>
      <span className="lv-spell-icons">{current.map((id, i) => <span key={i}><SummonerIcon id={id} /><kbd>{i ? 'F' : 'D'}</kbd></span>)}</span>
      <div>
        <strong>{!spells ? both : same ? t('live.spellsSame') : t('live.spellsSuggested', { names: both })}</strong>
      </div>
      {same ? null : <span className="lv-spell-icons">{ids.map((id) => <SummonerIcon key={id} id={id} />)}</span>}
    </div>
  );
}
