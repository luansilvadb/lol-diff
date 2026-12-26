// Below the champion page's header: the build against the chosen opponent, the abilities,
// profile, matchups and tips, and then the longer detail.
import { useRef } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import {
  BuyOrderPanel, ItemReasons, LoadoutPanels, RunesCard, SkillsCard, SpellsCard, type useChampionBuild,
} from '../../builds/index.ts';
import type { UiChampion } from '../types.ts';
import { AbilityList } from './AbilityList.tsx';
import { ChampionLore } from './ChampionLore.tsx';
import { ChampionProfile } from './ChampionProfile.tsx';
import { ChampionStats } from './ChampionStats.tsx';
import { ChampionTips } from './ChampionTips.tsx';
import { Matchups } from './Matchups.tsx';

interface Props { champion: UiChampion; page: ReturnType<typeof useChampionBuild> }

export function ChampionBody({ champion: c, page }: Props) {
  const t = useT();
  const nav = useService(Navigator);
  const { build, matchups } = page;
  const open = (id: string) => nav.navigate('champion', { id });
  const body = useRef<HTMLDivElement>(null);
  useEntrance(body, null, { items: '.cp-card', delay: 0.08 });
  // The build takes a moment more than the page.
  useEntrance(body, !!build, { first: false, items: '.cp-order, .cp-stack > *' });
  return (
    <div ref={body} className="cp-body">
      {build ? <BuyOrderPanel build={build} question={page.question} /> : <p className="sup cp-card cp-loading" role="status">{t('common.loading')}</p>}
      <div className="cp-two">
        <div className="cp-stack">
          {build ? <RunesCard build={build} current={page.current?.runes} /> : null}
          {build ? <SpellsCard build={build} current={page.current?.spells} /> : null}
        </div>
        <SkillsCard build={build}><AbilityList champion={c} /></SkillsCard>
      </div>
      <div className="cp-two">
        <ChampionProfile champion={c} />
        <Matchups strong={matchups.strong} weak={matchups.weak} onOpen={open} />
      </div>
      <ChampionTips champion={c} />
      {build ? <ItemReasons build={build} /> : null}
      {build ? <LoadoutPanels build={build} parts={['runes']} current={page.current} guide={page.guide} apply={false} /> : null}
      <ChampionStats stats={c.stats} />
      <ChampionLore champion={c} />
    </div>
  );
}
