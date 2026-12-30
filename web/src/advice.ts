import { type Card, kindOf, nameOf } from './deck.ts';
import type { Offer } from './engine.ts';

export function labelOf(offer: Offer, asked: number, stake: number, hand: Card[], turned: Card) {
  const card = offer.card === null ? null : hand.find((c) => kindOf(c, turned) === offer.card);
  const next = asked ? asked + 3 : stake === 1 ? 3 : stake + 3;
  switch (offer.act) {
    case 'card':
      return `Jogar ${card === null || card === undefined ? 'a carta' : nameOf(card, turned)}`;
    case 'hide':
      return `Esconder ${card === null || card === undefined ? 'a carta' : nameOf(card, turned)}`;
    case 'show':
      return 'Mostrar a última carta';
    case 'accept':
      return 'Aceitar';
    case 'fold':
      return 'Correr';
    case 'raise':
      return { 3: 'Pedir truco', 6: 'Pedir seis', 9: 'Pedir nove', 12: 'Pedir doze' }[next]!;
  }
}

/** How the choice compares with what the solved strategy does with the same hand. */
export function verdict(offers: Offer[], chosen: number) {
  const share = offers[chosen].share;
  const best = Math.max(...offers.map((o) => o.share));
  if (share >= 0.95 * best) return { mark: 'good', text: 'A escolha mais comum da estratégia' };
  if (share >= 0.15) return { mark: 'good', text: 'A estratégia também faz isso' };
  if (share >= 0.03) return { mark: 'rare', text: 'A estratégia faz isso de vez em quando' };
  return { mark: 'bad', text: 'A estratégia quase nunca faz isso' };
}
export const percent = (x: number) => (x > 0 && x < 0.01 ? 'menos de 1%' : `${Math.round(x * 100)}%`);
