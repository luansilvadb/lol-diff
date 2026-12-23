// Dragons, barons and the like as dashed lines over the lead chart, labelled where there is room.
import type { FeedEvent } from '../../../../core/live/types.ts';
import { percent } from '../../../../shared/ui/charts/PlotFrame.tsx';
import { placeMarkers } from '../../../../shared/ui/charts/placeMarkers.ts';
import { fractionOf, type Domain } from '../../../../shared/ui/charts/plot.ts';

interface Props { events: FeedEvent[]; names: string[]; x: Domain; width: number; headroom: number }

const ROW = 18;
// A label's width in pixels, estimated from its 12px text and the mark before it.
const labelWidth = (name: string) => name.length * 6.4 + 22;

export function ChartMarkers({ events, names, x, width, headroom }: Props) {
  const at = events.map((e) => fractionOf(e.t, x));
  const places = placeMarkers(at.map((pos, i) => ({ x: pos, width: labelWidth(names[i]) / Math.max(1, width) })), Math.floor(headroom / ROW));
  return (
    <>
      {events.map((e, i) => {
        const { side, row } = places[i];
        return (
          <span key={`${e.t}-${i}`} className={`lv-marker ${side} ${e.team === 'enemy' ? 'enemy' : 'ally'}`} aria-hidden="true"
            style={{ left: percent(at[i]), top: row === null ? headroom : row * ROW + 8 }}>
            {row === null ? null : <span><i />{names[i]}</span>}
          </span>
        );
      })}
    </>
  );
}
