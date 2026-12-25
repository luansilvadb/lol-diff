// What to remember before the match, in four columns: the team plan and the best ally tip on
// the player's side, the lane opponent's keystone and the enemy plan on the other.
import { useRef } from 'react';
import type { EnemyKeystone, TeamNotes } from '../../../core/recommendation/generatedTypes.ts';
import type { TextKey } from '../../../core/shared/json.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { gist, lowerFirst, sentences, splitTip } from '../loadingText.ts';
import { LoadingNote } from './LoadingNote.tsx';

interface Props { notes: TeamNotes; tip: TextKey | null; keystone: EnemyKeystone | null }

export function LoadingNotes({ notes, tip, keystone }: Props) {
  const t = useT();
  const data = useGameData();
  const { allies, enemies } = notes.composition;
  const ally = tip ? splitTip(t(tip.key, tip.params), t('loading.tipTitle', { champ: String(tip.params?.champ ?? '') })) : null;
  const style = (key: string) => lowerFirst(t(`comp.style.${key}`));
  const list = useRef<HTMLElement>(null);
  useEntrance(list, null, { delay: 0.25 });
  return (
    <section ref={list} className="ld-notes" aria-label={t('loading.notesLabel')}>
      {allies ? (
        <LoadingNote slot={1} side="ally" title={t('loading.plan', { style: style(allies.style) })}
          body={sentences(t(allies.plan[0].key, allies.plan[0].params))}
          more={{ subject: { kind: 'plan' }, detail: { kind: 'plan', composition: notes.composition } }} />
      ) : null}
      {ally ? (
        <LoadingNote slot={2} side="ally" title={ally.title} body={ally.body}
          more={{ subject: { kind: 'tips' }, detail: { kind: 'tips', allies: notes.allyTips } }} />
      ) : null}
      {keystone ? (
        <LoadingNote slot={3} side="enemy" title={t('loading.keystone', { champ: keystone.championId, rune: data.rune(keystone.keystone)?.name ?? '' })}
          body={keystone.watch ? gist(t(keystone.watch)) : t('loading.noWatch')}
          tag={keystone.predicted ? <span className="chip" title={t('rune.typicalHint')}>{t('rune.typical')}</span> : null}
          more={{ subject: { kind: 'keystone', championId: keystone.championId }, detail: { kind: 'keystone', entry: keystone } }} />
      ) : null}
      {enemies ? (
        <LoadingNote slot={4} side="enemy" title={t('loading.enemyPlan', { style: style(enemies.style) })}
          body={sentences(t(enemies.enemyLine.key, enemies.enemyLine.params))} />
      ) : null}
    </section>
  );
}
