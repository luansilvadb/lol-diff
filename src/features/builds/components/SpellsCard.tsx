// The recommended summoner spells, and how the player's own compare in champion select.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { joinList, SummonerIcon, useGameData } from '../../database/index.ts';
import { spellVerdict } from '../verdicts.ts';

interface Props { build: Build; current: (number | null)[] | null | undefined }

export function SpellsCard({ build, current }: Props) {
  const t = useT();
  const data = useGameData();
  const { ids } = build.spells;
  const names = ids.map((id) => data.summoner(id)?.name || '').filter(Boolean);
  const verdict = spellVerdict(ids, current);
  return (
    <section className="sup cp-card cp-spells" aria-label={t('loadout.spells')}>
      <div className="cp-spells-main">
        {ids.map((id) => <SummonerIcon key={id} id={id} />)}
        <h2>{joinList(names, t('champion.and'))}</h2>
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
