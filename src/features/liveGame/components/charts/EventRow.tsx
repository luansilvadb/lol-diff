// One kill or objective as a sentence: who did it, to whom or what, and when. A new one
// pushes the others down.
import * as m from 'motion/react-m';
import type { FeedEvent } from '../../../../core/live/types.ts';
import { fmtMinutes } from '../../../../shared/lib/format.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { GLIDE } from '../../../../shared/ui/motion/transitions.ts';
import { ChampIcon } from '../../../database/index.ts';
import { EventSentence } from './EventSentence.tsx';

export function EventRow({ event: e, mine }: { event: FeedEvent; mine: string | null }) {
  const t = useT();
  const icon = e.killer ?? e.victim;
  return (
    <m.li initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} transition={GLIDE}>
      <span className="lv-time num">{fmtMinutes(e.t)}</span>
      {icon ? <ChampIcon id={icon} size="xs" /> : <span className="lv-blank" />}
      <span>
        <EventSentence event={e} mine={mine} />
        {e.stolen ? <em>{t('live.stolen')}</em> : null}
      </span>
    </m.li>
  );
}
