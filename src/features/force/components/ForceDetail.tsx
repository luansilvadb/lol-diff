// The chosen champion: how much more it wins, when in the match, and against how many. Its name
// opens its page.
import type { Role } from '../../../core/data/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx, fmtSigned } from '../../../shared/lib/format.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import type { Standing } from '../standings.ts';
import { ForceChart } from './ForceChart.tsx';

interface Props { standing: Standing; role: Role; of: number; minutes: number[]; reach: number; onOpen: () => void }

export function ForceDetail({ standing: one, role, of, minutes, reach, onOpen }: Props) {
  const { t, locale } = useTranslator();
  const name = useGameData().champName(one.id);
  const values = one.moments.map(([value]) => value);
  const worst = Math.min(...values);
  const figures = [
    [t('force.worst'), t('force.worstAt', { value: fmtSigned(worst, locale, 1), n: minutes[values.indexOf(worst)] })],
    [t('force.against'), t('force.opponents', { n: one.beats, total: one.faced })],
    [t('force.fights'), one.fights.toLocaleString(locale)],
  ];
  return (
    <>
      <div className="force-who">
        <ChampIcon id={one.id} />
        <div>
          <h2 className="cap">
            <button type="button" title={t('force.open')} onClick={onOpen}>
              {name}
              <svg aria-hidden="true" width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round"><path d="M7 4l5 5-5 5" /></svg>
            </button>
          </h2>
          <p>{t(`force.place.${role}`, { tier: t(`force.tier.${one.tier}`), place: one.place, n: of })}</p>
        </div>
      </div>
      <p className="force-sum">
        <strong className={cx('disp num', one.tier === 'broken' && 'gold-text')}>{fmtSigned(one.mean, locale, 1)}</strong>
        <span>{t(one.mean < 0 ? 'force.fewer' : 'force.more')}</span>
      </p>
      <div>
        <h3>{t(`force.above.${values.filter((value) => value > 0).length}`)}</h3>
        <ForceChart moments={one.moments} minutes={minutes} reach={reach} />
      </div>
      <dl className="num">
        {figures.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}
      </dl>
    </>
  );
}
