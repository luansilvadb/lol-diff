// A rune page: both trees with the keystone, the runes with their short descriptions and the
// stat shards.
import type { RunePage } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { inOneLine } from '../../../shared/lib/gameText.ts';
import { RuneIcon, useGameData, type UiRune } from '../../database/index.ts';

function TreeHead({ tree }: { tree: UiRune | null }) {
  const data = useGameData();
  return <div className="tree-head">{tree ? <img src={data.asset(tree.icon)} alt="" /> : null}<span>{tree ? tree.name : ''}</span></div>;
}

// A rune with the game's short description (the tooltip has it with its line breaks).
function RuneCell({ id }: { id: number }) {
  const data = useGameData();
  const r = data.rune(id);
  return (
    <div className="rune-cell">
      <RuneIcon id={id} />
      <div className="rune-text">
        <span>{r ? r.name || '' : ''}</span>
        {r && r.description ? <span className="rune-desc" dangerouslySetInnerHTML={{ __html: inOneLine(r.description) }} /> : null}
      </div>
    </div>
  );
}

export function RunePageView({ runes }: { runes: RunePage }) {
  const t = useT();
  const data = useGameData();
  const ids = runes.selectedPerkIds;
  const keystone = data.rune(ids[0]);
  return (
    <div className="rune-page">
      <div className="rune-col">
        <TreeHead tree={data.rune(runes.primaryStyleId)} />
        <div className="keystone"><RuneIcon id={ids[0]} size="lg" /><strong>{keystone ? keystone.name : ''}</strong></div>
        <div className="rune-row">{ids.slice(1, 4).map((id) => <RuneCell key={id} id={id} />)}</div>
      </div>
      <div className="rune-col">
        <TreeHead tree={data.rune(runes.subStyleId)} />
        <div className="rune-row">{ids.slice(4, 6).map((id) => <RuneCell key={id} id={id} />)}</div>
        <div className="shards">
          {ids.slice(6).map((id, i) => <div className="rune-cell" key={`${id}-${i}`}><RuneIcon id={id} size="sm" /><span>{t(`shard.${id}`)}</span></div>)}
        </div>
      </div>
    </div>
  );
}
