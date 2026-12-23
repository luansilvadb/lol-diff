// Champion picker in a modal: search and role tabs. useChampionPicker resolves with a champion
// id, '' when the slot was cleared, or null when dismissed.
import { useState } from 'react';
import { ROLES } from '../../../core/data/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';
import { RoleIcon } from '../../../shared/ui/icons.tsx';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { SearchField } from '../../../shared/ui/SearchField.tsx';
import { useGameData } from '../hooks/useGameData.ts';
import { ChampIcon } from './ChampIcon.tsx';

function ChampionPicker({ onDone }: { onDone: (id: string) => void }) {
  const t = useT();
  const data = useGameData();
  const [filterRole, setFilterRole] = useState<string | null>(null);
  const [query, setQuery] = useState('');
  const q = query.toLowerCase();
  const list = data.champions.filter((c) => (!filterRole || c.positions.includes(filterRole as never))
    && (!q || c.name.toLowerCase().includes(q) || c.id.toLowerCase().includes(q)));
  return (
    <div>
      <div className="picker-head">
        <SearchField label={t('picker.search')} value={query} onChange={setQuery} autoFocus />
        <div className="picker-roles">
          {[null, ...ROLES].map((r) => (
            <FilterChip key={r || 'any'} group="picker" active={filterRole === r} title={t(r ? `role.${r}` : 'role.any')} onClick={() => setFilterRole(r)}>
              {r ? <RoleIcon role={r} /> : t('role.any')}
            </FilterChip>
          ))}
        </div>
      </div>
      <div className="picker-grid">
        {list.map((c) => <button key={c.id} className="picker-cell" onClick={() => onDone(c.id)}><ChampIcon id={c.id} /><span>{c.name}</span></button>)}
      </div>
    </div>
  );
}

export function useChampionPicker() {
  const modal = useService(ModalController);
  const t = useT();
  return () => new Promise<string | null>((resolve) => {
    let result: string | null = null;
    const done = (id: string) => { result = id; modal.close(); };
    modal.open({
      title: t('picker.title'),
      body: <ChampionPicker onDone={done} />,
      actions: <button className="btn small ghost" onClick={() => done('')}>{t('picker.clear')}</button>,
      onClose: () => resolve(result),
    });
  });
}
