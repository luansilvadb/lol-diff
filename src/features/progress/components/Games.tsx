// The measured matches, at the end of a champion's detail.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import type { Standing } from '../standings.ts';

export function Games({ one }: { one: Standing }) {
  const { t, locale } = useTranslator();
  const matches = one.lane?.matches ?? 0;
  return (
    <div className="pr-games">
      <span>{t('progress.games')}</span>
      <strong className="num">{matches.toLocaleString(locale)}</strong>
    </div>
  );
}
