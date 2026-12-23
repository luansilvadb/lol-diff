// Addresses of a champion's art on Data Dragon, best first: the centred frame of the splash,
// then the splash itself.
const BASE = 'https://ddragon.leagueoflegends.com/cdn/img/champion';

// Centred art filed under another name than the champion id (checked for every id: the CDN
// answers 403 for Fiddlesticks).
const CENTERED_NAMES: Record<string, string> = { Fiddlesticks: 'FiddleSticks' };

export function champArtUrls(championId: string): string[] {
  return [`${BASE}/centered/${CENTERED_NAMES[championId] ?? championId}_0.jpg`, `${BASE}/splash/${championId}_0.jpg`];
}

// The first address that loads, or null when none does (offline, unknown champion).
export async function firstThatLoads(urls: string[], load: (url: string) => Promise<boolean>): Promise<string | null> {
  for (const url of urls) if (await load(url)) return url;
  return null;
}
