// One group of the list: what it means and its champions, whose faces get smaller and fade from the
// best group to the worst. Only the two best say their figures; the others are said on choosing.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import type { Standing } from '../standings.ts';
import type { Tier } from '../tiers.ts';
import { ForceCell } from './ForceCell.tsx';

interface Props { tier: Tier; list: Standing[]; chosen: string; peak: number; onChoose: (id: string) => void }

export function ForceTier({ tier, list, chosen, peak, onChoose }: Props) {
  const { t } = useTranslator();
  const said = tier === 'broken' ? 'all' : tier === 'good' ? 'figures' : 'none';
  return (
    <section className={`force-tier ${tier}`}>
      <div className="force-tier-text">
        <h3>{t(`force.tier.${tier}`)}</h3>
        <p>{t(`force.what.${tier}`)}</p>
      </div>
      <ul>
        {list.map((one) => (
          <li key={one.id}><ForceCell standing={one} said={said} chosen={one.id === chosen} peak={peak} onChoose={onChoose} /></li>
        ))}
      </ul>
    </section>
  );
}
