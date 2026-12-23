// Who did what in a feed event: a champion kill, or an objective taken.
import type { FeedEvent } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useGameData } from '../../../database/index.ts';

export function EventSentence({ event: e, mine }: { event: FeedEvent; mine: string | null }) {
  const t = useT();
  const data = useGameData();
  const name = (id: string) => (id === mine ? t('draft.you') : data.champName(id));
  const side = e.team === 'enemy' ? 'enemy' : 'ally';
  if (e.type === 'kills') {
    const other = side === 'ally' ? 'enemy' : 'ally';
    if (e.killer && e.victim) return <><b className={side}>{name(e.killer)}</b> {t('live.killed')} <b className={other}>{name(e.victim)}</b></>;
    // No champion to credit: only the death is told.
    return e.victim ? <><b className={other}>{name(e.victim)}</b> {t('live.died')}</> : null;
  }
  // No champion to name: the team that took it is named instead.
  const actor = e.killer ? name(e.killer) : e.team ? t(e.team === 'enemy' ? 'draft.enemies' : 'draft.allies') : '';
  return <>{actor ? <><b className={side}>{actor}</b>: </> : null}{e.type === 'dragons' ? t(`dragon.${e.dragon}`) : t(`obj.${e.type}`)}</>;
}
