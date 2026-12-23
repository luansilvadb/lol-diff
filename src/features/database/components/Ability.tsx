// One ability (or the passive) with its icon, cooldown, cost, range and description.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { abilityMeta } from '../championText.ts';
import { useGameData } from '../hooks/useGameData.ts';

interface AbilityData { name: string; description: string; icon: string; cooldown?: string; cost?: string; range?: string }

export function Ability({ hotkey, ability: a }: { hotkey: string | null; ability: AbilityData }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  return (
    <li className="cp-ability">
      <img src={data.asset(a.icon)} alt="" />
      <div>
        <strong>{hotkey ? `${hotkey}, ${a.name}` : a.name}</strong>
        {' '}
        <span className="num">{hotkey ? abilityMeta(a, t, locale) : t('champion.passive')}</span>
        <p>{a.description}</p>
      </div>
    </li>
  );
}
