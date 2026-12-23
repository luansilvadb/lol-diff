// The champions of the player's pool, each over its art with the player's results.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { champArtUrls } from '../../../shared/ui/backdrop/champArt.ts';
import { recordLine } from '../championText.ts';
import { useGameData } from '../hooks/useGameData.ts';
import type { PoolCard } from '../libraryModel.ts';

export function PoolCards({ cards, onOpen }: { cards: PoolCard[]; onOpen: (id: string) => void }) {
  const t = useT();
  const data = useGameData();
  const list = useRef<HTMLUListElement>(null);
  useEntrance(list, cards.length > 0);
  if (!cards.length) return null;
  return (
    <section className="lib-pool">
      <h2 className="cap">{t('champions.pool')} <span className="lib-pool-note">{t('champions.poolNote')}</span></h2>
      <ul ref={list}>
        {cards.map((card) => (
          <li key={card.id}>
            <button type="button" className="lib-pool-card" onClick={() => onOpen(card.id)}>
              {/* The second address serves when the centred art is missing. */}
              <img src={champArtUrls(card.id)[0]} alt="" onError={(e) => {
                const [, splash] = champArtUrls(card.id);
                if (e.currentTarget.src !== splash) e.currentTarget.src = splash;
              }} />
              <span className="lib-pool-text">
                <strong className="disp">{data.champName(card.id)}</strong>
                <span className="num">{recordLine(card.games, card.wins, t)}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
