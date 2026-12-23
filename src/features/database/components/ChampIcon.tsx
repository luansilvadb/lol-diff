// A champion's square icon ('+' for an empty slot).
import { cx } from '../../../shared/lib/format.ts';
import { useGameData } from '../hooks/useGameData.ts';

interface Props {
  id: string | null | undefined;
  size?: '' | 'xs' | 'sm';
  banned?: boolean;
  title?: string;
}

export function ChampIcon({ id, size = '', banned = false, title }: Props) {
  const data = useGameData();
  const c = data.champ(id);
  return (
    <div className={cx('champ-icon', size, banned && 'banned', !c && 'empty')} title={title || (c ? c.name : undefined)}>
      {c ? <img src={data.asset(c.icon)} alt={c.name} loading="lazy" /> : '+'}
    </div>
  );
}
