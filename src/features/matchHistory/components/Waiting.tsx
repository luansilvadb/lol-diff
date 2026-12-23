// The place of a figure the client has not delivered yet, so nothing moves when it does.
export function Waiting({ width, height = 14 }: { width: number; height?: number }) {
  return <span className="pg-wait" aria-hidden="true" style={{ width, height }} />;
}
