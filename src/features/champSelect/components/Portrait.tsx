// A champion's square art, without a name of its own (the button or text around it has it).
import { useGameData } from '../../database/index.ts';

export function Portrait({ id }: { id: string }) {
  const data = useGameData();
  const c = data.champ(id);
  return <span className="draft-portrait">{c ? <img src={data.asset(c.icon)} alt="" loading="lazy" /> : null}</span>;
}
