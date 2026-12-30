//! Reads the final strategy at any point of a hand.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Card(u8),
    Accept,
    Fold,
    Raise,
    Show,
}

/// A public point of the hand. `fin`: the last card of player `a` is on the table, and only bets are left.
#[derive(Clone, Copy, Debug)]
pub enum At {
    Node { c: usize, b: usize, off: usize },
    Fin { a: usize, b: usize, off: usize },
    End { stake: usize, winner: Option<usize>, a: usize },
}

/// What the player to move may do: action, weight in the final strategy, where it leads, and the player's next private state.
pub type Choice = (Act, f32, At, usize);

impl Game {
    pub fn start(&self) -> At {
        At::Node { c: 0, b: self.root(), off: 0 }
    }
    pub fn mover(&self, at: At) -> usize {
        match at {
            At::Node { c, b, .. } => {
                let (_, o, pend) = unbet(b);
                if pend { 1 - o } else { self.k.c[c].turn as usize }
            }
            At::Fin { a, b, .. } => {
                let (_, o, pend) = unbet(b);
                if pend { 1 - o } else { 1 - a }
            }
            At::End { .. } => 2,
        }
    }
    /// After the last card: with nothing to decide, the cards are shown.
    fn settle(&self, a: usize, b: usize, off: usize) -> At {
        let (s, _, pend) = unbet(b);
        if !pend && !self.may(b, 1 - a) { At::End { stake: s, winner: None, a } } else { At::Fin { a, b, off } }
    }
    /// `i`: private state of the player to move; in `Fin`, for the player without a card on the table, 1 if it wins and 0 if it loses.
    pub fn choices(&self, y: &[f32], at: At, i: usize) -> Vec<Choice> {
        let mut v = vec![];
        match at {
            At::Node { c, b, off } => {
                let n = &self.k.c[c];
                let (s, o, pend) = unbet(b);
                let p = self.mover(at);
                let l = &self.k.lists[n.l[p] as usize];
                let len = l.hand.len();
                if pend {
                    let re = self.again(b, p);
                    let nb = bet(s + 1, o, false);
                    let next = off + len * (2 + re as usize);
                    v.push((Act::Accept, y[off + i], At::Node { c, b: nb, off: next }, i));
                    v.push((Act::Fold, y[off + len + i], At::End { stake: s, winner: Some(o), a: 9 }, i));
                    if re {
                        v.push((
                            Act::Raise,
                            y[off + 2 * len + i],
                            At::Node { c, b: bet(s + 1, p, true), off: next + self.size[c][nb] as usize },
                            i,
                        ))
                    }
                } else {
                    let np = if n.hide { l.pairs.len() } else { l.up };
                    let raise = self.may(b, p);
                    let mut next = off + np + if raise { len } else { 0 };
                    for bl in &l.blocks {
                        let (m, a, z) = (bl.0, bl.1 as usize, bl.2 as usize);
                        if a >= np {
                            break;
                        }
                        if n.last {
                            let ev = self.fin[p][b] as usize;
                            for j in a..a + z {
                                if l.pairs[j] as usize == i {
                                    v.push((Act::Card(m), y[off + j], self.settle(p, b, next + j * ev), 0))
                                }
                            }
                            continue;
                        }
                        let kid = n.kids[m as usize];
                        for j in a..a + z {
                            if l.pairs[j] as usize == i {
                                v.push((
                                    Act::Card(m),
                                    y[off + j],
                                    if kid & END > 0 {
                                        At::End { stake: s, winner: Some((kid & 1) as usize), a: 9 }
                                    } else {
                                        At::Node { c: kid as usize, b, off: next }
                                    },
                                    j - a,
                                ))
                            }
                        }
                        if kid & END == 0 {
                            next += self.size[kid as usize][b] as usize
                        }
                    }
                    if n.last {
                        next += np * self.fin[p][b] as usize
                    }
                    if raise {
                        v.push((Act::Raise, y[off + np + i], At::Node { c, b: bet(s, p, true), off: next }, i))
                    }
                }
            }
            At::Fin { a, b, off } => {
                let (s, o, pend) = unbet(b);
                if !pend {
                    v.push((Act::Show, y[off + i], At::End { stake: s, winner: None, a }, i));
                    v.push((Act::Raise, y[off + 2 + i], At::Fin { a, b: bet(s, 1 - a, true), off: off + 4 }, i))
                } else {
                    let p = 1 - o;
                    let re = self.again(b, p);
                    let na = 2 + re as usize;
                    let (w, t) = if p == a { (1, 0) } else { (2, i) };
                    let nb = bet(s + 1, o, false);
                    let next = off + na * w;
                    v.push((Act::Accept, y[off + t], self.settle(a, nb, next), i));
                    v.push((Act::Fold, y[off + w + t], At::End { stake: s, winner: Some(o), a: 9 }, i));
                    if re {
                        v.push((
                            Act::Raise,
                            y[off + 2 * w + t],
                            At::Fin { a, b: bet(s + 1, p, true), off: next + self.fin[a][nb] as usize },
                            i,
                        ))
                    }
                }
            }
            At::End { .. } => {}
        }
        let sum: f32 = v.iter().map(|x| x.1.max(0.)).sum();
        let n = v.len() as f32;
        for x in &mut v {
            x.1 = if sum > 0. { x.1.max(0.) / sum } else { 1. / n }
        }
        v
    }
}

/// Random numbers (SplitMix64), the same on every machine.
pub struct Rng(pub u64);
impl Rng {
    /// The next 64 random bits.
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    /// A number from 0 to 1.
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
}
