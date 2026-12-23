// Who the champion is, closing the page.
import { useT } from '../../../shared/i18n/useT.ts';
import type { UiChampion } from '../types.ts';

export function ChampionLore({ champion: c }: { champion: UiChampion }) {
  const t = useT();
  if (!c.blurb) return null;
  return (
    <section className="cp-lore">
      <h2 className="cap">{t('champion.about', { champ: c.id })}</h2>
      <p>{c.blurb}</p>
    </section>
  );
}
