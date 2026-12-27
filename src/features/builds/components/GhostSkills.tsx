// The place of the skill order while it is being worked out: the eighteen levels, with no letter.
export function GhostSkills() {
  return (
    <ol className="skill-levels num" aria-hidden="true">
      {Array.from({ length: 18 }, (_, i) => <li key={i}><strong className="ghost-shape" />{i + 1}</li>)}
    </ol>
  );
}
