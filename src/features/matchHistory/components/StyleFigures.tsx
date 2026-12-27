// The lines of a play style, or how many games it takes to have one.
import type { StyleFigure } from '../../../core/matches/playStyle.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';

export function StyleFigures({ style }: { style: StyleFigure[] }) {
  const t = useT();
  const { locale } = useTranslator();
  if (!style.length) return <li>{t('history.styleNeedsGames')}</li>;
  return <>{style.map(({ key, value }) => <li key={key}>{t(`player.style.${key}`, { v: value.toLocaleString(locale) })}</li>)}</>;
}
