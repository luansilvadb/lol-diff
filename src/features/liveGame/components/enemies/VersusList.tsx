// The player against the enemy, figure by figure, each with a bar split between the two, which
// opens from the middle.
import * as m from 'motion/react-m';
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { FILL } from '../../../../shared/ui/motion/transitions.ts';
import { useGameData } from '../../../database/index.ts';
import { fmtDec, fmtNum, fmtRatio, shortKda } from '../../format.ts';
import { versusRows, type VersusKey } from '../../versusRows.ts';

const LABELS: Record<VersusKey, string> = { cs: 'live.cs', csm: 'live.csPerMinute', level: 'live.levelWord', gold: 'live.itemGold', vision: 'live.vision' };

export function VersusList({ me, other, gameTime }: { me: LivePlayer; other: LivePlayer; gameTime: number }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const ratio = (p: LivePlayer) => t('live.kdaRatio', { n: fmtRatio(locale, p.scores) });
  return (
    <div className="lv-versus num">
      <h3 className="cap">{t('live.youAnd', { champ: other.championId ?? t('live.unknownChampion') })}</h3>
      <dl>
        <div title={`${t('draft.you')}: ${ratio(me)} · ${data.champName(other.championId)}: ${ratio(other)}`}>
          <dd>{shortKda(me.scores)}</dd><dt>K/D/A</dt><dd>{shortKda(other.scores)}</dd>
        </div>
        {versusRows(me, other, gameTime).map(({ key, mine, theirs, share }) => {
          const format = (v: number) => (key === 'csm' ? fmtDec(locale, v) : fmtNum(locale, v));
          return (
            <div key={key}>
              <dd>{format(mine)}</dd><dt>{t(LABELS[key])}</dt><dd>{format(theirs)}</dd>
              <span className="lv-split" aria-hidden="true">{[share, 1 - share].map((part, i) => <m.i key={i} initial={{ flexGrow: 0.5 }} animate={{ flexGrow: part }} transition={FILL} />)}</span>
            </div>
          );
        })}
      </dl>
    </div>
  );
}
