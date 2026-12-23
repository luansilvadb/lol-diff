// The player's lane in big letters: their champion and the opponent's, with role and rank.
// Without a known account, the two sides of the map.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { lowerFirst, rankName } from '../loadingText.ts';

// A longer name than this would break in two lines at full size.
const LONG_NAME = 11;

export function LoadingHero({ me, opponent }: { me: RosterEntry | null; opponent: RosterEntry | null }) {
  const t = useT();
  const data = useGameData();
  const name = (p: RosterEntry) => (p.championId ? data.champName(p.championId) : t('draft.you'));
  const size = (text: string) => `disp ${text.length > LONG_NAME ? 'long' : ''}`;
  const rival = opponent?.championId ? data.champName(opponent.championId) : null;
  const left = me
    ? { title: name(me), line: [t('draft.you'), me.position ? lowerFirst(t(`role.${me.position}`)) : '', rankName(me.rank, t)].filter(Boolean).join(', ') }
    : { title: t('loading.blue'), line: t('live.blueSide') };
  const right = !me
    ? { title: t('loading.red'), line: t('live.redSide') }
    : { title: rival, line: rival ? [t('loading.rival'), rankName(opponent?.rank, t)].filter(Boolean).join(', ') : t('loading.noRival') };
  return (
    <section className="ld-hero" aria-label={t('loading.heroLabel')}>
      <div><h1 className={size(left.title)}>{left.title}</h1><p>{left.line}</p></div>
      <div>{right.title ? <h2 className={size(right.title)}>{right.title}</h2> : null}<p>{right.line}</p></div>
    </section>
  );
}
