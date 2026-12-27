// The champions whose confidence changed, with a number only when one exists.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ChampIcon } from '../../database/index.ts';
import type { Move } from '../moves.ts';
import type { Picked } from '../standings.ts';
import { moveText } from '../text.ts';

export function Moves({ moves, onPick }: { moves: Move[]; onPick: (picked: Picked) => void }) {
  const { t } = useTranslator();
  return (
    <section className="sup set-panel pr-card pr-moves">
      <h2 className="set-h2">{t('progress.moves')}</h2>
      {moves.length ? null : <p className="set-note">{t('progress.noMoves')}</p>}
      {moves.map((move) => {
        const { standing: { id, name, role, verdict } } = move;
        return (
          <button key={id} className={cx('pr-move', verdict === 'passes' && 'passes')} type="button" onClick={() => onPick({ id, role })}>
            <ChampIcon id={id} />
            <span><strong>{name}</strong><small>{moveText(move, t)}</small></span>
          </button>
        );
      })}
    </section>
  );
}
