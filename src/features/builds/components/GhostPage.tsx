// The place of a rune page while it is being worked out: as many runes and shards as one has.
import { Ghost } from './Ghost.tsx';

const Cell = ({ small = false }: { small?: boolean }) => (
  <div className="rune-cell">
    <Ghost shape={`rune-icon ${small ? 'sm' : ''}`} />
    <div className="rune-text"><Ghost shape="line" />{small ? null : <Ghost shape="line wide" count={2} />}</div>
  </div>
);
const cells = (count: number, small = false) => Array.from({ length: count }, (_, i) => <Cell key={i} small={small} />);

export function GhostPage() {
  return (
    <div className="rune-page" aria-hidden="true">
      <div className="rune-col">
        <div className="tree-head"><Ghost shape="line" /></div>
        <div className="keystone"><Ghost shape="rune-icon lg" /><Ghost shape="line" /></div>
        <div className="rune-row">{cells(3)}</div>
      </div>
      <div className="rune-col">
        <div className="tree-head"><Ghost shape="line" /></div>
        <div className="rune-row">{cells(2)}</div>
        <div className="shards">{cells(3, true)}</div>
      </div>
    </div>
  );
}
