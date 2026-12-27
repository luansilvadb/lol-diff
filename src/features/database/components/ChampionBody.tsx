// Below the champion page's header: the build against the chosen opponent, the abilities,
// profile, matchups and tips, and then the longer detail. Each part of the build has its room from
// the start, and is drawn in it once it is worked out.
import { useRef } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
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
  const nav = useService(Navigator);
  const { build, found, matchups } = page;
  const open = (id: string) => nav.navigate('champion', { id });
  const body = useRef<HTMLDivElement>(null);
  useEntrance(body, null, { items: '.cp-card', delay: 0.08 });
  const skills = <SkillsCard build={build} found={found}><AbilityList champion={c} /></SkillsCard>;
  return (
    <div ref={body} className="cp-body">
      <BuyOrderPanel build={build} found={found} question={page.question} />
      {found.failed ? skills : (
        <div className="cp-two">
          <div className="cp-stack">
            <RunesCard build={build} found={found} current={page.current?.runes} />
            <SpellsCard build={build} found={found} current={page.current?.spells} />
          </div>
          {skills}
        </div>
      )}
      <div className="cp-two">
        <ChampionProfile champion={c} />
        {matchups ? <Matchups strong={matchups.strong} weak={matchups.weak} onOpen={open} /> : null}
      </div>
      <ChampionTips champion={c} />
      {found.failed ? null : (
        <>
          <ItemReasons build={build} found={found} />
          <LoadoutPanels build={build} found={found} parts={['runes']} current={page.current} apply={false} />
        </>
      )}
      <ChampionStats stats={c.stats} />
      <ChampionLore champion={c} />
    </div>
  );
}
