// Rune page and summoner spells, shared by the champion page and the Draft view.
// `current` (the player's own runes and spells) adds a verdict to each panel; parts: which
// panels to show (the champion page shows the runes only); apply: whether the runes panel carries
// its own export button (the champion page has one at the top).
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import type { ClientRunePage } from '../../../core/lcu/types.ts';
import type { LiveRunePage } from '../../../core/live/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ClientService } from '../../client/index.ts';
import type { Found } from '../tuning.ts';
import { RunesPanel } from './RunesPanel.tsx';
import { SpellsPanel } from './SpellsPanel.tsx';

interface Props {
  build: Build | null;
  found: Found;
  current?: { runes: ClientRunePage | LiveRunePage | null; spells: (number | null)[] | null } | null;
  parts: ('runes' | 'spells')[];
  apply?: boolean;
}

export function LoadoutPanels({ build, found, current = null, parts, apply = true }: Props) {
  const client = useStore(useService(ClientService).store);
  const connected = client.lcu.connected;
  const champSelect = connected && !!client.draft;
  return (
    <div className="loadout">
      {parts.includes('runes') ? <RunesPanel build={build} found={found} connected={connected} current={current ? current.runes : undefined} apply={apply} /> : null}
      {parts.includes('spells') ? (
        <div className="loadout-side">
          <SpellsPanel build={build} found={found} inChampSelect={champSelect} current={current ? current.spells : undefined} />
        </div>
      ) : null}
    </div>
  );
}
