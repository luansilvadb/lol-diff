// The body of a window opened from the loading screen: one player.
import { useLoadingDetail } from '../hooks/useLoadingDetail.ts';
import type { PlayerSubject } from '../loadingDetail.ts';
import { PlayerBrief } from './PlayerBrief.tsx';

export function LoadingDetail({ subject }: { subject: PlayerSubject }) {
  const detail = useLoadingDetail(subject);
  return detail ? <PlayerBrief {...detail} /> : null;
}
