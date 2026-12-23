// A long champion name takes what room the scoreboard really has: the stylesheet gives the size it
// falls back to, and this raises it while the score still fits in the middle. No stylesheet rule
// can do it, as the room depends on how much the two teams have taken.
import { useLayoutEffect, useRef } from 'react';
import { fittedSize } from '../headline.ts';

// The size of a short name, and the slack that keeps rounding from cutting anything.
const FULL_SIZE = 44;
const SLACK = 4;

export function useFitName(name: string) {
  const ref = useRef<HTMLHeadingElement>(null);
  useLayoutEffect(() => {
    const title = ref.current;
    const block = title?.parentElement;
    const head = block?.parentElement;
    const score = head?.querySelector<HTMLElement>('.lv-score');
    const beside = title?.nextElementSibling as HTMLElement | null | undefined;
    if (!title || !block || !head || !score || !beside) return undefined;
    const fit = () => {
      title.style.fontSize = '';
      if (!title.matches('.long, .xlong')) return;
      const floor = parseFloat(getComputedStyle(title).fontSize);
      const share = (head.clientWidth - score.offsetWidth - 2 * (parseFloat(getComputedStyle(head).columnGap) || 0)) / 2;
      const room = share - beside.offsetWidth - (parseFloat(getComputedStyle(block).columnGap) || 0) - SLACK;
      const size = fittedSize(floor, FULL_SIZE, title.offsetWidth, room);
      if (size > floor) title.style.fontSize = `${size}px`;
    };
    fit();
    // The window, the objectives, the level and the web font all change what there is to share.
    const observer = new ResizeObserver(fit);
    for (const box of [head, score, beside]) observer.observe(box);
    void document.fonts.ready.then(fit);
    return () => observer.disconnect();
  }, [name]);
  return ref;
}
