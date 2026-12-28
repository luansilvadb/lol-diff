// The three columns of a "?" card and the lines between them. A node is as bright, and a line as
// thick, as it weighed; what hardly counted stays dark. The lines are only for the eyes: each node
// says its share by itself.
import type { CSSProperties, ReactNode } from 'react';
import type { WhyCard } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { cx } from '../../../../shared/lib/format.ts';
import { ChampIcon, ItemIcon, useGameData } from '../../../database/index.ts';
import { drawWhy, type Placed } from '../../whyGraph.ts';
import { FactorGlyph } from './FactorGlyph.tsx';

const THINNEST = 1;
const THICKEST = 8;

interface NodeProps { at: Placed<unknown>; name: string; kind: string; children?: ReactNode }

function WhyNode({ at: { weight, lit, y }, name, kind, children }: NodeProps) {
  const t = useT();
  const said = lit ? t('why.weight', { name, percent: Math.round(weight * 100) }) : t('why.little', { name });
  return (
    <li className={cx('why-node', kind, lit && 'lit')} style={{ top: `${y}%`, '--weight': weight } as CSSProperties} title={said} aria-label={said}>
      <span className="why-soma" aria-hidden="true">{children}</span>
      <span className="why-name" aria-hidden="true">{name}</span>
    </li>
  );
}

export function WhyDrawing({ card, item }: { card: WhyCard; item: number | null }) {
  const t = useT();
  const data = useGameData();
  const { height, factors, fights, parts, lines } = drawWhy(card);
  return (
    <div className="why-drawing" style={{ '--height': `${height}px` } as CSSProperties}>
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
        {lines.map(({ key, d, weight, lit, kind }) => (
          <path key={key} d={d} className={cx(kind, lit && 'lit')} style={{ strokeWidth: THINNEST + (THICKEST - THINNEST) * weight }} />
        ))}
      </svg>
      <section className="why-match">
        <h3>{t('why.match')}</h3>
        <ul>{factors.map((at) => {
          const { kind, champion } = at.of;
          return (
            <WhyNode key={champion ?? kind} at={at} kind={kind} name={champion ? data.champName(champion) : t(`why.${kind}`)}>
              {champion ? <ChampIcon id={champion} size="sm" /> : <FactorGlyph kind={kind} />}
            </WhyNode>
          );
        })}</ul>
        {card.long ? <p>{t('why.long')}</p> : factors.length ? null : <p>{t('why.noMatch')}</p>}
      </section>
      <section className="why-fights">
        <h3>{t('why.fights')}</h3>
        <ul>{fights.map((at) => <WhyNode key={at.of} at={at} kind="fight" name={t(`why.fight.${at.of}`)} />)}</ul>
      </section>
      <section className="why-parts">
        <h3>{t(item === null ? 'why.items' : 'why.item')}</h3>
        <ul>{parts.map((at, i) => {
          const { item: bought, effect, place } = at.of;
          const does = item !== null && place !== null ? data.effectName(item, place) : effect;
          const name = data.item(bought)?.name ?? does ?? t('why.stats');
          return <WhyNode key={i} at={at} kind="part" name={name}>{bought === null ? null : <ItemIcon id={bought} size="sm" />}</WhyNode>;
        })}</ul>
      </section>
    </div>
  );
}
