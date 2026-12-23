// The champion page: who the champion is over its art, the build against the chosen opponent,
// the abilities, profile, matchups and tips, and then the longer detail.
import { useRef } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import {
  BuildActions, BuildService, BuyOrderPanel, ItemReasons, LoadoutPanels, RunesCard, SkillsCard, SpellsCard, useChampionBuild,
} from '../../builds/index.ts';
import { AbilityList } from '../components/AbilityList.tsx';
import { ChampionArt } from '../components/ChampionArt.tsx';
import { ChampionHero } from '../components/ChampionHero.tsx';
import { ChampionLore } from '../components/ChampionLore.tsx';
import { ChampionProfile } from '../components/ChampionProfile.tsx';
import { ChampionStats } from '../components/ChampionStats.tsx';
import { ChampionTips } from '../components/ChampionTips.tsx';
import { Matchups } from '../components/Matchups.tsx';
import { useBack } from '../hooks/useBack.ts';
import { useGameData } from '../hooks/useGameData.ts';
import { useScrollToBuild } from '../hooks/useScrollToBuild.ts';
import { recordFor } from '../record.ts';
import type { UiChampion } from '../types.ts';

function Page({ champion: c, atBuild }: { champion: UiChampion; atBuild: boolean }) {
  const t = useT();
  const nav = useService(Navigator);
  const builds = useService(BuildService);
  const back = useBack();
  const page = useChampionBuild(c.id, c.positions);
  const { build, choice } = page;
  const buildStart = useScrollToBuild(atBuild && !!build);
  const matchups = builds.matchups(c.id);
  const open = (id: string) => nav.navigate('champion', { id });
  const sheet = useRef<HTMLDivElement>(null);
  useEntrance(sheet, null, { items: '.cp-title, .cp-intro > *', from: 'translateX(-40px)', duration: 0.6 });
  useEntrance(sheet, null, { items: '.cp-card', delay: 0.08 });
  // The build takes a moment more than the page.
  useEntrance(sheet, !!build, { first: false, items: '.cp-order, .cp-stack > *' });
  return (
    <div ref={sheet} className="cp">
      <ChampionArt championId={c.id} />
      <ChampionHero champion={c} record={recordFor(page.learned, c.id, choice.enemyId)} enemy={choice.enemyId} back={back.label} onBack={back.go}>
        <div ref={buildStart} className="cp-build-start">
          <BuildActions choice={choice} choose={page.choose} build={build} connected={page.connected} inChampSelect={page.inChampSelect} />
        </div>
      </ChampionHero>
      {build ? <BuyOrderPanel build={build} /> : <p className="sup cp-card cp-loading" role="status">{t('common.loading')}</p>}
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

// atBuild: opened through the build route, so the page starts at the build.
export function ChampionView({ id, atBuild = false }: { id: string; atBuild?: boolean }) {
  const champion = useGameData().champ(id);
  if (!champion) return null;
  // One page per champion: nothing of the previous one is left in it.
  return <Page key={champion.id} champion={champion} atBuild={atBuild} />;
}
