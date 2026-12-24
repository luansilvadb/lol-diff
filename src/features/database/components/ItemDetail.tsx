// The chosen item: what it costs and sells for, what it gives, what it does and its build path
// both ways. The description is Data Dragon markup reduced to a fixed set of tags by the
// database builder, so it is rendered as HTML.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { itemText, shownDescription } from '../itemText.ts';
import type { UiItem } from '../types.ts';
import { ItemEffects } from './ItemEffects.tsx';
import { ItemIcon } from './ItemIcon.tsx';
import { ItemPath } from './ItemPath.tsx';

export function ItemDetail({ item: it, onSelect }: { item: UiItem | null; onSelect: (id: number) => void }) {
  const { t, locale, lang } = useTranslator();
  if (!it) return <p className="muted">{t('items.select')}</p>;
  const gold = (n: number) => n.toLocaleString(locale);
  const text = itemText(shownDescription(it), lang);
  return (
    <>
      <div className="lib-panel-head">
        <ItemIcon id={it.id} />
        <div>
          <h2 className="cap">{it.name}</h2>
          <strong className="cap num lib-panel-gold">{t('common.gold', { n: gold(it.gold.total) })}</strong>
          <span className="num lib-panel-sell">
            {`${it.from.length ? `${t('items.combine', { n: gold(it.gold.base) })} ` : ''}${t('items.sellFor', { n: gold(it.gold.sell) })}`}
          </span>
        </div>
      </div>
      {it.plaintext ? <p className="lib-panel-plain">{it.plaintext}</p> : null}
      {text.stats.length ? (
        <ul className="item-desc lib-panel-stats num">{text.stats.map((line, i) => <li key={i} dangerouslySetInnerHTML={{ __html: line }} />)}</ul>
      ) : null}
      {text.paragraphs.length ? (
        <div className="item-desc lib-panel-text">{text.paragraphs.map((p, i) => <p key={i} dangerouslySetInnerHTML={{ __html: p }} />)}</div>
      ) : null}
      <ItemEffects item={it} />
      <ItemPath title={t('items.buildsFrom')} ids={it.from} onSelect={onSelect} />
      <ItemPath title={t('items.buildsInto')} ids={it.into} onSelect={onSelect} />
    </>
  );
}
