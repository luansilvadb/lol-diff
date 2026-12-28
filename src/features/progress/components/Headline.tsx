// How many champions pass, and how many are still measured.
import { useT } from '../../../shared/i18n/useT.ts';
import { countVerdicts, type Standing } from '../standings.ts';

export function Headline({ list }: { list: Standing[] }) {
  const t = useT();
  const count = countVerdicts(list);
  const notYet = count.ties + count.loses;
  const passed = list.length ? (count.passes / list.length) * 100 : 0;
  const one = count.passes === 1;
  const title = one ? 'progress.title.one' : 'progress.title';
  return (
    <>
      <div className="pr-head">
        <h2>
          <span className="disp">{count.passes}</span>{' '}
          <span className="pr-title">{t(title, { total: list.length })}</span>
        </h2>
        <p>{t('progress.meaning')}</p>
      </div>
      <div className="pr-tally">
        <div className="pr-stack" aria-hidden="true"><i className="passes" style={{ width: `${passed}%` }} /></div>
        <ul>
          <li><i className="pr-mark passes" aria-hidden="true" /><strong>{count.passes}</strong> {t(one ? 'progress.count.passes.one' : 'progress.count.passes')}</li>
          <li><i className="pr-mark not-yet" aria-hidden="true" /><strong>{notYet}</strong> {t('progress.count.notYet')}</li>
          <li><i className="pr-mark measuring" aria-hidden="true" /><strong>{count.measuring}</strong> {t('progress.count.measuring')}</li>
        </ul>
      </div>
    </>
  );
}
