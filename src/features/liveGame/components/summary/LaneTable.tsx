// Both teams lane against lane: KDA and item gold on each side and the gold between them.
import { useRef } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useBump } from '../../../../shared/hooks/useBump.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { fmtNum, fmtSigned, shortKda } from '../../format.ts';
import { laneRows } from '../../laneRows.ts';
import { LaneCell } from './LaneCell.tsx';

// Who is ahead in item gold between the two of a lane; blank while one side is empty. It
// jumps when it changes, which is when either of them buys.
function DiffCell({ diff }: { diff: number | null }) {
  const t = useT();
  const { locale } = useTranslator();
  const cell = useRef<HTMLTableCellElement>(null);
  useBump(cell, diff, 1.22);
  return (
    <td ref={cell} className={`diff ${diff === null || diff === 0 ? 'even' : diff > 0 ? 'ally' : 'enemy'}`}>
      {diff === null ? '' : diff === 0 ? t('live.even') : fmtSigned(locale, diff)}
    </td>
  );
}

export function LaneTable({ game }: { game: PlayingGame }) {
  const t = useT();
  const { locale } = useTranslator();
  const head = (label: string, className = '') => <th scope="col" className={className}>{label}</th>;
  const rows = laneRows(game.allies, game.enemies);
  return (
    <section className="sup lv-card lv-lanes" aria-label={t('live.lanesLabel')}>
      <table className="num">
        <thead>
          <tr>
            {head(t('live.colRole'), 'role')}{head(t('draft.allies'), 'who ally')}{head('K/D/A', 'kda end')}{head(t('live.colItems'), 'gold end')}
            {head(t('live.colDiff'), 'diff')}{head(t('live.colItems'), 'gold')}{head('K/D/A', 'kda')}{head(t('draft.enemies'), 'who enemy')}
          </tr>
        </thead>
        <tbody>
          {rows.map(({ role, ally, enemy }) => {
            const me = !!ally && ally.name === game.me.name;
            const diff = ally && enemy ? ally.itemGold - enemy.itemGold : null;
            return (
              <tr key={`${ally?.name}-${enemy?.name}`} className={me ? 'me' : ''}>
                <th scope="row">{role ? t(`role.${role}`) : '–'}</th>
                <td>{ally ? <LaneCell player={ally} ally me={me} /> : null}</td>
                <td className="end">{ally ? shortKda(ally.scores) : ''}</td>
                <td className="end">{ally ? fmtNum(locale, ally.itemGold) : ''}</td>
                <DiffCell diff={diff} />
                <td>{enemy ? fmtNum(locale, enemy.itemGold) : ''}</td>
                <td>{enemy ? shortKda(enemy.scores) : ''}</td>
                <td>{enemy ? <LaneCell player={enemy} ally={false} me={false} /> : null}</td>
              </tr>
            );
          })}
          {/* Five lanes even with fewer players, so the rows there are keep their height. */}
          {Array.from({ length: Math.max(0, 5 - rows.length) }, (_, i) => <tr key={i} aria-hidden="true"><td colSpan={8} /></tr>)}
        </tbody>
      </table>
    </section>
  );
}
