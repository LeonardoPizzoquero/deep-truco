import { useCallback, useEffect, useRef, useState } from 'react';
import { type Card, kindOf, shuffled, turnedPlace } from './deck.ts';
import type { Engine, HandState, Offer } from './engine.ts';

export type Side = 'you' | 'rival';
export interface Played {
  side: Side;
  card: Card;
  hidden: boolean;
}
/** One of your decisions, kept to look at after the hand. */
export interface Decision {
  offers: Offer[];
  chosen: number;
  card: Card | null;
  round: number;
  asked: number;
  stake: number;
}
export interface Match {
  points: Record<Side, number>;
  dealer: Side;
  turned: Card;
  hands: Record<Side, Card[]>;
  table: Played[];
  state: HandState | null;
  /** What each side just said. */
  says: Partial<Record<Side, string>>;
  decisions: Decision[];
  phase: 'loading' | 'playing' | 'hand-over' | 'match-over' | 'failed';
  last: { winner: Side; points: number; folded: boolean } | null;
}

const SHOUT: Record<number, string> = { 3: 'Truco!', 6: 'Seis!', 9: 'Nove!', 12: 'Doze!' };
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const other = (s: Side): Side => (s === 'you' ? 'rival' : 'you');
const KEEP = 'truco-match';

function saved(): { points: Record<Side, number>; dealer: Side } | null {
  try {
    const m = JSON.parse(localStorage.getItem(KEEP) ?? 'null');
    return m &&
      [m.points?.you, m.points?.rival].every((x) => Number.isInteger(x) && x >= 0 && x < 12) &&
      ['you', 'rival'].includes(m.dealer)
      ? m
      : null;
  } catch {
    return null;
  }
}

export function useMatch(engine: Engine, pace = 850) {
  const [match, setMatch] = useState<Match | null>(null);
  const now = useRef<Match | null>(null);
  const turn = useRef(0);
  const put = useCallback((m: Match) => {
    now.current = m;
    setMatch(m);
  }, []);

  /** Applies an offer of whoever moves to the table. */
  const apply = useCallback(
    async (index: number) => {
      const m = now.current!;
      const s = m.state!;
      const side: Side = s.mover === (m.dealer === 'you' ? 0 : 1) ? 'you' : 'rival';
      const offer = s.offers[index];
      const id = turn.current;
      const hand = m.hands[side];
      const card =
        offer.card === null
          ? offer.act === 'show'
            ? hand[0]
            : null
          : hand.find((c) => kindOf(c, m.turned) === offer.card)!;
      const table = card === null ? m.table : [...m.table, { side, card, hidden: offer.act === 'hide' }];
      const says =
        offer.act === 'raise'
          ? { [side]: SHOUT[s.asked ? s.asked + 3 : s.stake === 1 ? 3 : s.stake + 3] }
          : offer.act === 'accept'
            ? { [side]: 'Desce!' }
            : offer.act === 'fold'
              ? { [side]: 'Corro.' }
              : {};
      const decisions =
        side === 'you'
          ? [
              ...m.decisions,
              {
                offers: s.offers,
                chosen: index,
                card,
                round: Math.floor(m.table.length / 2) + 1,
                asked: s.asked,
                stake: s.stake,
              },
            ]
          : m.decisions;
      put({
        ...m,
        table,
        hands: { ...m.hands, [side]: hand.filter((c) => c !== card) },
        says,
        decisions,
        state: { ...s, mover: 2, offers: [] },
      });
      const next = await engine.act(index);
      if (turn.current !== id) return;
      let after = { ...now.current!, state: next };
      if (next.result) {
        await wait(offer.act === 'fold' ? pace : pace / 2);
        if (turn.current !== id) return;
        if (next.result.shown)
          for (const x of ['you', 'rival'] as const)
            for (const c of after.hands[x])
              after = {
                ...after,
                table: [...after.table, { side: x, card: c, hidden: false }],
                hands: { ...after.hands, [x]: [] },
              };
        const winner: Side = next.result.winner === (m.dealer === 'you' ? 0 : 1) ? 'you' : 'rival';
        const points = { ...after.points, [winner]: Math.min(12, after.points[winner] + next.result.points) };
        put({
          ...after,
          says: {},
          points,
          last: { winner, points: next.result.points, folded: offer.act === 'fold' },
          phase: points[winner] >= 12 ? 'match-over' : 'hand-over',
        });
        try {
          if (points[winner] >= 12) localStorage.removeItem(KEEP);
          else localStorage.setItem(KEEP, JSON.stringify({ points, dealer: other(m.dealer) }));
        } catch {
          /* private mode */
        }
        return;
      }
      put(after);
    },
    [engine, pace, put],
  );

  const deal = useCallback(
    async (points: Record<Side, number>, dealer: Side) => {
      const id = ++turn.current;
      const deck = shuffled();
      const turned = deck[6];
      const hands = { you: deck.slice(0, 3), rival: deck.slice(3, 6) };
      const base: Match = {
        points,
        dealer,
        turned,
        hands,
        table: [],
        state: null,
        says: {},
        decisions: [],
        phase: 'loading',
        last: null,
      };
      put(base);
      const away = other(dealer);
      try {
        const state = await engine.deal({
          dealer: points[dealer],
          other: points[away],
          turned: turnedPlace(turned),
          cards: [...hands[dealer], ...hands[away]].map((c) => kindOf(c, turned)),
          person: dealer === 'you' ? 0 : 1,
          seed: crypto.getRandomValues(new Uint32Array(1))[0],
        });
        if (turn.current === id) put({ ...now.current!, state, phase: 'playing' });
      } catch {
        if (turn.current === id) put({ ...base, phase: 'failed' });
      }
    },
    [engine, put],
  );

  // The rival moves, after a breath.
  useEffect(() => {
    if (match?.phase !== 'playing' || !match.state || match.state.mover === 2) return;
    if (match.state.mover === (match.dealer === 'you' ? 0 : 1)) return;
    const id = turn.current;
    void (async () => {
      const [index] = await Promise.all([
        engine.draw(),
        wait(match.table.length % 2 === 0 && match.table.length > 0 ? pace * 1.5 : pace),
      ]);
      if (turn.current === id && now.current === match) void apply(index);
    })();
  }, [match, engine, apply, pace]);

  const start = useCallback(
    (fresh: boolean) => {
      const old = fresh ? null : saved();
      void deal(old?.points ?? { you: 0, rival: 0 }, old?.dealer ?? (Math.random() < 0.5 ? 'you' : 'rival'));
    },
    [deal],
  );
  const next = useCallback(() => {
    const m = now.current!;
    void deal(m.points, other(m.dealer));
  }, [deal]);
  const retry = useCallback(() => void deal(now.current!.points, now.current!.dealer), [deal]);
  return { match, start, next, retry, choose: apply };
}
