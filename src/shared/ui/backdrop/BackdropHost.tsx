// Draws the art behind everything in the window: the layer being replaced stays underneath
// while the new one fades in; without a new one it fades out. Sharp art also settles back from a
// little closer (a blurred one would be blurred again at every step).
import * as m from 'motion/react-m';
import { useService, useStore } from '../../hooks/services.tsx';
import { EASE_OUT } from '../motion/transitions.ts';
import { BackdropController } from './BackdropController.ts';
import { FADE_MS, useArtLayers, type ArtLayer } from './useArtLayers.ts';

function Layer({ layer, leaving = false }: { layer: ArtLayer; leaving?: boolean }) {
  return (
    <m.div className={`backdrop-layer ${layer.intensity}`} initial={{ opacity: 0 }} animate={{ opacity: leaving ? 0 : 1 }} transition={{ duration: FADE_MS / 1000 }}>
      <m.img src={layer.url} alt="" initial={{ scale: layer.intensity === 'stage' ? 1.06 : 1 }} animate={{ scale: 1 }} transition={{ duration: 1.6, ease: EASE_OUT }} />
      <div className="backdrop-veil" />
    </m.div>
  );
}

export function BackdropHost() {
  const { art } = useStore(useService(BackdropController).store);
  const { current, previous } = useArtLayers(art);
  return (
    <div className="backdrop" aria-hidden="true">
      {previous ? <Layer key={previous.key} layer={previous} leaving={!current} /> : null}
      {current ? <Layer key={current.key} layer={current} /> : null}
    </div>
  );
}
