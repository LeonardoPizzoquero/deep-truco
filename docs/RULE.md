# Truco: what counts as solved (29 Dec 2026, 21h, before the full run ended)
Game: two players, ruleset truco-2p-v1 (baixada-cards/truco-spec, MIT): 12 points, turned card, 1-3-6-9-12, mão de onze, cards face down from the second round.
Claim "solved" only if, for all 144 scores and every turned card:
1. nobody can gain more than 0.001 in one hand (scale -1 to +1) against the final strategy;
2. chained over the whole match, the bound from the first hand (0 x 0) is below 0.01 = half a percentage point of winning. Print the number, whatever it is;
3. values agree with the published ones of baixada-cards within 0.001 (11x11, 11x10 ... 11x0, 10x10);
4. a second program, written apart and without the shortcuts (v1, public tree without merging), gives the same value on at least one score with 1-3-6 raises, inside both intervals;
5. the strategy, played card by card in a plain simulator of the rules, gets the computed value within the error of the draw.
Say always: near-perfect ("close to equilibrium"), two players only, no signals, this ruleset.
Questions to answer afterwards: how often to call truco with nothing; which hands to accept, fold, raise to six; which hands to play at eleven; worth of being dealer; when to show the second-best card first; when to hide a card.
