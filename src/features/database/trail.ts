// Where the champion page's back link leads: the screens the player came through, up to the last
// one that was not a champion page.
import type { Route } from '../../shared/lib/Navigator.ts';
import type { BuildTarget } from '../builds/index.ts';

export interface Visit extends Route {
  // The champion of a champion page, and what it was building for when left.
  championId?: string;
  target?: BuildTarget;
}

export const TRAIL_KEY = 'champion.trail';
const LIBRARY: Visit = { name: 'champions', params: {} };
// Screens worth returning to.
const ORIGINS = ['draft', 'loading', 'live', 'postgame', 'history', 'champions', 'items', 'settings', 'champion', 'build'];

const isPage = (v: Visit) => v.name === 'champion' || v.name === 'build';
const same = (a: Visit, b: Visit) => (isPage(a) || isPage(b) ? isPage(a) && isPage(b) && a.championId === b.championId : a.name === b.name);

export function visitOf(route: Route, target: BuildTarget): Visit {
  const championId = route.name === 'champion' ? route.params.id : route.name === 'build' ? target.championId ?? undefined : undefined;
  return { name: route.name, params: route.params, championId };
}

// A champion page being left keeps what it built for, when the target is still about it.
export function departing(visit: Visit, target: BuildTarget): Visit {
  return isPage(visit) && target.championId === visit.championId ? { ...visit, target } : visit;
}

// The trail after moving from one screen to another. Going to the screen on top of the trail is
// going back; leaving the champion pages forgets the trail.
export function nextTrail(trail: Visit[], from: Visit, to: Visit): Visit[] {
  if (!isPage(to)) return [];
  const top = trail[trail.length - 1];
  if (top && same(top, to)) return trail.slice(0, -1);
  return same(from, to) ? trail : [...trail, from];
}

export function backTo(trail: Visit[]): Visit {
  const top = trail[trail.length - 1];
  return top && ORIGINS.includes(top.name) ? top : LIBRARY;
}
