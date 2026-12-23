// One team's table: what it took and every player with K/D/A, CS, gold and items. While the
// client's details are missing the five rows are already there.
import { useT } from '../../../shared/i18n/useT.ts';
import type { PostTeam } from '../postGameModel.ts';
import { objectivesText } from '../postGameText.ts';
import { PostGameRow } from './PostGameRow.tsx';
import { Waiting } from './Waiting.tsx';

const TEAM_SIZE = 5;

export function PostGameTeam({ team, waiting }: { team: PostTeam; waiting: boolean }) {
  const t = useT();
  const title = t(team.ally ? 'draft.allies' : 'draft.enemies');
  const unknown = waiting ? Math.max(0, TEAM_SIZE - team.players.length) : 0;
  return (
    <section className={`sup pg-team ${team.ally ? 'ally' : 'enemy'}`} aria-label={title}>
      <div className="pg-team-head">
        <h2 className="cap">{title}</h2>
        <span>{team.objectives ? objectivesText(team.objectives, t) : waiting ? <Waiting width={180} /> : null}</span>
      </div>
      <table className="num">
        <colgroup><col /><col className="pg-col-kda" /><col className="pg-col-cs" /><col className="pg-col-gold" /><col className="pg-col-items" /></colgroup>
        <thead>
          <tr>
            <th scope="col">{t('history.champion')}</th>
            <th scope="col" className="r">K/D/A</th>
            <th scope="col" className="r">CS</th>
            <th scope="col" className="r">{t('live.gold')}</th>
            <th scope="col">{t('live.colItems')}</th>
          </tr>
        </thead>
        <tbody>
          {team.players.map((p) => <PostGameRow key={p.key} player={p} ally={team.ally} waiting={waiting} />)}
          {Array.from({ length: unknown }, (_, i) => (
            <tr key={i}>
              <th scope="row"><span className="pg-who"><Waiting width={26} height={26} /><Waiting width={72} /></span></th>
              <td className="r"><Waiting width={40} /></td><td className="r"><Waiting width={24} /></td><td className="r"><Waiting width={40} /></td>
              <td><Waiting width={120} height={20} /></td>
            </tr>
          ))}
          {/* Listed only, and the rest is not coming: say so instead of an empty table. */}
          {!waiting && !team.objectives && team.players.length < TEAM_SIZE ? (
            <tr className="pg-note"><td colSpan={5}>{t('history.noDetail')}</td></tr>
          ) : null}
        </tbody>
      </table>
    </section>
  );
}
