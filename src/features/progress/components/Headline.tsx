// How many champions pass, and all of them in one bar with its legend.
import { useT } from '../../../shared/i18n/useT.ts';
import { countVerdicts, type Standing } from '../standings.ts';
import { VERDICTS } from '../verdict.ts';

export function Headline({ list }: { list: Standing[] }) {
  const t = useT();
  const count = countVerdicts(list);
  const several = (key: string, n: number) => (n === 1 ? `${key}.one` : key);
  return (
    <>
      <div className="pr-head">
        <h2>
          <span className="disp">{count.passes}</span>{' '}
          <span className="pr-title">{t(several('progress.title', count.passes), { total: list.length })}</span>
        </h2>
        <p>{t('progress.meaning')}</p>
      </div>
      <div className="pr-tally">
        <div className="pr-stack" aria-hidden="true">
          {VERDICTS.filter((one) => count[one]).map((one) => <i key={one} className={one} style={{ flexGrow: count[one] }} />)}
        </div>
        <ul>
          {VERDICTS.map((one) => (
            <li key={one}>
              <i className={`pr-mark ${one}`} aria-hidden="true" />
              <strong>{count[one]}</strong> {t(several(`progress.count.${one}`, count[one]))}
            </li>
          ))}
        </ul>
      </div>
    </>
  );
}
