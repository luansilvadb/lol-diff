// From how many matches, and while there is no answer, about how many it takes.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { FillBar } from '../../../shared/ui/motion/FillBar.tsx';
import type { Standing } from '../standings.ts';
import { waitOf } from '../verdict.ts';

export function Games({ one }: { one: Standing }) {
  const { t, locale } = useTranslator();
  const matches = one.lane?.matches ?? 0;
  const wait = one.verdict === 'measuring' ? waitOf(one.lane) : null;
  const settled = one.verdict !== 'measuring';
  return (
    <div className={`pr-games ${one.verdict}`}>
      <div>
        <span>{t('progress.games')}</span>
        <strong className="num">{wait ? t('progress.gamesOf', { n: matches, needed: wait.needed }) : matches.toLocaleString(locale)}</strong>
      </div>
      {settled || wait || !matches ? <div className="pr-track" aria-hidden="true"><FillBar share={settled ? 1 : wait?.share ?? 0} /></div> : null}
    </div>
  );
}
