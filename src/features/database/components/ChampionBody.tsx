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
  const { build, failed, matchups } = page;
  const open = (id: string) => nav.navigate('champion', { id });
  const body = useRef<HTMLDivElement>(null);
  useEntrance(body, null, { items: '.cp-card', delay: 0.08 });
  const skills = <SkillsCard build={build}><AbilityList champion={c} /></SkillsCard>;
  return (
    <div ref={body} className="cp-body">
      {failed ? <p className="sup cp-card" role="status">{t('build.failed')}</p> : null}
      {build ? (
        <>
          <BuyOrderPanel build={build} />
          <div className="cp-two">
            <div className="cp-stack">
              <RunesCard build={build} current={page.current?.runes} />
              <SpellsCard build={build} current={page.current?.spells} />
            </div>
            {skills}
          </div>
        </>
      ) : skills}
      <div className="cp-two">
        <ChampionProfile champion={c} />
        {matchups ? <Matchups strong={matchups.strong} weak={matchups.weak} onOpen={open} /> : null}
      </div>
      <ChampionTips champion={c} />
      {build ? (
        <>
          <ItemReasons build={build} />
          <LoadoutPanels build={build} parts={['runes']} current={page.current} apply={false} />
        </>
      ) : null}
      <ChampionStats stats={c.stats} />
      <ChampionLore champion={c} />
    </div>
  );
}
