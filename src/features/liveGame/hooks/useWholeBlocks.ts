// A card too short for its content scrolls inside itself instead of the whole screen: it gets
// data-tight, and its [data-scroll] part ends after the last block that fits whole (the styles are
// in live-runes.css). No stylesheet rule can do the cut, as the blocks' heights follow their texts.
import { useLayoutEffect, useRef } from 'react';
import { wholeHeight } from '../wholeBlocks.ts';

export function useWholeBlocks<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  useLayoutEffect(() => {
    const card = ref.current;
    const list = card?.querySelector<HTMLElement>('[data-scroll]');
    if (!card || !list) return undefined;
    const fit = () => {
      const at = list.scrollTop;
      card.removeAttribute('data-tight');
      list.style.maxHeight = '';
      if (card.scrollHeight <= card.clientHeight + 1) return;
      card.setAttribute('data-tight', '');
      const ends = [...list.querySelectorAll<HTMLElement>(':scope > *, li')].map((block) => block.offsetTop + block.offsetHeight);
      list.style.maxHeight = `${wholeHeight(ends, list.clientHeight)}px`;
      list.scrollTop = at;
    };
    fit();
    // The window, the web font and the blocks themselves (a how-to switched) all move the cut.
    const observer = new ResizeObserver(fit);
    observer.observe(card);
    for (const block of list.children) observer.observe(block);
    void document.fonts.ready.then(fit);
    return () => observer.disconnect();
  });
  return ref;
}
