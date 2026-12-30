// Real cards, and the kinds the solver knows. A card is rank * 4 + suit; ranks and suits go from weak to strong.
export const RANKS = ['4', '5', '6', '7', 'Q', 'J', 'K', 'A', '2', '3'];
export const SUITS = ['ouros', 'espadas', 'copas', 'paus'] as const;
export type Card = number;

export const rankOf = (card: Card) => card >> 2;
export const suitOf = (card: Card) => card & 3;
/** The rank of the manilhas: the one after the turned card. */
export const wildOf = (turned: Card) => (rankOf(turned) + 1) % 10;
export const isWild = (card: Card, turned: Card) => rankOf(card) === wildOf(turned);

/** Kind of a card for the solver: 0 to 8 the plain ranks, 9 to 12 the manilhas. */
export function kindOf(card: Card, turned: Card) {
  const wild = wildOf(turned);
  const rank = rankOf(card);
  return rank === wild ? 9 + suitOf(card) : rank - (wild < rank ? 1 : 0);
}

/** Place of the turned rank among the plain ones: it names the solver's file. */
export const turnedPlace = (turned: Card) => kindOf(turned, turned);

export function nameOf(card: Card, turned?: Card) {
  if (turned !== undefined && isWild(card, turned))
    return ['pica-fumo', 'espadilha', 'copas', 'zap'][suitOf(card)] + ` (${RANKS[rankOf(card)]})`;
  return `${RANKS[rankOf(card)]} de ${SUITS[suitOf(card)]}`;
}

export function shuffled(): Card[] {
  const deck = Array.from({ length: 40 }, (_, i) => i);
  const random = crypto.getRandomValues(new Uint32Array(40));
  for (let i = 39; i > 0; i--) {
    const j = Math.floor((random[i] / 2 ** 32) * (i + 1));
    [deck[i], deck[j]] = [deck[j], deck[i]];
  }
  return deck;
}
