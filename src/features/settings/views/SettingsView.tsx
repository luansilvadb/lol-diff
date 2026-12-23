// Settings, in four tabs: your game, the widget, the application and the updates.
import { useState } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ViewMemory } from '../../../shared/lib/Navigator.ts';
import { Entrance } from '../../../shared/ui/motion/Entrance.tsx';
import { useMaybeGameData } from '../../database/index.ts';
import { AppTab } from '../components/AppTab.tsx';
import { GameTab } from '../components/GameTab.tsx';
import { SettingsHeader } from '../components/SettingsHeader.tsx';
import { UpdatesTab } from '../components/UpdatesTab.tsx';
import { WidgetTab } from '../components/WidgetTab.tsx';
import { SavedContext } from '../hooks/savedContext.ts';
import { useSavedFlash } from '../hooks/useSavedFlash.ts';
import { SettingsService } from '../SettingsService.ts';
import { openingTab, TAB_MEMORY, type SettingsTab } from '../tabs.ts';

export function SettingsView({ version }: { version: string }) {
  const data = useMaybeGameData();
  const memory = useService(ViewMemory);
  const [tab, setTab] = useState(() => openingTab(!!data, memory.get<SettingsTab>(TAB_MEMORY, 'game')));
  const { saved, flash } = useSavedFlash();
  // No "Saved" for a change that did not reach the disk: the notice says so instead.
  const { saveFailed } = useStore(useService(SettingsService).store);
  const choose = (next: SettingsTab) => { memory.set(TAB_MEMORY, next); setTab(next); };
  // These two fill the window and scroll inside; the others are as tall as their content.
  const fill = tab === 'game' || tab === 'widget';
  return (
    <SavedContext.Provider value={flash}>
      <Entrance replay={tab} items=".set-panel, .set-group, .set-widget > *" className={`set-screen ${fill ? 'fill' : ''}`}>
        <SettingsHeader tab={tab} onTab={choose} saved={saved && !saveFailed} />
        {tab === 'game' ? <GameTab onDownload={() => choose('updates')} /> : null}
        {tab === 'widget' ? <WidgetTab /> : null}
        {tab === 'app' ? <AppTab /> : null}
        {tab === 'updates' ? <UpdatesTab version={version} /> : null}
      </Entrance>
    </SavedContext.Provider>
  );
}
