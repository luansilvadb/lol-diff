// The recommended summoner spells with why, and how the player's own compare in champion select.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { joinList, SummonerIcon, useGameData } from '../../database/index.ts';
import { spellVerdict } from '../verdicts.ts';

export function SpellsCard({ build, current }: { build: Build; current: (number | null)[] | null | undefined }) {
  const t = useT();
  const data = useGameData();
  const names = build.spells.ids.map((id) => data.summoner(id)?.name || '').filter(Boolean);
  const verdict = spellVerdict(build.spells.ids, current);
  return (
    <section className="sup cp-card cp-spells" aria-label={t('loadout.spells')}>
      <div className="cp-spells-main">
        {build.spells.ids.map((id) => <SummonerIcon key={id} id={id} />)}
        <div>
          <h2>{joinList(names, t('champion.and'))}</h2>
          <span>{t(build.spells.reason)}</span>
        </div>
      </div>
      {verdict && current ? (
        <div className={`cp-verdict ${verdict}`}>
          {t('loadout.yourSpells')}
          {current.map((id, i) => <span key={i} className="cp-own-spell"><SummonerIcon id={id} /><kbd>{i ? 'F' : 'D'}</kbd></span>)}
          <span>{t(`loadout.${verdict}`)}</span>
        </div>
      ) : null}
    </section>
  );
}
