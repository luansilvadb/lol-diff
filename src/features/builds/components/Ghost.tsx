// The shapes of what is still being looked for, in the place and size it will have. `shape` is the
// class of the piece it stands for, or `line` for text. Their own class is not `ghost`: that is a
// button without a box, which would breathe as if it were waiting.
export function Ghost({ shape, count = 1 }: { shape: string; count?: number }) {
  return <>{Array.from({ length: count }, (_, i) => <span key={i} className={`ghost-shape ${shape}`} aria-hidden="true" />)}</>;
}
