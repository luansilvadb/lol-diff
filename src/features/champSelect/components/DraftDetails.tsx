// The body of the details window; it follows the draft while it is open.
import { useDraftSource } from '../hooks/useDraftSource.ts';
import { DetailsBody } from './DetailsBody.tsx';

export function DraftDetails({ championId, onOpen }: { championId: string; onOpen: (championId: string) => void }) {
  const { model } = useDraftSource();
  return model ? <DetailsBody model={model} championId={championId} onOpen={onOpen} /> : null;
}
