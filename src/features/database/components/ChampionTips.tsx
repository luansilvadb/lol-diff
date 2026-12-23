// Riot's tips for playing as and against the champion.
import { useT } from '../../../shared/i18n/useT.ts';
import type { UiChampion } from '../types.ts';

export function ChampionTips({ champion: c }: { champion: UiChampion }) {
  const t = useT();
  if (!c.allytips?.length && !c.enemytips?.length) return null;
  const column = (kind: 'ally' | 'enemy', title: string, list: string[]) => (list.length ? (
    <div className={`cp-tips-${kind}`}>
      <h2 className="cap">{title}</h2>
      {list.map((tip, i) => <p key={i}>{tip}</p>)}
    </div>
  ) : null);
  return (
    <section className="cp-tips" aria-label={t('champion.tips')}>
      {column('ally', t('champion.playingAs', { champ: c.id }), c.allytips || [])}
      {column('enemy', t('champion.playingAgainst', { champ: c.id }), c.enemytips || [])}
    </section>
  );
}
