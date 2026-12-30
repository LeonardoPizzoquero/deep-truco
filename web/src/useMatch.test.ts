import { act, renderHook, waitFor } from '@testing-library/react';
import { beforeEach, expect, test } from 'vitest';
import type { Deal, Engine, HandState } from './engine.ts';
import { useMatch } from './useMatch.ts';

/** An engine whose only offer ends the hand for the person sitting down to play. */
function stand(points: number, winner: 'person' | 'house' = 'person') {
  const deals: Deal[] = [];
  const engine = {
    deal: async (d: Deal) => {
      deals.push(d);
      return {
        mover: d.person,
        stake: 1,
        asked: 0,
        offers: [{ act: 'fold', card: null, share: 1 }],
        result: null,
      } as HandState;
    },
    act: async () => {
      const person = deals.at(-1)!.person;
      return {
        mover: 2,
        stake: 1,
        asked: 0,
        offers: [],
        result: { winner: winner === 'person' ? person : 1 - person, points, shown: false },
      } as HandState;
    },
    draw: async () => 0,
    prefetch: async () => null,
  } as Engine;
  return { engine, deals };
}

beforeEach(() => localStorage.clear());

test('the deal passes to the other side and the points stay with their owner', async () => {
  const { engine, deals } = stand(3);
  const { result } = renderHook(() => useMatch(engine, 0));
  act(() => result.current.start(true));
  for (let hand = 1; hand <= 3; hand++) {
    await waitFor(() => expect(result.current.match?.phase).toBe('playing'));
    await act(() => result.current.choose(0));
    await waitFor(() => expect(result.current.match?.phase).toBe('hand-over'));
    expect(result.current.match?.points).toEqual({ you: 3 * hand, rival: 0 });
    expect(result.current.match?.last?.folded).toBe(true);
    act(() => result.current.next());
  }
  await waitFor(() => expect(deals).toHaveLength(4));
  for (let i = 1; i < 4; i++) expect(deals[i].person).toBe(1 - deals[i - 1].person);
  // The person's points are always given from the seat they are in.
  for (const [i, d] of deals.entries())
    expect(d.person === 0 ? [d.dealer, d.other] : [d.other, d.dealer]).toEqual([3 * i, 0]);
});

test('a match ends at twelve and is not kept', async () => {
  localStorage.setItem('truco-match', JSON.stringify({ points: { you: 10, rival: 4 }, dealer: 'rival' }));
  const { engine } = stand(3);
  const { result } = renderHook(() => useMatch(engine, 0));
  act(() => result.current.start(false));
  await waitFor(() => expect(result.current.match?.phase).toBe('playing'));
  await act(() => result.current.choose(0));
  await waitFor(() => expect(result.current.match?.phase).toBe('match-over'));
  expect(result.current.match?.points).toEqual({ you: 12, rival: 4 });
  expect(localStorage.getItem('truco-match')).toBeNull();
});

test('damaged saved points start a new match', async () => {
  localStorage.setItem('truco-match', JSON.stringify({ points: { you: 40, rival: -1 }, dealer: 'you' }));
  const { engine, deals } = stand(1);
  const { result } = renderHook(() => useMatch(engine, 0));
  act(() => result.current.start(false));
  await waitFor(() => expect(deals).toHaveLength(1));
  expect([deals[0].dealer, deals[0].other]).toEqual([0, 0]);
});

test('a missing strategy file is shown as a failure', async () => {
  const { engine } = stand(1);
  engine.deal = async () => {
    throw new Error('missing');
  };
  const { result } = renderHook(() => useMatch(engine, 0));
  act(() => result.current.start(true));
  await waitFor(() => expect(result.current.match?.phase).toBe('failed'));
});
