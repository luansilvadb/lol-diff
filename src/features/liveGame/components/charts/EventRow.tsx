// One kill or objective as a sentence: who did it, to whom or what, and when.
import type { FeedEvent } from '../../../../core/live/types.ts';
import { fmtMinutes } from '../../../../shared/lib/format.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ChampIcon } from '../../../database/index.ts';
import { EventSentence } from './EventSentence.tsx';

export function EventRow({ event: e, mine }: { event: FeedEvent; mine: string | null }) {
  const t = useT();
  const icon = e.killer ?? e.victim;
  return (
    <li>
      <span className="lv-time num">{fmtMinutes(e.t)}</span>
      {icon ? <ChampIcon id={icon} size="xs" /> : <span className="lv-blank" />}
      <span>
        <EventSentence event={e} mine={mine} />
        {e.stolen ? <em>{t('live.stolen')}</em> : null}
      </span>
    </li>
  );
}
