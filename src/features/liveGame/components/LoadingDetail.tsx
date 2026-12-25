// The body of a window opened from the loading screen.
import { useLoadingDetail } from '../hooks/useLoadingDetail.ts';
import type { DetailSubject } from '../loadingDetail.ts';
import { DetailContent } from './DetailContent.tsx';

export function LoadingDetail({ subject }: { subject: DetailSubject }) {
  const detail = useLoadingDetail(subject);
  return detail ? <DetailContent detail={detail} /> : null;
}
