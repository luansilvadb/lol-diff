// App self-update: the service, the banner under the title bar and the section in Settings.
// The service downloads by itself; the player only decides when to restart.
export { AppUpdateService, type UpdateState } from './AppUpdateService.ts';
export { UpdateBanner } from './components/UpdateBanner.tsx';
export { UpdateSection } from './components/UpdateSection.tsx';
export { VersionCard } from './components/VersionCard.tsx';
