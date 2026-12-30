import init, { Hand } from './wasm/deep_truco_web.js';
import scores from '../../data/scores.tsv?raw';
import type { Call, HandState } from './engine.ts';

const files = new Map<string, Promise<Uint8Array>>();
function firstRound(name: string) {
  let file = files.get(name);
  if (!file) {
    file = fetch(`${import.meta.env.BASE_URL}first/${name}.bin.gz`).then(async (r) => {
      if (!r.ok || r.headers.get('content-type')?.includes('html')) throw new Error('missing');
      const body = await r.arrayBuffer();
      // Some servers already undo the compression.
      if (new Uint8Array(body, 0, 2)[0] !== 0x1f || new Uint8Array(body, 0, 2)[1] !== 0x8b) return new Uint8Array(body);
      return new Uint8Array(
        await new Response(new Blob([body]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer(),
      );
    });
    file.catch(() => files.delete(name));
    files.set(name, file);
  }
  return file;
}

let hand: Hand | null = null;
const state = () => JSON.parse(hand!.state()) as HandState;

self.onmessage = async ({ data }: MessageEvent<{ id: number; call: Call }>) => {
  const { id, call } = data;
  try {
    let answer: HandState | number | null = null;
    if (call.do === 'fetch') await firstRound(call.file);
    else if (call.do === 'deal') {
      await init();
      const first = await firstRound(`${call.dealer}-${call.other}-${call.turned}`);
      hand?.free();
      hand = new Hand(
        scores,
        call.dealer,
        call.other,
        call.turned,
        first,
        new Uint8Array(call.cards),
        call.person,
        call.seed,
      );
      answer = state();
    } else if (call.do === 'act') {
      hand!.act(call.offer);
      answer = state();
    } else answer = hand!.draw();
    self.postMessage({ id, answer });
  } catch (error) {
    self.postMessage({ id, error: String(error instanceof Error ? error.message : error) });
  }
};
