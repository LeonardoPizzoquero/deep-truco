//! Plays the final strategy card by card, under rules written apart from the solver.
use super::play::{Act, At, Rng};
use super::*;

/// The rules, on real cards 0..40 (rank * 4 + suit), knowing nothing of the solver. Ranks: 4 5 6 7 Q J K A 2 3. Suits from weak to strong.
pub struct Table40 {
    turned: u8,
    pub hands: [Vec<u8>; 2],
    round: Vec<[Option<i32>; 2]>,
    lead: usize,
    worth: i32,
    asked: Option<(usize, i32)>,
    last_raiser: Option<usize>,
    pub over: Option<(usize, i32)>,
}
impl Table40 {
    fn new(turned: u8, hands: [Vec<u8>; 2], worth: i32, asked: Option<(usize, i32)>) -> Self {
        Self { turned, hands, round: vec![[None; 2]], lead: 1, worth, asked, last_raiser: None, over: None }
    }
    fn strength(&self, card: u8) -> i32 {
        let wild = (self.turned / 4 + 1) % 10;
        if card / 4 == wild { 100 + (card % 4) as i32 } else { (card / 4) as i32 }
    }
    fn turn(&self) -> usize {
        if let Some((who, _)) = self.asked {
            return 1 - who;
        }
        let r = self.round.last().unwrap();
        if r[self.lead].is_none() { self.lead } else { 1 - self.lead }
    }
    fn winner(r: &[Option<i32>; 2]) -> Option<usize> {
        match r[0].unwrap().cmp(&r[1].unwrap()) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            _ => None,
        }
    }
    /// `card`: None plays it face down.
    fn play(&mut self, who: usize, card: u8, hidden: bool) {
        assert!(self.over.is_none() && self.asked.is_none() && self.turn() == who);
        let at = self.hands[who].iter().position(|&c| c == card).expect("card in hand");
        self.hands[who].remove(at);
        assert!(!hidden || self.round.len() > 1);
        let s = if hidden { -1 } else { self.strength(card) };
        let r = self.round.last_mut().unwrap();
        r[who] = Some(s);
        if r[1 - who].is_none() {
            return;
        }
        let w: Vec<Option<usize>> = self.round.iter().map(Self::winner).collect();
        let done = match w[..] {
            [_] => None,
            [None, Some(x)] => Some(x),
            [Some(x), None] => Some(x),
            [Some(x), Some(y)] if x == y => Some(x),
            [_, _] => None,
            [first, _, third] => Some(third.or(first).unwrap_or(1)),
            _ => unreachable!(),
        };
        if let Some(x) = done {
            self.over = Some((x, self.worth));
            return;
        }
        if let Some(x) = w.last().unwrap() {
            self.lead = *x
        }
        self.round.push([None; 2]);
    }
    fn raise(&mut self, who: usize) {
        assert!(self.turn() == who && self.last_raiser != Some(who));
        if let Some((_, to)) = self.asked {
            self.worth = to
        }
        let to = if self.worth == 1 { 3 } else { self.worth + 3 };
        assert!(to <= 12);
        self.asked = Some((who, to));
        self.last_raiser = Some(who)
    }
    fn accept(&mut self, who: usize) {
        let (by, to) = self.asked.take().unwrap();
        assert!(by != who);
        self.worth = to
    }
    fn fold(&mut self, who: usize) {
        let (by, _) = self.asked.unwrap();
        assert!(by != who);
        self.over = Some((by, self.worth))
    }
}

/// What was done, counted by hand and situation. Key: hand, round, stake, first round (0 lost, 1 won, 2 tied, 3 not over), has to answer,
/// is first to play. Counts: card, hidden card, raise, accept, fold.
pub type Log = HashMap<[u16; 6], [u32; 5]>;
/// Plays `n` hands at a score with both sides following `y`. Gives the mean worth for the dealer and its standard error.
pub fn simulate(g: &Game, y: &[f32], n: usize, seed: u64, log: bool) -> (f64, f64, Log) {
    let k = &*g.k;
    let index: HashMap<[u8; 3], usize> = k.hands.iter().enumerate().map(|(i, h)| (*h, i)).collect();
    let blocked = (0..9).find(|&c| k.cap[c] == 3).unwrap();
    let parts: Vec<(f64, f64, Log)> = (0..64u64)
        .into_par_iter()
        .map(|part| {
            let mut rng = Rng(seed ^ (part + 1).wrapping_mul(0xD1342543DE82EF95));
            let (mut sum, mut sq) = (0f64, 0f64);
            let mut seen = Log::new();
            for _ in 0..n / 64 {
                // a turned card of this class: the plain ranks in order, skipping the wild one
                let turned = loop {
                    let t = (rng.bits() % 40) as u8;
                    let (r, wild) = (t / 4, (t / 4 + 1) % 10);
                    if (r - (wild < r) as u8) as usize == blocked {
                        break t;
                    }
                };
                let wild = (turned / 4 + 1) % 10;
                let mut deck: Vec<u8> = (0..40).filter(|&c| c != turned).collect();
                for i in 0..6 {
                    let j = i + (rng.bits() % (39 - i) as u64) as usize;
                    deck.swap(i, j)
                }
                let kind = |c: u8| if c / 4 == wild { 9 + c % 4 } else { c / 4 - (wild < c / 4) as u8 };
                let hands = [deck[..3].to_vec(), deck[3..6].to_vec()];
                let key = |h: &[u8]| {
                    let mut x = [kind(h[0]), kind(h[1]), kind(h[2])];
                    x.sort();
                    index[&x]
                };
                let mut state = [key(&hands[0]), key(&hands[1])];
                let dealt = state;
                let forced = g.first != 9;
                let mut t = Table40::new(turned, hands, 1, if forced { Some((1 - g.first, 3)) } else { None });
                let mut at = g.start();
                let (who, worth) = loop {
                    if let At::End { stake, winner, a } = at {
                        let (w, s) = t.over.unwrap_or_else(|| {
                            let r = 1 - a;
                            let c = t.hands[r][0];
                            t.play(r, c, false);
                            t.over.unwrap()
                        });
                        if let Some(x) = winner {
                            assert_eq!(x, w)
                        }
                        assert_eq!(STAKES[stake], s);
                        break (w, stake);
                    }
                    let p = g.mover(at);
                    assert_eq!(p, t.turn());
                    if let At::Fin { a, .. } = at
                        && p != a
                    {
                        let c = t.hands[p][0];
                        let mine = t.strength(c);
                        let his = t.round.last().unwrap()[a].unwrap();
                        let first = Table40::winner(&t.round[0]).unwrap_or(1);
                        state[p] = (mine > his || mine == his && first == p) as usize
                    }
                    let v = g.choices(y, at, state[p]);
                    let mut u = rng.unit();
                    let mut pick = v.len() - 1;
                    for (i, x) in v.iter().enumerate() {
                        if u < x.1 {
                            pick = i;
                            break;
                        }
                        u -= x.1
                    }
                    while v[pick].1 == 0. {
                        pick = (pick + v.len() - 1) % v.len()
                    }
                    let (act, _, next, st) = v[pick];
                    if log {
                        let first = if t.round.len() > 1 {
                            match Table40::winner(&t.round[0]) {
                                Some(w) => (w == p) as u16,
                                None => 2,
                            }
                        } else {
                            3
                        };
                        let opens = t.round.last().unwrap()[1 - p].is_none();
                        let what = match act {
                            Act::Card(m) if m as usize == HIDE => 1,
                            Act::Card(_) | Act::Show => 0,
                            Act::Raise => 2,
                            Act::Accept => 3,
                            Act::Fold => 4,
                        };
                        seen.entry([
                            dealt[p] as u16,
                            t.round.len() as u16,
                            t.worth as u16,
                            first,
                            t.asked.is_some() as u16,
                            opens as u16,
                        ])
                        .or_default()[what] += 1
                    }
                    match act {
                        Act::Card(m) => {
                            let hidden = m as usize == HIDE;
                            let c = if hidden {
                                let l = &k.lists[k.c[if let At::Node { c, .. } = at { c } else { unreachable!() }].l[p] as usize];
                                let have = &l.rest[state[p]][..l.n];
                                let l2 = match next {
                                    At::Node { c, .. } => Some(k.c[c].l[p] as usize),
                                    _ => None,
                                };
                                let gone = l2
                                    .map(|x| {
                                        let mut left = have.to_vec();
                                        for q in &k.lists[x].rest[st][..k.lists[x].n] {
                                            let i = left.iter().position(|a| a == q).unwrap();
                                            left.remove(i);
                                        }
                                        left[0]
                                    })
                                    .unwrap_or(have[0]);
                                *t.hands[p].iter().find(|&&c| kind(c) == gone).unwrap()
                            } else {
                                *t.hands[p].iter().find(|&&c| kind(c) == m).unwrap()
                            };
                            t.play(p, c, hidden);
                            state[p] = st
                        }
                        Act::Accept => t.accept(p),
                        Act::Fold => t.fold(p),
                        Act::Raise => t.raise(p),
                        Act::Show => {}
                    }
                    at = next;
                };
                let u = g.win[worth][who] as f64;
                sum += u;
                sq += u * u;
            }
            (sum, sq, seen)
        })
        .collect();
    let m = (n / 64 * 64) as f64;
    let (s, q) = parts.iter().fold((0., 0.), |a, x| (a.0 + x.0, a.1 + x.1));
    let mean = s / m;
    (mean, ((q / m - mean * mean) / m).sqrt(), {
        let mut all = Log::new();
        for (_, _, l) in parts {
            for (k, v) in l {
                let e = all.entry(k).or_default();
                for i in 0..5 {
                    e[i] += v[i]
                }
            }
        }
        all
    })
}
