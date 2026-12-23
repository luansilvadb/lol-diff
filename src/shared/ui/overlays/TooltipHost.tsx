// Renders the tooltip next to the cursor, kept inside the window. Going from one element to the
// next it stays up and only changes what it says.
import { useLayoutEffect, useRef, useState } from 'react';
import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import { useService, useStore } from '../../hooks/services.tsx';
import { zoomOf } from '../../lib/zoom.ts';
import { ErrorBoundary } from '../ErrorBoundary.tsx';
import { OPEN } from '../motion/transitions.ts';
import { TooltipController } from './TooltipController.ts';

export function TooltipHost() {
  const controller = useService(TooltipController);
  const { content, x, y } = useStore(controller.store);
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState({ left: 0, top: 0 });
  useLayoutEffect(() => {
    const tip = ref.current;
    if (!tip || !content) return;
    // The cursor and the window are measured in window pixels, the tooltip in its own.
    const zoom = zoomOf(tip);
    setPos({
      left: Math.min(x / zoom + 16, window.innerWidth / zoom - tip.offsetWidth - 10),
      top: Math.min(y / zoom + 16, window.innerHeight / zoom - tip.offsetHeight - 10),
    });
  }, [content, x, y]);
  // A tooltip that fails to draw is put away: it must not take the window with it.
  return (
    <AnimatePresence>
      {content ? (
        <m.div key="tooltip" id="tooltip" className="tooltip" ref={ref} style={{ left: pos.left, top: pos.top, originX: 0, originY: 0 }}
          initial={{ opacity: 0, scale: 0.95 }} animate={{ opacity: 1, scale: 1 }} exit={{ opacity: 0, transition: { duration: 0.1 } }} transition={OPEN}>
          <ErrorBoundary resetKey={content} onError={() => controller.hide()}>{content}</ErrorBoundary>
        </m.div>
      ) : null}
    </AnimatePresence>
  );
}
