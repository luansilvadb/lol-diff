// One ability (or the passive) with its icon, cooldown, cost, range and description. Pointing at
// the icon or the figures shows every rank of them.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { useTooltip } from '../../../shared/ui/overlays/useTooltip.ts';
import { abilityMeta, abilityRanks } from '../championText.ts';
import { useGameData } from '../hooks/useGameData.ts';

interface AbilityData { name: string; description: string; icon: string; cooldown?: string; cost?: string; range?: string }

export function Ability({ hotkey, ability: a }: { hotkey: string | null; ability: AbilityData }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const ranks = abilityRanks(a, t, locale);
  const tooltip = useTooltip(ranks.length ? () => (
    <div className="num">
      <h4>{a.name}</h4>
      {ranks.map((line) => <div key={line}>{line}</div>)}
    </div>
  ) : null);
  return (
    <li className="cp-ability">
      <img src={data.asset(a.icon)} alt="" {...tooltip} />
      <div>
        <strong>{hotkey ? `${hotkey}, ${a.name}` : a.name}</strong>
        {' '}
        <span className="num" {...tooltip}>{hotkey ? abilityMeta(a, t, locale) : t('champion.passive')}</span>
        <p>{a.description}</p>
      </div>
    </li>
  );
}
