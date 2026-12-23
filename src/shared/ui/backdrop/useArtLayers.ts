// The art being shown and the one it replaces. The new image is loaded before the change, so
// the old one stays up instead of blinking; the replaced layer is dropped once the fade ends.
import { useEffect, useState } from 'react';
import type { BackdropArt, BackdropIntensity } from './BackdropController.ts';
import { champArtUrls, firstThatLoads } from './champArt.ts';

// How long a layer fades in or out (BackdropHost).
export const FADE_MS = 500;

export interface ArtLayer { key: string; url: string; intensity: BackdropIntensity }
export interface ArtLayers { current: ArtLayer | null; previous: ArtLayer | null }

const loads = (url: string) => new Promise<boolean>((resolve) => {
  const img = new Image();
  img.onload = () => resolve(true);
  img.onerror = () => resolve(false);
  img.src = url;
});

const replace = (layers: ArtLayers, next: ArtLayer | null): ArtLayers =>
  (layers.current?.key === next?.key ? layers : { current: next, previous: layers.current });

export function useArtLayers(art: BackdropArt | null): ArtLayers {
  const [layers, setLayers] = useState<ArtLayers>({ current: null, previous: null });
  const championId = art?.championId;
  const intensity = art?.intensity;

  useEffect(() => {
    if (!championId || !intensity) { setLayers((l) => replace(l, null)); return undefined; }
    let wanted = true;
    void firstThatLoads(champArtUrls(championId), loads).then((url) => {
      if (wanted) setLayers((l) => replace(l, url ? { key: `${intensity}:${url}`, url, intensity } : null));
    });
    return () => { wanted = false; };
  }, [championId, intensity]);

  useEffect(() => {
    if (!layers.previous) return undefined;
    const timer = setTimeout(() => setLayers((l) => ({ ...l, previous: null })), FADE_MS);
    return () => clearTimeout(timer);
  }, [layers.previous]);

  return layers;
}
