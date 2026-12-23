// One player of a team table: champion and, under it, who played it. With the client's details
// the row opens the player sheet, and hovering it tells the full name, role, damage, vision and
// level.
import { fmtGold } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { useTooltip } from '../../../shared/ui/overlays/useTooltip.ts';
import { RoleBadge } from '../../../shared/ui/RoleBadge.tsx';
import { ChampIcon, ItemIcon, useGameData } from '../../database/index.ts';
import { usePlayerSheet } from '../hooks/usePlayerSheet.tsx';
import type { PostPlayer } from '../postGameModel.ts';
import { fmtInt, slashKda } from '../postGameText.ts';
import { Waiting } from './Waiting.tsx';

export function PostGameRow({ player: p, ally, waiting }: { player: PostPlayer; ally: boolean; waiting: boolean }) {
  const t = useT();
  const { locale } = useTranslator();
  const openPlayer = usePlayerSheet();
  const d = p.detail;
  const name = d?.name ? `${d.name}#${d.tag}` : '';
  const hint = useTooltip(d ? () => (
    <div>
      {name ? <h4>{name}</h4> : null}
      <RoleBadge role={d.pos} />
      <div>{t('postgame.playerHint', { dmg: fmtGold(d.dmg, locale), vision: d.vision, level: d.level })}</div>
      <div className="muted small">{t('postgame.profileHint')}</div>
    </div>
  ) : null);
  const open = d ? () => openPlayer({
    puuid: d.puuid, name, championId: d.champ, position: d.pos, items: d.items, spells: d.spells, keystone: d.keystone, level: d.level,
    scores: { kills: d.k, deaths: d.d, assists: d.a, creepScore: d.cs, wardScore: d.vision },
  }, { ally }) : undefined;
  const who = <PlayerWho player={p} />;
  return (
    <tr className={p.me ? 'me' : ''} onClick={open}>
      <th scope="row">{open ? <button type="button" className="pg-who" {...hint}>{who}</button> : <span className="pg-who">{who}</span>}</th>
      <PlayerFigures player={p} waiting={waiting} />
    </tr>
  );
}

function PlayerWho({ player: p }: { player: PostPlayer }) {
  const t = useT();
  const data = useGameData();
  return (
    <>
      <ChampIcon id={p.champ} size="xs" />
      <span className="pg-names">
        <span>{p.me ? t('draft.you') : p.champ ? data.champName(p.champ) : t('draft.empty')}</span>
        {p.detail?.name ? <span className="pg-player">{p.detail.name}</span> : null}
      </span>
    </>
  );
}

function PlayerFigures({ player: p, waiting }: { player: PostPlayer; waiting: boolean }) {
  const { locale } = useTranslator();
  const cell = (value: string | null, width: number) => value ?? (waiting ? <Waiting width={width} /> : null);
  return (
    <>
      <td className="r">{cell(p.kda && slashKda(p.kda), 40)}</td>
      <td className="r">{cell(p.cs === null ? null : String(p.cs), 24)}</td>
      <td className="r">{cell(p.gold === null ? null : fmtInt(p.gold, locale), 40)}</td>
      <td>
        {p.items ? <span className="pg-items">{p.items.map((id, i) => <ItemIcon key={`${id}-${i}`} id={id} />)}</span>
          : waiting ? <Waiting width={120} height={20} /> : null}
      </td>
    </>
  );
}
