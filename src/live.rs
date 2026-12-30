//! One hand at a time, light enough for a browser: the first round comes from a file, the rest is solved on the spot.
use super::play::{Act, At, Choice, Rng};
use super::*;

/// How much a person is believed to do something the strategy never does.
const DOUBT: f32 = 0.02;

pub struct Live {
    game: Game,
    at: At,
    state: [usize; 2],
    /// Where each decision of the first round is in `first`.
    index: HashMap<(usize, usize), usize>,
    first: Vec<u8>,
    /// How likely each private state is, given what was done.
    reach: [Vec<f32>; 2],
    /// The strategy of the later rounds.
    y: Vec<f32>,
    /// Who wins the last cards, once one is on the table.
    ahead: Option<usize>,
    person: usize,
    rng: Rng,
    /// Kinds of the cards each side still holds.
    pub held: [Vec<u8>; 2],
    /// Passes used to solve the later rounds, and what a side could still gain there (scale of the match, -1 to +1).
    pub passes: usize,
    pub slack: f32,
}

/// One option of whoever moves, with the card it uses (also when it goes face down) and how often the strategy does it.
pub struct Offer {
    pub act: Act,
    pub card: Option<u8>,
    pub share: f32,
}

impl Live {
    /// `hands`: kinds of the cards of the dealer and of the other. `first`: the file of this score and turned card.
    /// `person`: whose moves may surprise (2: nobody).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cards: Arc<Cards>,
        table: &Table,
        a: usize,
        b: usize,
        first: Vec<u8>,
        hands: [[u8; 3]; 2],
        person: usize,
        seed: u64,
    ) -> Option<Self> {
        let (tp, side) = shape(a, b);
        let game = Game::new(cards, table.win(a, b, 9), tp, side);
        let mut state = [0; 2];
        for (s, h) in state.iter_mut().zip(hands) {
            let mut h = h;
            h.sort();
            *s = game.k.hands.iter().position(|x| *x == h)?;
        }
        let mut index = HashMap::new();
        let mut size = 0;
        for (c, b, _) in first_round_nodes(&game) {
            index.insert((c, b), size);
            size += game.own(c, b).1;
        }
        if size != first.len() {
            return None;
        }
        let ones = vec![1.; game.k.nh];
        let at = game.start();
        let held = hands.map(|h| h.to_vec());
        Some(Self {
            game,
            at,
            state,
            index,
            first,
            reach: [ones.clone(), ones],
            y: vec![],
            ahead: None,
            person,
            rng: Rng(seed),
            held,
            passes: 0,
            slack: 0.,
        })
    }

    /// Whose turn it is; 2 when the hand is over.
    pub fn mover(&self) -> usize {
        self.game.mover(self.at)
    }

    /// The points being played for, and those asked for (0: nothing asked).
    pub fn stake(&self) -> (i32, i32) {
        let b = match self.at {
            At::Node { b, .. } | At::Fin { b, .. } => b,
            At::End { stake, .. } => return (STAKES[stake], 0),
        };
        let (s, _, pend) = unbet(b);
        (STAKES[s], if pend { STAKES[s + 1] } else { 0 })
    }

    /// Who won, how many points, and whether the last cards were shown.
    pub fn result(&self) -> Option<(usize, i32, bool)> {
        let At::End { stake, winner, .. } = self.at else { return None };
        Some((winner.or(self.ahead)?, STAKES[stake], winner.is_none()))
    }

    /// The weights of a decision of the first round, if this is one.
    fn opening(&self) -> Option<(usize, usize, Vec<f32>)> {
        let At::Node { c, b, .. } = self.at else { return None };
        let from = *self.index.get(&(c, b))?;
        Some((c, b, self.first[from..from + self.game.own(c, b).1].iter().map(|&x| x as f32).collect()))
    }

    fn choices(&self) -> Vec<Choice> {
        let i = self.state.get(self.mover()).copied().unwrap_or(0);
        match self.opening() {
            Some((c, b, y)) => self.game.choices(&y, At::Node { c, b, off: 0 }, i),
            None => self.game.choices(&self.y, self.at, i),
        }
    }

    /// The card a choice takes from the hand.
    fn card(&self, c: &Choice) -> Option<u8> {
        let Act::Card(m) = c.0 else { return None };
        if m as usize != HIDE {
            return Some(m);
        }
        let (At::Node { c: from, .. }, p) = (self.at, self.mover()) else { return None };
        let k = &self.game.k;
        let l = &k.lists[k.c[from].l[p] as usize];
        let have = &l.rest[self.state[p]][..l.n];
        let left = &k.lists[l.blocks.iter().find(|b| b.0 as usize == HIDE)?.3 as usize].rest[c.3];
        // Two cards at most: the one that is not left.
        have.iter().copied().find(|x| *x != left[0]).or(Some(have[0]))
    }

    /// What whoever moves can do with the cards held, and how often the strategy does it.
    pub fn offers(&self) -> Vec<Offer> {
        self.choices().iter().map(|c| Offer { act: c.0, card: self.card(c), share: c.1 }).collect()
    }

    /// A choice drawn as the strategy says.
    pub fn draw(&mut self) -> usize {
        let v = self.choices();
        let mut u = self.rng.unit();
        for (i, x) in v.iter().enumerate() {
            if u < x.1 {
                return i;
            }
            u -= x.1;
        }
        (0..v.len()).rev().find(|&i| v[i].1 > 0.).unwrap_or(0)
    }

    /// Makes the choice number `i` of `offers`.
    pub fn act(&mut self, i: usize) {
        let p = self.mover();
        let choice = self.choices()[i];
        let (act, _, next, state) = choice;
        if let Some(card) = self.card(&choice)
            && let Some(at) = self.held[p].iter().position(|&x| x == card)
        {
            self.held[p].remove(at);
        }
        let opening = self.opening();
        if let Some((c, b, y)) = &opening {
            self.learn_from(*c, *b, y, act, p);
        }
        if let (At::Node { c, .. }, Act::Card(m)) = (self.at, act)
            && self.game.k.c[c].last
        {
            let (tie, y) = (self.game.k.c[c].tie as usize, self.held[1 - p][0]);
            let other = y > m || y == m && tie != p;
            self.ahead = Some(if other { 1 - p } else { p });
            self.state[1 - p] = other as usize;
        }
        self.state[p] = state;
        self.at = next;
        if let (true, At::Node { c, b, .. }) = (opening.is_some(), next)
            && !self.index.contains_key(&(c, b))
        {
            self.at = At::Node { c, b, off: 0 };
            self.solve(c, b);
        }
    }

    /// Narrows down what `p` may hold after a choice of the first round.
    fn learn_from(&mut self, c: usize, b: usize, y: &[f32], act: Act, p: usize) {
        let g = &self.game;
        let l = &g.k.lists[g.k.c[c].l[p] as usize];
        let len = l.hand.len();
        let (np, nv) = g.own(c, b);
        let mut s = g.spread(y, c, b);
        if p == self.person {
            s.iter_mut().for_each(|x| *x = *x * (1. - DOUBT) + DOUBT / 4.);
        }
        let r = &self.reach[p];
        let times = |from: usize| (0..len).map(|i| r[i] * s[from + i]).collect();
        self.reach[p] = match act {
            Act::Card(m) => {
                let bl = l.blocks.iter().find(|x| x.0 == m).expect("a card of the hand");
                (bl.1 as usize..(bl.1 + bl.2) as usize).map(|j| r[l.pairs[j] as usize] * s[j]).collect()
            }
            Act::Accept => times(0),
            Act::Raise => times(nv - len),
            _ => return,
        };
        debug_assert!(np <= nv);
    }

    fn solve(&mut self, c: usize, b: usize) {
        let g = &self.game;
        let size = g.size[c][b] as usize;
        let (mut x, mut y, mut mem) = (vec![0f32; size], vec![0f32; size], vec![0f32; 1 << 20]);
        let r = [&self.reach[0][..], &self.reach[1][..]];
        let mut run = |me: usize, best: bool, t: f32, x: &mut [f32], y: &mut [f32]| -> f32 {
            let pos = t.powf(1.5);
            let mut v = vec![0f32; r[me].len()];
            Walk { g, me, best, pos: pos / (pos + 1.), neg: 0., gam: (t / (t + 1.)).powi(4) }.walk(c, b, (x, y), r, &mut v, &mut mem);
            v.iter().zip(r[me]).map(|(v, r)| v * r).sum()
        };
        let mut all = vec![0f32; r[0].len()];
        Walk { g, me: 0, best: false, pos: 0., neg: 0., gam: 0. }.weigh(g.k.odds(&g.k.c[c]), 0, r[1], 1., &mut all);
        let weight: f32 = all.iter().zip(r[0]).map(|(v, r)| v * r).sum();
        for i in 1..=600 {
            for me in 0..2 {
                run(me, false, i as f32, &mut x, &mut y);
            }
            if i % 20 == 0 {
                self.passes = i;
                self.slack = (run(0, true, i as f32, &mut x, &mut y) + run(1, true, i as f32, &mut x, &mut y)) / 2. / weight.max(1e-12);
                if self.slack < 0.001 {
                    break;
                }
            }
        }
        self.y = y;
    }
}
