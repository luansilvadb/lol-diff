// One entry of the sidebar: its icon, which jumps when it is chosen, the lit line that slides to
// it and the dot of a match going on elsewhere.
import { useRef } from 'react';
import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import { useBump } from '../shared/hooks/useBump.ts';
import { useT } from '../shared/i18n/useT.ts';
import type { SectionName } from '../shared/lib/Navigator.ts';
import { NavIcon } from '../shared/ui/icons.tsx';
import { ActiveLine } from '../shared/ui/motion/ActiveLine.tsx';
import { POP } from '../shared/ui/motion/transitions.ts';

interface Props {
  section: SectionName;
  active: boolean;
  // The step of the match going on while the player is in another section.
  pending: 'draft' | 'match' | null;
  onOpen: () => void;
}

export function NavEntry({ section, active, pending, onOpen }: Props) {
  const t = useT();
  const icon = useRef<HTMLSpanElement>(null);
  useBump(icon, active, active ? 0.8 : 1);
  return (
    <button type="button" className="nav-btn" data-section={section} aria-current={active ? 'page' : undefined} onClick={onOpen}>
      <span ref={icon} className="nav-icon"><NavIcon name={section} /></span>
      <span>{t(`nav.${section}`)}</span>
      <AnimatePresence>
        {pending ? <m.span key="dot" className="nav-dot" aria-hidden="true" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }} transition={POP} /> : null}
      </AnimatePresence>
      {pending ? <span className="sr-only">{t(pending === 'draft' ? 'nav.pendingDraft' : 'nav.pendingMatch')}</span> : null}
      {active ? <ActiveLine group="nav" /> : null}
    </button>
  );
}
