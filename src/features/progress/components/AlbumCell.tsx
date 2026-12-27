// One portrait: how lit it is and the bar under it say where the champion stands, and so does its
// name to who points at it or listens to it.
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampIcon } from '../../database/index.ts';
import type { Standing } from '../standings.ts';
import { cellText } from '../text.ts';
import { waitOf } from '../verdict.ts';

interface Props { one: Standing; withRole: boolean; on: boolean; onPick: () => void }

export function AlbumCell({ one, withRole, on, onPick }: Props) {
  const text = cellText(one, useT(), withRole);
  const share = one.verdict === 'measuring' ? waitOf(one.lane)?.share ?? 0 : 0;
  return (
    <button type="button" className={`pr-cell ${one.verdict}`} aria-pressed={on} aria-label={text} onClick={onPick}>
      <ChampIcon id={one.id} title={text} />
      <span className={`pr-mark ${one.verdict}`}>{share ? <i style={{ width: `${share * 100}%` }} /> : null}</span>
    </button>
  );
}
