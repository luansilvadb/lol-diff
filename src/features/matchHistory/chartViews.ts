// Which charts a finished match offers, which one is on screen and, when it draws a gold lead,
// what is read at the picked moment.
import { fmtMinutes, leadTone } from '../../shared/lib/format.ts';
import type { GoldViews, LeadPoint } from './goldViews.ts';
import { fmtInt, fmtLead } from './postGameText.ts';

export type ChartView = 'items' | 'team' | 'duel' | 'damage';

// The order is the switcher's, and the first is the one shown by default.
export function offeredViews(views: GoldViews, damage: boolean): ChartView[] {
  return [views.items && 'items', views.team && 'team', views.duel && 'duel', damage && 'damage'].filter((v): v is ChartView => !!v);
}

// The chosen chart while it is still offered, else the first one.
export function shownView(chosen: ChartView | null, offered: ChartView[]): ChartView | null {
  return chosen && offered.includes(chosen) ? chosen : offered[0] ?? null;
}

function leadPoints(views: GoldViews, view: ChartView | null): LeadPoint[] | null {
  if (view === 'items') return views.items;
  if (view === 'team') return views.team;
  return view === 'duel' ? views.duel?.lead ?? null : null;
}

export interface LeadReading {
  points: LeadPoint[];
  // The picked point, null for none.
  index: number | null;
  moment: string;
  // Both amounts, empty outside the duel.
  pair: string;
  value: string;
  // Which side it favours, as a class.
  tone: string;
}

// The gold chart on screen and what it reads; null when the view draws no gold lead.
export function leadReading(views: GoldViews, view: ChartView | null, picked: number | null, locale: string): LeadReading | null {
  const points = leadPoints(views, view);
  if (!points) return null;
  // The data can change under a picked point and leave a shorter line.
  const index = picked === null ? null : Math.min(picked, points.length - 1);
  // With nothing picked it reads the end of the match.
  const shown = index ?? points.length - 1;
  const amounts = view === 'duel' ? views.duel?.amounts[shown] : undefined;
  return {
    points,
    index,
    moment: fmtMinutes(points[shown][0] * 60),
    pair: amounts ? `${fmtInt(amounts.mine, locale)} x ${fmtInt(amounts.theirs, locale)}` : '',
    value: fmtLead(points[shown][1], locale),
    tone: leadTone(points[shown][1]),
  };
}
