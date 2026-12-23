// One role of the pool: its name and count, its champions and the plus. A champion pops in where
// it goes and shrinks away when it is taken out, and the others close the gap.
import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import type { Role } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { GLIDE, POP } from '../../../shared/ui/motion/transitions.ts';
import { ChampIcon } from '../../database/index.ts';

interface Props { role: Role; ids: string[]; on: boolean; onSelect: () => void; onRemove: (id: string) => void; onAdd: () => void }

export function PoolLane({ role, ids, on, onSelect, onRemove, onAdd }: Props) {
  const t = useT();
  const name = t(`role.${role}`);
  const count = !ids.length ? t('settings.poolEmpty') : ids.length === 1 ? t('settings.poolOne') : t('settings.poolMany', { n: ids.length });
  const add = t('settings.poolAdd', { role: name.toLowerCase() });
  return (
    <div className={`set-lane ${on ? 'on' : ''}`}>
      <button type="button" className="set-lane-name" aria-pressed={on} onClick={onSelect}>
        <strong>{name}</strong>
        <span className="set-note">{count}</span>
      </button>
      <div className="set-lane-champs">
        <AnimatePresence initial={false} mode="popLayout">
          {ids.map((id) => {
            const label = t('settings.poolRemove', { champ: id });
            return (
              <m.button key={id} type="button" className="set-out" aria-label={label} onClick={() => onRemove(id)} layout="position" layoutDependency={ids}
                initial={{ opacity: 0, scale: 0.4 }} animate={{ opacity: 1, scale: 1 }} exit={{ opacity: 0, scale: 0.4, transition: { duration: 0.14 } }} transition={{ ...POP, layout: GLIDE }}>
                <ChampIcon id={id} title={label} />
                <span className="set-out-x" aria-hidden="true">
                  <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round"><path d="M2 2l10 10M12 2L2 12" /></svg>
                </span>
              </m.button>
            );
          })}
        </AnimatePresence>
        <m.button type="button" className="set-add" layout="position" layoutDependency={ids} transition={GLIDE} aria-label={add} title={add} onClick={onAdd}>
          <svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round"><path d="M8 2.5v11M2.5 8h11" /></svg>
        </m.button>
      </div>
    </div>
  );
}
