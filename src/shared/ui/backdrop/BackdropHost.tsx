// Draws the art behind everything in the window: the layer being replaced stays underneath
// while the new one fades in; without a new one it fades out.
import { useService, useStore } from '../../hooks/services.tsx';
import { BackdropController } from './BackdropController.ts';
import { useArtLayers, type ArtLayer } from './useArtLayers.ts';

function Layer({ layer, motion }: { layer: ArtLayer; motion: 'in' | 'out' | 'under' }) {
  return (
    <div className={`backdrop-layer ${layer.intensity} ${motion}`}>
      <img src={layer.url} alt="" />
      <div className="backdrop-veil" />
    </div>
  );
}

export function BackdropHost() {
  const { art } = useStore(useService(BackdropController).store);
  const { current, previous } = useArtLayers(art);
  return (
    <div className="backdrop" aria-hidden="true">
      {previous ? <Layer key={previous.key} layer={previous} motion={current ? 'under' : 'out'} /> : null}
      {current ? <Layer key={current.key} layer={current} motion="in" /> : null}
    </div>
  );
}
