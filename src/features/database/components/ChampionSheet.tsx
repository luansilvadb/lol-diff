// The champion page: who the champion is over its art, there at once, and below it what the
// engine's answer fills.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { BuildActions, type useChampionBuild } from '../../builds/index.ts';
import { useBack } from '../hooks/useBack.ts';
import { useScrollToBuild } from '../hooks/useScrollToBuild.ts';
import { recordFor } from '../record.ts';
import type { UiChampion } from '../types.ts';
import { ChampionArt } from './ChampionArt.tsx';
import { ChampionBody } from './ChampionBody.tsx';
import { ChampionHero } from './ChampionHero.tsx';

interface Props { champion: UiChampion; page: ReturnType<typeof useChampionBuild>; atBuild: boolean }

export function ChampionSheet({ champion: c, page, atBuild }: Props) {
  const back = useBack();
  const { build, choice } = page;
  const buildStart = useScrollToBuild(atBuild && page.answered);
  const sheet = useRef<HTMLDivElement>(null);
  useEntrance(sheet, null, { items: '.cp-title, .cp-intro > *', from: 'translateX(-40px)', duration: 0.6 });
  return (
    <div ref={sheet} className="cp">
      <ChampionArt championId={c.id} />
      <ChampionHero champion={c} record={recordFor(page.learned, c.id, choice.enemyId)} enemy={choice.enemyId} back={back.label} onBack={back.go}>
        <div ref={buildStart} className="cp-build-start">
          <BuildActions choice={choice} choose={page.choose} build={build} found={page.found} connected={page.connected} inChampSelect={page.inChampSelect} />
        </div>
      </ChampionHero>
      {/* All of it at once: the matchups come with the answer, and drawn without them what is below would move. */}
      {page.answered ? <ChampionBody champion={c} page={page} /> : null}
    </div>
  );
}
