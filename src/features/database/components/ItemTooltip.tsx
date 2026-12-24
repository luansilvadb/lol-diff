// Item details in the tooltip. The description is Data Dragon markup reduced to a fixed set of
// tags by the database builder (gamedata-builder, text/html.rs), so it is rendered as HTML; the
// effects with their numbers follow its stats.
import { useT } from '../../../shared/i18n/useT.ts';
import { shownDescription } from '../itemText.ts';
import type { UiItem } from '../types.ts';
import { ItemEffects } from './ItemEffects.tsx';

export function ItemTooltip({ item }: { item: UiItem }) {
  const t = useT();
  return (
    <div>
      <h4>{item.name}</h4>
      <div className="tt-cost">{t('common.gold', { n: item.gold.total })}</div>
      <div className="item-desc" dangerouslySetInnerHTML={{ __html: shownDescription(item) }} />
      <ItemEffects item={item} />
    </div>
  );
}
