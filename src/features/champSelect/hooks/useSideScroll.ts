// A row wider than its place, moved sideways by the wheel and by a button at each end. Dragging its
// bar and swiping work by themselves.
import { useEffect, useRef, useState } from 'react';

// What the browser tells for a notch of the wheel, which passes one piece.
const NOTCH = 100;

// From one piece to the next, so that no move ends with one cut in half.
function stepOf(el: HTMLElement): number {
  const [a, b] = el.children;
  return b instanceof HTMLElement && a instanceof HTMLElement ? b.offsetLeft - a.offsetLeft : 0;
}

// `count`: how many pieces it has. `first`: once another comes first, the row is back at its beginning.
export function useSideScroll(count: number, first: string | undefined) {
  const row = useRef<HTMLDivElement>(null);
  // Where the move under way ends: what comes meanwhile adds to it.
  const goal = useRef<number | null>(null);
  const [back, setBack] = useState(false);
  const [next, setNext] = useState(false);

  // By so many pieces. Whether there was anywhere to go.
  const move = (pieces: number): boolean => {
    const el = row.current;
    if (!el) return false;
    const from = goal.current ?? el.scrollLeft;
    const to = Math.min(Math.max(from + pieces * stepOf(el), 0), el.scrollWidth - el.clientWidth);
    if (Math.abs(to - from) < 1) return false;
    goal.current = to;
    el.scrollLeft = to;
    return true;
  };

  useEffect(() => {
    const el = row.current;
    if (!el) return undefined;
    const look = () => {
      setBack(el.scrollLeft > 1);
      setNext(el.scrollLeft < el.scrollWidth - el.clientWidth - 1);
    };
    const settle = () => { goal.current = null; };
    // At either end the wheel is left to the page. React's own listener could not hold it.
    const turn = (e: WheelEvent) => {
      if (Math.abs(e.deltaY) > Math.abs(e.deltaX) && !e.ctrlKey && move(e.deltaY / NOTCH)) e.preventDefault();
    };
    const size = new ResizeObserver(look);
    size.observe(el);
    el.addEventListener('scroll', look, { passive: true });
    el.addEventListener('scrollend', settle);
    el.addEventListener('wheel', turn, { passive: false });
    look();
    return () => {
      size.disconnect();
      el.removeEventListener('scroll', look);
      el.removeEventListener('scrollend', settle);
      el.removeEventListener('wheel', turn);
    };
  }, [count]);

  useEffect(() => {
    goal.current = null;
    row.current?.scrollTo({ left: 0, behavior: 'instant' });
  }, [first]);

  // As many whole pieces as fit.
  const page = (side: 1 | -1) => {
    const el = row.current;
    if (el) move(side * Math.max(1, Math.round(el.clientWidth / stepOf(el))));
  };
  return { row, back, next, page };
}
