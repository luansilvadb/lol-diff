// One team's bans; by hand each square chooses its champion.
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { targetId } from '../picker.ts';
import type { Side, Target } from '../types.ts';
import { PlusGlyph } from './PlusGlyph.tsx';

interface Props { side: Side; bans: (string | null)[]; target: Target | null; onSelect?: (index: number) => void }

export function BanRow({ side, bans, target, onSelect }: Props) {
  const t = useT();
  const data = useGameData();
  const team = t(side === 'ally' ? 'draft.banAlly' : 'draft.banEnemy');
  return (
    <div className="draft-bans">
      <span>{t('draft.bans')}</span>
      <div className="draft-ban-list">
        {bans.map((id, i) => {
          const filling = target?.kind === 'ban' && target.side === side && target.index === i;
          const label = `${team}: ${id ? data.champName(id) : t('draft.empty')}`;
          const face = id ? <ChampIcon id={id} size="sm" banned /> : <span className="draft-ban-vacant">{onSelect ? <PlusGlyph size={12} /> : null}</span>;
          if (!onSelect) return <span key={i} className="draft-ban" role="img" aria-label={label}>{face}</span>;
          return (
            <button key={i} type="button" id={targetId({ kind: 'ban', side, index: i })} className={cx('draft-ban', filling && 'filling')}
              aria-label={`${label}. ${t('draft.chooseChampion')}`} onClick={() => onSelect(i)}>
              {face}
            </button>
          );
        })}
      </div>
    </div>
  );
}
