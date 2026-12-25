// What the loading screen tells more about, in a window and in the preview on hover.
import type { Detail } from '../loadingDetail.ts';
import { KeystoneDetail } from './KeystoneDetail.tsx';
import { PlanDetail } from './PlanDetail.tsx';
import { PlayerBrief } from './PlayerBrief.tsx';
import { TipsDetail } from './TipsDetail.tsx';

export function DetailContent({ detail }: { detail: Detail }) {
  if (detail.kind === 'player') {
    const { player, side, me, brief, watch } = detail;
    return <PlayerBrief player={player} side={side} me={me} brief={brief} watch={watch} />;
  }
  if (detail.kind === 'plan') return <PlanDetail composition={detail.composition} />;
  if (detail.kind === 'tips') return <TipsDetail allies={detail.allies} />;
  return <KeystoneDetail entry={detail.entry} />;
}
