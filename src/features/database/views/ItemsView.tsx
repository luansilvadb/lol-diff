// Item database: the list filtered by category and stat, beside the panel of the chosen item.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ItemDetail } from '../components/ItemDetail.tsx';
import { ItemFilters } from '../components/ItemFilters.tsx';
import { ItemList } from '../components/ItemList.tsx';
import { LibraryBar } from '../components/LibraryBar.tsx';
import { useGameData } from '../hooks/useGameData.ts';
import { filterItems, itemCategories, type ItemFilter } from '../libraryModel.ts';

type State = ItemFilter & { selected: number | null };

export function ItemsView() {
  const { locale } = useTranslator();
  const data = useGameData();
  const [state, setState] = useViewState<State>('items.filters', { query: '', category: 'legendary', stat: null, selected: null });
  const list = filterItems(data.items, state, locale);
  const select = (selected: number) => setState({ ...state, selected });
  // Until the player chooses, the panel shows the first item of the list.
  const item = data.item(state.selected) ?? list[0] ?? null;
  const panel = useRef<HTMLElement>(null);
  useEntrance(panel, item?.id, { from: 'translateX(14px)', duration: 0.35 });
  return (
    <div className="lib">
      <LibraryBar section="items" query={state.query} onQuery={(query) => setState({ ...state, query })} />
      <ItemFilters filter={state} categories={itemCategories(data.items)} onChange={(next) => setState({ ...state, ...next })} />
      <div className="lib-items-layout">
        <ItemList list={list} selected={item?.id ?? null} heading={!!state.query.trim() || !!state.stat} replay={`${state.category}-${state.stat}`} onSelect={select} />
        <aside ref={panel} className="sup lib-panel" aria-live="polite">
          <ItemDetail item={item} onSelect={select} />
        </aside>
      </div>
    </div>
  );
}
