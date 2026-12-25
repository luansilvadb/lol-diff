// The player's summoner spells and how they compare with the suggested ones. Spells can only be
// set in champion select, which the tooltip says.
import type { Build } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { SummonerIcon, useGameData } from '../../../database/index.ts';

export function SpellsRow({ spells, current }: { spells: Build['spells']; current: (number | null)[] }) {
  const t = useT();
  const data = useGameData();
  const same = current.length === spells.ids.length && spells.ids.every((id) => current.includes(id));
  const names = spells.ids.map((id) => data.summoner(id)?.name ?? '');
  const reason = t(spells.reason).replace(' — ', ': ');
  return (
    <div className="lv-spells" title={t('loadout.needChampSelect')}>
      <span className="lv-spell-icons">{current.map((id, i) => <span key={i}><SummonerIcon id={id} /><kbd>{i ? 'F' : 'D'}</kbd></span>)}</span>
      <div>
        <strong>{same ? t('live.spellsSame') : t('live.spellsSuggested', { names: t('live.and', { a: names[0], b: names[1] }) })}</strong>
        <span>{reason}</span>
      </div>
      {same ? null : <span className="lv-spell-icons">{spells.ids.map((id) => <SummonerIcon key={id} id={id} />)}</span>}
    </div>
  );
}
