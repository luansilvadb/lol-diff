// The notice on screen. Both live regions are always in the page, so what appears in them is
// announced: an error at once (alert), the rest in its turn (status).
import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import { useService, useStore } from '../../hooks/services.tsx';
import { LEAVE, POP } from '../motion/transitions.ts';
import { ToastController } from './ToastController.ts';
import type { ToastKind } from './toastTime.ts';

// A shape per kind, so it is not told by colour alone.
const SYMBOLS: Record<ToastKind, string> = {
  success: 'M5 12.5l4.5 4.5L19 7.5',
  error: 'M12 4l9 16H3zM12 10v4M12 17v.5',
  info: 'M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 11v6M12 7.5v.5',
};

export function ToastHost() {
  const { message, kind, detail, visible } = useStore(useService(ToastController).store);
  // Another message is another notice: it comes in over the one leaving.
  const notice = visible ? (
    <m.div key={message} className={`toast ${kind}`} title={detail || undefined}
      initial={{ opacity: 0, y: 24, scale: 0.96 }} animate={{ opacity: 1, y: 0, scale: 1 }} exit={{ opacity: 0, y: 10, transition: LEAVE }} transition={POP}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <m.path d={SYMBOLS[kind]} initial={{ pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: 0.4, delay: 0.1 }} />
      </svg>
      <span>{message}</span>
    </m.div>
  ) : null;
  return (
    <div id="toast">
      <div role="status"><AnimatePresence>{kind === 'error' ? null : notice}</AnimatePresence></div>
      <div role="alert"><AnimatePresence>{kind === 'error' ? notice : null}</AnimatePresence></div>
    </div>
  );
}
