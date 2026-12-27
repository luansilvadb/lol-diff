// A champion of the list. The bars are its four moments, up or down from the average of the lane.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtSigned } from '../../../shared/lib/format.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { barHeight } from '../chart.ts';
import type { Standing } from '../standings.ts';

interface Props { standing: Standing; said: 'all' | 'figures' | 'none'; chosen: boolean; peak: number; onChoose: (id: string) => void }

export function ForceCell({ standing: { id, mean, moments }, said, chosen, peak, onChoose }: Props) {
  const { t, locale } = useTranslator();
  const name = useGameData().champName(id);
  const value = fmtSigned(mean, locale, 1);
  const label = t('force.cell', { name, value });
  return (
    <button type="button" className="force-cell" aria-pressed={chosen} aria-label={label} onClick={() => onChoose(id)}>
      <ChampIcon id={id} title={label} />
      {said === 'all' ? <span className="force-name">{name}</span> : null}
      {said === 'none' ? null : (
        <>
          <strong className="num">{value}</strong>
          <span className="force-bars" aria-hidden="true">
            {moments.map(([moment], i) => <i key={i} className={moment > 0 ? 'up' : 'down'} style={{ height: barHeight(moment, peak) }} />)}
          </span>
        </>
      )}
    </button>
  );
}
