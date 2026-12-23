import { ChampIcon } from '../../database/index.ts';

export function ChampionCell({ id, name, on, onToggle }: { id: string; name: string; on: boolean; onToggle: (id: string) => void }) {
  return (
    <button type="button" className="set-champ" aria-pressed={on} onClick={() => onToggle(id)}>
      <span className="set-champ-art">
        <ChampIcon id={id} />
        {on ? (
          <span className="set-check" aria-hidden="true">
            <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M2.5 6.5l2.5 2.5 4.5-5.5" /></svg>
          </span>
        ) : null}
      </span>
      <span>{name}</span>
    </button>
  );
}
