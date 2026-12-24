// The passives and actives of an item with their numbers, in the app's language, from the game's
// files. Riot's own description, which leaves most numbers out, is shown only without them.
import { useT } from '../../../shared/i18n/useT.ts';
import type { UiItem } from '../types.ts';

export function ItemEffects({ item }: { item: UiItem }) {
  const t = useT();
  if (!item.effects || !item.effects.length) return null;
  return (
    <div className="item-effects">
      <div className="item-effects-title">{t('items.effects')}</div>
      {item.effects.map((e, i) => {
        // Some actives have no name of their own: they still say that they are one.
        const active = e.active ? t('items.active') : '';
        const label = e.name ? `${e.name}${active ? ` (${active})` : ''}` : `${active.charAt(0).toUpperCase()}${active.slice(1)}`;
        return (
          <p key={i}>
            {label ? <strong>{`${label}: `}</strong> : null}
            {e.text}
          </p>
        );
      })}
    </div>
  );
}
