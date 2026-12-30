import { expect, test } from 'vitest';
import { RANKS, type Card, kindOf, nameOf, shuffled, turnedPlace } from './deck.ts';

const card = (rank: string, suit: number): Card => RANKS.indexOf(rank) * 4 + suit;

test('the rank after the turned card is the manilha, and 4 comes after 3', () => {
  expect(kindOf(card('J', 3), card('Q', 0))).toBe(12);
  expect(kindOf(card('4', 0), card('3', 1))).toBe(9);
  expect(nameOf(card('4', 3), card('3', 1))).toBe('zap (4)');
});

test('for every turned card, kinds follow the strength of the cards', () => {
  for (let turned = 0; turned < 40; turned++) {
    const count = Array<number>(13).fill(0);
    for (let c = 0; c < 40; c++) if (c !== turned) count[kindOf(c, turned)]++;
    const place = turnedPlace(turned);
    expect(count.slice(0, 9)).toEqual(Array.from({ length: 9 }, (_, i) => (i === place ? 3 : 4)));
    expect(count.slice(9)).toEqual([1, 1, 1, 1]);
  }
});

test('a shuffle keeps the forty cards', () => {
  expect([...shuffled()].sort((a, b) => a - b)).toEqual(Array.from({ length: 40 }, (_, i) => i));
});
