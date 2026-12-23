// The middle of the match chart panel: the gold lead, the damage bars, or the place of a chart
// that is still coming or does not exist.
import { useT } from '../../../shared/i18n/useT.ts';
import type { ChartView, LeadReading } from '../chartViews.ts';
import type { PostTeam } from '../postGameModel.ts';
import { DamageBars } from './DamageBars.tsx';
import { LeadChart } from './LeadChart.tsx';

interface Props {
  lead: LeadReading | null;
  view: ChartView | null;
  label: string;
  teams: PostTeam[];
  waiting: boolean;
  onPick: (index: number | null) => void;
}

export function ChartPlot({ lead, view, label, teams, waiting, onPick }: Props) {
  const t = useT();
  if (lead) {
    const valueText = [lead.moment, lead.pair, lead.value].filter(Boolean).join(', ');
    // Another chart draws itself anew.
    return <LeadChart key={view} points={lead.points} label={label} index={lead.index} valueText={valueText} onPick={onPick} />;
  }
  if (view === 'damage') return <DamageBars teams={teams} />;
  return (
    <div className="pg-plot pg-no-chart">
      {waiting ? <><span className="pg-wait" /><span className="sr-only">{t('player.loading')}</span></> : <p>{t('history.noTimeline')}</p>}
    </div>
  );
}
