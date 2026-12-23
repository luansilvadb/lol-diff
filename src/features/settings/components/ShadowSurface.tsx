// Renders its children with their own style sheet, cut off from the app's: the widget's styles
// share class names with the main window's.
import { useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

export function ShadowSurface({ css, className, style, children }: { css: string; className: string; style?: CSSProperties; children: ReactNode }) {
  const host = useRef<HTMLDivElement>(null);
  const [root, setRoot] = useState<ShadowRoot | null>(null);
  useLayoutEffect(() => {
    const el = host.current;
    if (el) setRoot(el.shadowRoot ?? el.attachShadow({ mode: 'open' }));
  }, []);
  return (
    <div ref={host} className={className} style={style} aria-hidden="true">
      {root ? createPortal(<><style>{css}</style>{children}</>, root) : null}
    </div>
  );
}
