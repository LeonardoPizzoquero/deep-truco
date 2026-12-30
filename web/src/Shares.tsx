import type { Card } from './deck.ts';
import { labelOf, percent } from './advice.ts';
import type { Offer } from './engine.ts';

export function Shares({
  offers,
  asked,
  stake,
  hand,
  turned,
  chosen,
}: {
  offers: Offer[];
  asked: number;
  stake: number;
  hand: Card[];
  turned: Card;
  chosen?: number;
}) {
  const rows = offers.map((o, i) => ({ o, i })).sort((a, b) => b.o.share - a.o.share);
  return (
    <ul className="shares">
      {rows.map(({ o, i }) => (
        <li key={i} className={i === chosen ? 'chosen' : ''}>
          <span>
            {labelOf(o, asked, stake, hand, turned)}
            {i === chosen && <small> (você)</small>}
          </span>
          <b>{percent(o.share)}</b>
          <i style={{ width: `${o.share * 100}%` }} />
        </li>
      ))}
    </ul>
  );
}
