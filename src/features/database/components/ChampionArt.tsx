// The champion's art in the top right of the window, under veils of the page's own that keep the
// text over it readable. It is fixed so it can reach behind the title bar, and moves with the
// page as if it were part of it.
import { useEffect, useRef } from 'react';
import * as m from 'motion/react-m';
import { useArtLayers } from '../../../shared/ui/backdrop/useArtLayers.ts';
import { EASE_OUT } from '../../../shared/ui/motion/transitions.ts';

export function ChampionArt({ championId }: { championId: string }) {
  const { current } = useArtLayers({ championId, intensity: 'stage' });
  const ref = useRef<HTMLDivElement>(null);
  const url = current?.url;
  useEffect(() => {
    const art = ref.current;
    const view = art?.closest('.view');
    if (!art || !view) return undefined;
    const follow = () => { art.style.transform = `translateY(${-view.scrollTop}px)`; };
    follow();
    view.addEventListener('scroll', follow, { passive: true });
    return () => view.removeEventListener('scroll', follow);
  }, [url]);
  if (!url) return null;
  return (
    <>
      <div className="cp-art" ref={ref} aria-hidden="true">
        <m.img key={url} src={url} alt="" initial={{ opacity: 0, scale: 1.06 }} animate={{ opacity: 1, scale: 1 }} transition={{ opacity: { duration: 0.5 }, scale: { duration: 1.6, ease: EASE_OUT } }} />
        <div className="cp-art-shade" />
      </div>
      {/* Outside the art, so it stays under the title bar whatever part of the art scrolls there. */}
      <div className="cp-art-top" aria-hidden="true" />
    </>
  );
}
