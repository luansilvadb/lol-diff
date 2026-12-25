// A champion's art as the screens ask for it: its addresses and the request that finds the one
// that loads.
export { champArtUrls } from '../../lib/communityDragon.ts';

// The first address that loads, or null when none does (offline, unknown champion).
export async function firstThatLoads(urls: string[], load: (url: string) => Promise<boolean>): Promise<string | null> {
  for (const url of urls) if (await load(url)) return url;
  return null;
}
