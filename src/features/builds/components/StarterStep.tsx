// The first step of the buy order: the starting items with how many of each.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ItemIcon, joinList, useGameData } from '../../database/index.ts';

export function StarterStep({ starters }: { starters: Build['starters'] }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const known = starters.flatMap((s) => {
    const item = data.item(s.id);
    return item ? [{ ...s, item }] : [];
  });
  const names = known.map((s) => (s.count > 1 ? `${s.count} × ${s.item.name}` : s.item.name));
  const total = known.reduce((sum, s) => sum + s.item.gold.total * s.count, 0);
  return (
    <li className="cp-step cp-start">
      <span className="cp-step-icon">
        {known.flatMap((s) => Array.from({ length: s.count }, (_, i) => <ItemIcon key={`${s.id}-${i}`} id={s.id} />))}
      </span>
      <strong>{t('build.begin')}</strong>
      <span className="cp-step-parts"><span className="num">{total.toLocaleString(locale)}</span></span>
      <span className="cp-step-why">{joinList(names, t('champion.and'))}</span>
    </li>
  );
}
