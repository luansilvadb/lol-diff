// The player's own spells, compared with the recommended ones; nothing while they are not known.
import { useT } from '../../../shared/i18n/useT.ts';
import { SummonerIcon } from '../../database/index.ts';
import { spellVerdict } from '../verdicts.ts';

export function CurrentSpells({ ids, current }: { ids: number[]; current: (number | null)[] | null | undefined }) {
  const t = useT();
  const v = spellVerdict(ids, current);
  if (!v || !current) return null;
  return (
    <div className={`loadout-current ${v}`}>
      <span className="muted">{t('loadout.yourSpells')}</span>
      {current.map((id, i) => <span key={i} className="spell-slot"><SummonerIcon id={id} /><kbd>{i ? 'F' : 'D'}</kbd></span>)}
      <span className="loadout-verdict">{t(`loadout.${v}`)}</span>
    </div>
  );
}
