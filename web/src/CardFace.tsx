import { type Card, RANKS, isWild, nameOf, rankOf, suitOf } from './deck.ts';

const INK = { cream: '#f6ead0', black: '#17120f', red: '#e63a1c', blue: '#1b3fd6' };

// Each suit is cut with straight blades and one round punch, around 0,0 in a box of 100.
const SHAPES = [
  'M0 -50 L37 0 L0 50 L-37 0Z',
  'M0 -50 L45 6 A22.5 22.5 0 0 1 3 17 L19 50 L-19 50 L-3 17 A22.5 22.5 0 0 1 -45 6Z',
  'M0 50 L-45 -6 A22.5 22.5 0 0 1 0 -18 A22.5 22.5 0 0 1 45 -6Z',
  'M-15 -8 A23 23 0 1 1 15 -8 A22 22 0 1 1 4 23 L18 50 L-18 50 L-4 23 A22 22 0 1 1 -15 -8Z',
];
const Suit = ({
  suit,
  x,
  y,
  size,
  fill,
  turn = 0,
}: {
  suit: number;
  x: number;
  y: number;
  size: number;
  fill: string;
  turn?: number;
}) => <path d={SHAPES[suit]} fill={fill} transform={`translate(${x} ${y}) rotate(${turn}) scale(${size / 100})`} />;

/** Where the suits go on the plain cards: x, y, size. */
const PIPS: Record<string, [number, number, number][]> = {
  '2': [
    [66, 44, 54],
    [35, 103, 62],
  ],
  '3': [
    [73, 34, 40],
    [31, 82, 46],
    [70, 113, 46],
  ],
  '4': [
    [74, 31, 36],
    [26, 74, 38],
    [74, 78, 38],
    [46, 118, 38],
  ],
  '5': [
    [77, 28, 32],
    [25, 71, 34],
    [76, 74, 34],
    [27, 119, 34],
    [74, 120, 34],
  ],
  '6': [
    [78, 26, 28],
    [24, 66, 30],
    [76, 66, 30],
    [50, 93, 30],
    [24, 121, 30],
    [76, 121, 30],
  ],
  '7': [
    [80, 23, 25],
    [51, 49, 26],
    [21, 71, 27],
    [80, 72, 27],
    [51, 96, 27],
    [21, 121, 27],
    [80, 121, 27],
  ],
};

type Paint = { a: string; b: string; ground: string; suit: number };

const Jack = ({ a, b, ground, suit }: Paint) => (
  <>
    <path d="M14 144 L36 118 H76 L100 138 V144Z" fill={b} />
    <path d="M47 104 H69 V130 L58 142 L47 130Z" fill={a} />
    <path d="M34 60 H58 V122 C44 120 34 108 34 92Z" fill={a} />
    <path d="M58 60 H82 V88 L88 98 L81 101 C80 114 70 122 58 122Z" fill={b} />
    <path d="M26 62 C26 34 52 26 72 32 C90 37 94 50 90 62Z" fill={a} />
    <path d="M26 62 H90 V69 H26Z" fill={ground} />
    <Suit suit={suit} x={76} y={34} size={36} fill={b} turn={18} />
    <path d="M40 82 H53 A6.5 6.5 0 0 1 40 82Z" fill={ground} />
    <circle cx="70" cy="83" r="6" fill={a} />
    <circle cx="70" cy="83" r="2.6" fill={ground} />
    <path d="M48 106 H58 V111 H52Z" fill={ground} />
    <path d="M58 106 H70 L66 111 H58Z" fill={a} />
  </>
);
const Queen = ({ a, b, ground, suit }: Paint) => (
  <>
    <path d="M10 144 C14 124 36 118 56 118 C78 118 96 126 98 144Z" fill={a} />
    <path d="M22 118 C10 84 18 40 58 38 C96 40 104 84 94 118 H76 V70 H40 V118Z" fill={b} />
    <path d="M49 104 H67 V124 L58 134 L49 124Z" fill={ground} />
    <path d="M36 70 C44 70 54 66 58 58 V116 C44 114 36 100 36 86Z" fill={a} />
    <path d="M58 58 C62 66 72 70 80 70 V86 C80 100 72 114 58 116Z" fill={ground} />
    <path d="M41 84 C44 78 52 78 54 84 C51 88 44 88 41 84Z" fill={ground} />
    <path d="M62 84 C65 78 73 78 76 84 C73 88 65 88 62 84Z" fill={a} />
    <path d="M50 102 L55 99 L58 101 V108 C54 108 52 106 50 102Z" fill={b} />
    <path d="M66 102 L61 99 L58 101 V108 C62 108 64 106 66 102Z" fill={a} />
    <circle cx="27" cy="112" r="6" fill={a} />
    <circle cx="89" cy="112" r="6" fill={a} />
    <Suit suit={suit} x={80} y={40} size={40} fill={a} turn={14} />
  </>
);
const King = ({ a, b, ground, suit }: Paint) => (
  <g transform="translate(4 3)">
    <path d="M30 58 L30 32 L43 44 L57 18 L72 42 L90 26 L85 58Z" fill={a} />
    <Suit suit={suit} x={57} y={46} size={20} fill={b} />
    <path d="M30 63 H57 V108 H30Z" fill={a} />
    <path d="M57 63 H85 V108 H57Z" fill={b} />
    <path d="M37 76 H52 V81 H37Z" fill={ground} />
    <path d="M63 76 H78 V81 H63Z" fill={a} />
    <path d="M57 78 L65 98 H57Z" fill={a} />
    <path d="M57 78 L50 98 H57Z" fill={ground} />
    <path d="M22 100 H57 V144 H40Z" fill={b} />
    <path d="M57 100 H93 L74 144 H57Z" fill={a} />
    <path d="M44 108 H57 V113 H48Z" fill={a} />
    <path d="M57 108 H70 L66 113 H57Z" fill={ground} />
    <path d="M46 122 V144 M68 122 V144" stroke={ground} strokeWidth="3" />
  </g>
);

export function CardFace({ card, turned, className = '' }: { card: Card; turned?: Card; className?: string }) {
  const suit = suitOf(card);
  const rank = RANKS[rankOf(card)];
  const wild = turned !== undefined && isWild(card, turned);
  const ground = wild ? INK.blue : suit % 2 ? INK.black : INK.red;
  const a = INK.cream;
  const b = wild || suit % 2 === 0 ? INK.black : INK.red;
  const paint = { a, b, ground, suit };
  const clip = `card-${card}-${wild ? 'w' : 'p'}`;
  return (
    <svg viewBox="0 0 100 144" className={`card ${className}`} role="img" aria-label={nameOf(card, turned)}>
      <clipPath id={clip}>
        <rect width="100" height="144" rx="5" />
      </clipPath>
      <g clipPath={`url(#${clip})`}>
        <rect width="100" height="144" fill={ground} />
        {rank === 'A' ? (
          <>
            <Suit suit={suit} x={57} y={96} size={122} fill={a} />
            <Suit suit={suit} x={57} y={96} size={52} fill={b} />
          </>
        ) : rank === 'K' ? (
          <King {...paint} />
        ) : rank === 'Q' ? (
          <Queen {...paint} />
        ) : rank === 'J' ? (
          <Jack {...paint} />
        ) : (
          PIPS[rank].map(([x, y, size], i) => <Suit key={i} suit={suit} x={x} y={y} size={size} fill={i % 2 ? a : b} />)
        )}
        <text x="6" y="31" className="rank" fill={a}>
          {rank}
        </text>
        {'JQK'.includes(rank) && <Suit suit={suit} x={14} y={46} size={17} fill={a} />}
      </g>
    </svg>
  );
}

/** Discs cut by the edges, so that cards side by side join them. */
export const CardBack = ({
  className = '',
  label = 'Carta virada para baixo',
}: {
  className?: string;
  label?: string;
}) => (
  <svg viewBox="0 0 100 144" className={`card ${className}`} role="img" aria-label={label}>
    <clipPath id="card-back">
      <rect width="100" height="144" rx="5" />
    </clipPath>
    <g clipPath="url(#card-back)">
      <rect width="100" height="144" fill={INK.cream} />
      {[INK.black, INK.red, INK.cream].map((fill, ring) =>
        [
          [0, 0],
          [100, 0],
          [0, 97],
          [100, 97],
        ].map(([x, y]) => <circle key={`${ring}-${x}-${y}`} cx={x} cy={y} r={[49, 33, 16][ring]} fill={fill} />),
      )}
      <rect x="0.75" y="0.75" width="98.5" height="142.5" rx="4.5" fill="none" stroke={INK.black} strokeWidth="1.5" />
    </g>
  </svg>
);
