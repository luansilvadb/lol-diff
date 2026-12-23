import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import { LEAVE, POP } from '../../../shared/ui/motion/transitions.ts';
import { ChampIcon } from '../../database/index.ts';

export function ChampionCell({ id, name, on, onToggle }: { id: string; name: string; on: boolean; onToggle: (id: string) => void }) {
  return (
    <button type="button" className="set-champ" aria-pressed={on} onClick={() => onToggle(id)}>
      <span className="set-champ-art">
        <ChampIcon id={id} />
        <AnimatePresence initial={false}>
          {on ? (
            <m.span key="check" className="set-check" aria-hidden="true" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0, transition: LEAVE }} transition={POP}>
              <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M2.5 6.5l2.5 2.5 4.5-5.5" /></svg>
            </m.span>
          ) : null}
        </AnimatePresence>
      </span>
      <span>{name}</span>
    </button>
  );
}
