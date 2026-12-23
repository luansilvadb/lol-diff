// The items that pass the filters; choosing one shows it in the panel.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import type { UiItem } from '../types.ts';
import { ItemIcon } from './ItemIcon.tsx';

interface Props { list: UiItem[]; selected: number | null; heading: boolean; onSelect: (id: number) => void }

export function ItemList({ list, selected, heading, onSelect }: Props) {
  const { t, locale } = useTranslator();
  const count = list.length === 1 ? t('items.one') : t('items.count', { n: list.length });
  return (
    <div className="lib-items-scroll">
      {heading ? <h2 className="cap lib-heading" role="status">{list.length ? count : t('items.none')}</h2> : null}
      <ul className="lib-items">
        {list.map((i) => (
          <li key={i.id}>
            <button type="button" className="lib-item" aria-pressed={selected === i.id} onClick={() => onSelect(i.id)}>
              <ItemIcon id={i.id} />
              <span>
                <strong>{i.name}</strong>
                <span className="num lib-price">{i.gold.total.toLocaleString(locale)}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
