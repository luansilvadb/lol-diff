// The texts of the title bar's status that take deciding: the game phase, why the data is not
// the newest and the account.
import type { Outdated } from '../core/data/types.ts';
import type { GameMode } from '../core/lcu/types.ts';
import type { Account } from '../core/profiles/lastPlayedAccount.ts';
import type { ClientState } from '../features/client/index.ts';
import type { Translator } from '../shared/i18n/Translator.ts';

// Modes other than a regular queue are named next to the phase.
const NAMED_MODES = ['practice', 'custom'];

function phaseLabel(client: ClientState, demo: boolean, t: Translator['t']): string {
  if (demo) return t('demo.pill');
  const phase = client.draft && client.draft.phase ? client.draft.phase : client.phase;
  return client.lcu.connected && phase && phase !== 'None' ? t(`phase.${phase}`) : '';
}

function modeSuffix(mode: GameMode | null, t: Translator['t']): string {
  if (!mode) return '';
  if (!mode.supported) return t('mode.unsupportedShort');
  return NAMED_MODES.includes(mode.key) ? t(`mode.${mode.key}`) : '';
}

export function gamePhaseText(client: ClientState, demo: boolean, t: Translator['t']): string {
  const label = phaseLabel(client, demo, t);
  const suffix = label ? modeSuffix(client.mode, t) : '';
  return suffix ? `${label} · ${suffix}` : label;
}

export function outdatedReason(outdated: Outdated, t: Translator['t']): string {
  return t(`outdated.${outdated.code}`, outdated.code === 'stale' ? {} : { patch: outdated.patch });
}

export function accountText(profile: Pick<Account, 'gameName' | 'tagLine'> | null): string {
  if (!profile || !profile.gameName) return '';
  return profile.tagLine ? `${profile.gameName}#${profile.tagLine}` : profile.gameName;
}
