// How the account plays, in figures counted from its games.
import type { StyleFigure } from '../../../core/matches/playStyle.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { StyleFigures } from './StyleFigures.tsx';

export function StyleAside({ style }: { style: StyleFigure[] }) {
  const t = useT();
  return (
    <section className="sup hs-box hs-style" aria-label={t('history.style')}>
      <h2>{t('history.style')}</h2>
      <ul className="num"><StyleFigures style={style} /></ul>
    </section>
  );
}
