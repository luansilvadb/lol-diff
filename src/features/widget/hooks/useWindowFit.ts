// Keeps the widget window as tall as the widget and tells Rust where its move button is and
// where its own controls start (a press above them drags the window in move mode).
import { useEffect, type RefObject } from 'react';
import { widgetWindow } from '../../../platform/index.ts';

type Element = RefObject<HTMLElement | null>;

export function useWindowFit(widget: Element, controls: Element, moveButton: Element) {
  const fit = () => {
    if (!widget.current) return;
    const height = widget.current.offsetHeight + 12;
    const b = moveButton.current?.getBoundingClientRect();
    const button: [number, number, number, number] = b ? [b.left, b.top, b.width, b.height] : [0, 0, 0, 0];
    void widgetWindow.resize(height, controls.current ? controls.current.getBoundingClientRect().top : height, button);
  };

  useEffect(() => { requestAnimationFrame(fit); });

  // Fonts and the database's names arrive after a render and can wrap a line without a new one.
  useEffect(() => {
    if (!widget.current) return;
    const observer = new ResizeObserver(fit);
    observer.observe(widget.current);
    return () => observer.disconnect();
  }, []);
}
