// Where the champion page's back link leads: the screens the player came through, up to the last
// one that was not a champion page.
import type { Route, ViewName } from '../../shared/lib/Navigator.ts';
import type { BuildTarget } from '../builds/index.ts';

export interface Visit extends Route {
  // The champion of a champion page, and what it was building for when left.
  championId?: string;
  target?: BuildTarget;
}

export const TRAIL_KEY = 'champion.trail';
const LIBRARY: Visit = { name: 'champions', params: {} };
// What the way back to each screen is called (a champion page is called by its champion, when it
// has one). Typed by ViewName, so a new route cannot go without a text.
export const BACK_LABELS: Record<ViewName, string> = {
  draft: 'stage.draft', loading: 'stage.loading', live: 'stage.live', postgame: 'stage.postgame', history: 'nav.history',
  champions: 'library.title', items: 'library.title', force: 'library.title', champion: 'champions.title', build: 'build.title', settings: 'nav.settings',
};

const isPage = (v: Visit) => v.name === 'champion' || v.name === 'build';
const same = (a: Visit, b: Visit) => (isPage(a) || isPage(b) ? isPage(a) && isPage(b) && a.championId === b.championId : a.name === b.name);

export function visitOf(route: Route, target: BuildTarget): Visit {
  const championId = route.name === 'champion' ? route.params.id : route.name === 'build' ? target.championId ?? undefined : undefined;
  return { name: route.name, params: route.params, championId };
}

// A champion page being left keeps what it built for, when the target is still about it.
export function departing(visit: Visit, target: BuildTarget): Visit {
  // The build route may have been opened without a champion and got one while on screen.
  const championId = visit.championId ?? (visit.name === 'build' ? target.championId ?? undefined : undefined);
  return isPage(visit) && championId && target.championId === championId ? { ...visit, championId, target } : visit;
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
  return top && Object.hasOwn(BACK_LABELS, top.name) ? top : LIBRARY;
}
