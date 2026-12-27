// What changed since the reading before; each champion opens its own numbers.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx, fmtSigned } from '../../../shared/lib/format.ts';
import { ChampIcon } from '../../database/index.ts';
import type { Move } from '../moves.ts';
import type { Picked } from '../standings.ts';
import { moveText } from '../text.ts';

export function Moves({ moves, onPick }: { moves: Move[]; onPick: (picked: Picked) => void }) {
  const { t, locale } = useTranslator();
  return (
    <section className="sup set-panel pr-card pr-moves">
      <h2 className="set-h2">{t('progress.moves')}</h2>
      {moves.length ? null : <p className="set-note">{t('progress.noMoves')}</p>}
      {moves.map((move) => {
        const { standing: { id, name, role, verdict }, by } = move;
        return (
          <button key={id} type="button" onClick={() => onPick({ id, role })}>
            <ChampIcon id={id} />
            <span><strong>{name}</strong><small>{moveText(move, t)}</small></span>
            {by === null ? null : <b className={cx('num', verdict, by < 0 && 'down')}>{fmtSigned(by, locale, 1)}</b>}
          </button>
        );
      })}
    </section>
  );
}
