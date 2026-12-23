// One kill or objective as a sentence: who did it, to whom or what, and when.
import type { FeedEvent } from '../../../../core/live/types.ts';
import { fmtMinutes } from '../../../../shared/lib/format.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../../database/index.ts';

export function EventRow({ event: e, mine }: { event: FeedEvent; mine: string | null }) {
  const t = useT();
  const data = useGameData();
  const name = (id: string) => (id === mine ? t('draft.you') : data.champName(id));
  const side = e.team === 'enemy' ? 'enemy' : 'ally';
  const other = side === 'ally' ? 'enemy' : 'ally';
  const actor = e.killer ? name(e.killer) : e.team ? t(e.team === 'enemy' ? 'draft.enemies' : 'draft.allies') : '';
  const icon = e.killer ?? e.victim;
  return (
    <li>
      <span className="lv-time num">{fmtMinutes(e.t)}</span>
      {icon ? <ChampIcon id={icon} size="xs" /> : <span className="lv-blank" />}
      <span>
        {e.type === 'kills' ? (
          e.killer && e.victim ? <><b className={side}>{actor}</b> {t('live.killed')} <b className={other}>{name(e.victim)}</b></>
            : e.victim ? <><b className={other}>{name(e.victim)}</b> {t('live.died')}</> : null
        ) : (
          <>{actor ? <><b className={side}>{actor}</b>: </> : null}{e.type === 'dragons' ? t(`dragon.${e.dragon}`) : t(`obj.${e.type}`)}</>
        )}
        {e.stolen ? <em>{t('live.stolen')}</em> : null}
      </span>
    </li>
  );
}
