// Settings, in tabs: your game, the widget, the application, the updates and, once something was
// measured, how far the engine has come.
import { useState } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ViewMemory } from '../../../shared/lib/Navigator.ts';
import { Entrance } from '../../../shared/ui/motion/Entrance.tsx';
import { useMaybeGameData } from '../../database/index.ts';
import { hasProgress, ProgressStamp, ProgressTab } from '../../progress/index.ts';
import { AppTab } from '../components/AppTab.tsx';
import { GameTab } from '../components/GameTab.tsx';
import { SettingsHeader } from '../components/SettingsHeader.tsx';
import { UpdatesTab } from '../components/UpdatesTab.tsx';
import { WidgetTab } from '../components/WidgetTab.tsx';
import { SavedContext } from '../hooks/savedContext.ts';
import { useSavedFlash } from '../hooks/useSavedFlash.ts';
import { SettingsService } from '../SettingsService.ts';
import { SETTINGS_TABS, TAB_MEMORY, type SettingsTab } from '../tabs.ts';

export function SettingsView({ version }: { version: string }) {
  const memory = useService(ViewMemory);
  const [remembered, setTab] = useState(() => memory.get<SettingsTab>(TAB_MEMORY, 'game'));
  const measured = hasProgress(useMaybeGameData());
  const tabs = SETTINGS_TABS.filter((id) => id !== 'progress' || measured);
  const tab = tabs.includes(remembered) ? remembered : tabs[0];
  const { saved, flash } = useSavedFlash();
  // No "Saved" for a change that did not reach the disk: the notice says so instead.
  const { saveFailed, settings } = useStore(useService(SettingsService).store);
  const choose = (next: SettingsTab) => { memory.set(TAB_MEMORY, next); setTab(next); };
  // These fill the window and scroll inside; the others are as tall as their content.
  const fill = tab === 'game' || tab === 'widget' || tab === 'progress';
  return (
    <SavedContext.Provider value={flash}>
      <Entrance replay={tab} items=".set-panel, .set-group, .set-widget > *" className={`set-screen ${fill ? 'fill' : ''}`}>
        <SettingsHeader tabs={tabs} tab={tab} onTab={choose} saved={saved && !saveFailed}>
          {tab === 'progress' ? <ProgressStamp /> : null}
        </SettingsHeader>
        {tab === 'game' ? <GameTab /> : null}
        {tab === 'widget' ? <WidgetTab /> : null}
        {tab === 'app' ? <AppTab /> : null}
        {tab === 'updates' ? <UpdatesTab version={version} /> : null}
        {tab === 'progress' ? <ProgressTab pool={settings.pool} /> : null}
      </Entrance>
    </SavedContext.Provider>
  );
}
