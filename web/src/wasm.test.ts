// Whole hands with the real engine. The strategy files are not in the repository: without them this file is skipped.
import { existsSync, readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { join } from 'node:path';
import { describe, expect, test } from 'vitest';
import { kindOf, shuffled, turnedPlace } from './deck.ts';
import type { HandState } from './engine.ts';

const root = join(import.meta.dirname, '..');
const file = (name: string) => join(root, 'public/first', `${name}.bin.gz`);
const wasm = join(root, 'src/wasm/deep_truco_web_bg.wasm');
const ready = existsSync(wasm) && existsSync(file('0-0-0'));
const PLACES = process.env.ALL_SCORES
  ? Array.from({ length: 144 }, (_, i) => [Math.floor(i / 12), i % 12])
  : [
      [0, 0],
      [5, 3],
      [8, 8],
      [11, 0],
      [0, 11],
      [11, 11],
    ];
const EACH = Number(process.env.HANDS ?? 6);

describe.skipIf(!ready)('the engine', () => {
  test.each(PLACES)(
    'plays whole hands at %i x %i',
    async (dealer, other) => {
      const { default: init, Hand } = await import('./wasm/deep_truco_web.js');
      await init({ module_or_path: readFileSync(wasm) });
      const scores = readFileSync(join(root, '../data/scores.tsv'), 'utf8');
      for (let n = 0; n < EACH; n++) {
        const deck = shuffled();
        const turned = deck[6];
        const cards = deck.slice(0, 6).map((c) => kindOf(c, turned));
        const first = new Uint8Array(gunzipSync(readFileSync(file(`${dealer}-${other}-${turnedPlace(turned)}`))));
        const hand = new Hand(scores, dealer, other, turnedPlace(turned), first, new Uint8Array(cards), n % 3, n);
        let steps = 0;
        for (;;) {
          const s = JSON.parse(hand.state()) as HandState;
          if (s.result) {
            expect([0, 1]).toContain(s.result.winner);
            expect([1, 3, 6, 9, 12]).toContain(s.result.points);
            if (dealer === 11 && other === 11) expect(s.result.points).toBe(1);
            break;
          }
          expect(s.offers.length).toBeGreaterThan(0);
          expect(s.offers.reduce((sum, o) => sum + o.share, 0)).toBeCloseTo(1, 2);
          // Nobody raises once a side has eleven points.
          if (dealer === 11 || other === 11) expect(s.offers.some((o) => o.act === 'raise')).toBe(false);
          hand.act(hand.draw());
          expect(++steps).toBeLessThan(40);
        }
        hand.free();
      }
    },
    60_000,
  );
});
