# Design notes

**Subject.** A card game of shouting and bluffing, against a cold computation. **Audience.** Brazilians who play truco, mostly on a
phone. **Primary job.** Play a hand, and see afterwards what the strategy would have done.

The look is a printed poster: flat inks on paper, shapes cut with a blade, numerals too large for the page, and specks where
the ink did not take.

## Tokens

| Name  | Hex       | Role                                                   |
| ----- | --------- | ------------------------------------------------------ |
| Paper | `#F6EAD0` | the page, and the shapes on the cards                  |
| Black | `#17120F` | spades and clubs, text, main actions, you              |
| Red   | `#E63A1C` | diamonds and hearts, your shout, raised stakes, shares |
| Blue  | `#1B3FD6` | wild cards, and Deep Truco                             |

**Type.** Dela Gothic One for numerals, ranks and shouts; Archivo for everything that is read.

## The deck

`src/CardFace.tsx` draws the 40 cards. The ground of the card is its colour, so a hand reads from across the room. Wild cards turn
blue, which no other card is. The faces are split in two, as people who bluff.

## Principles

- The shout is the memorable thing: it crosses the whole poster, then leaves the table as it was.
- The score, the stake and the hand are the picture. Nothing sits in a panel, except the review, which is a second sheet.
- The hand is always at the bottom, under the thumb, and may be cut by the edge of the screen.
- With reduced motion, the shout appears and goes without crossing.
