// The four tabs of Settings and which one the screen opens on.
export const SETTINGS_TABS = ['game', 'widget', 'app', 'updates'] as const;
export type SettingsTab = (typeof SETTINGS_TABS)[number];

export const TAB_MEMORY = 'settings.tab';

// Without a database the app falls on this screen, so it opens where one is downloaded;
// otherwise where the player last was.
export const openingTab = (hasData: boolean, remembered: SettingsTab): SettingsTab => (hasData ? remembered : 'updates');
