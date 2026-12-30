//! Bets, and where each decision lives in memory.
use super::*;

/// Betting: stake index, owner of the last raise (2: nobody), raise waiting for an answer.
#[inline]
pub fn bet(stake: usize, owner: usize, pend: bool) -> usize {
    stake * 6 + owner * 2 + pend as usize
}
#[inline]
pub fn unbet(b: usize) -> (usize, usize, bool) {
    (b / 6, b % 6 / 2, b & 1 == 1)
}
pub struct Game {
    pub k: Arc<Cards>,
    pub win: [[f32; 2]; 5],
    pub top: [usize; 2],
    pub size: Vec<[u32; NB]>,
    pub fin: [[u32; NB]; 2],
    pub first: usize,
}
impl Game {
    /// `win[stake][winner]`: worth for player 0. `top[p]`: stake above which player p gains nothing by raising.
    pub fn new(k: Arc<Cards>, win: [[f32; 2]; 5], top: [usize; 2], first: usize) -> Self {
        let size = vec![[0; NB]; k.c.len()];
        let mut g = Self { k, win, top, size, fin: [[0; NB]; 2], first };
        for a in 0..2 {
            for s in (0..5).rev() {
                for o in 0..3 {
                    for p in [true, false] {
                        if o == 2 && p {
                            continue;
                        }
                        let b = bet(s, o, p);
                        g.fin[a][b] = g.fin_size(a, b)
                    }
                }
            }
        }
        for c in (0..g.k.c.len()).rev() {
            for s in (0..5).rev() {
                for o in 0..3 {
                    for p in [false, true] {
                        if o == 2 && p {
                            continue;
                        }
                        g.size[c][bet(s, o, p)] = 0
                    }
                }
            }
            for s in (0..5).rev() {
                for o in 0..3 {
                    let b = bet(s, o, false);
                    g.size[c][b] = g.node_size(c, b, 0)
                }
            }
            for s in (0..5).rev() {
                for o in 0..2 {
                    let b = bet(s, o, true);
                    g.size[c][b] = g.node_size(c, b, 0)
                }
            }
        }
        g
    }
    pub fn may(&self, b: usize, p: usize) -> bool {
        let (s, o, _) = unbet(b);
        o != p && s < self.top[p]
    }
    pub fn again(&self, b: usize, p: usize) -> bool {
        unbet(b).0 + 1 < self.top[p]
    }
    pub fn live(&self, b: usize) -> bool {
        let (s, _, p) = unbet(b);
        s <= self.top[0].max(self.top[1]).max(1) && (!p || s < 4)
    }
    pub fn node_size(&self, c: usize, b: usize, _: usize) -> u32 {
        if !self.live(b) {
            return 0;
        }
        let n = &self.k.c[c];
        let (s, o, pend) = unbet(b);
        if pend {
            let p = 1 - o;
            let len = self.k.lists[n.l[p] as usize].hand.len() as u32;
            let mut z = len * 2 + self.size_of(c, bet(s + 1, o, false));
            if self.again(b, p) {
                z += len + self.size_of(c, bet(s + 1, p, true))
            }
            return z;
        }
        let p = n.turn as usize;
        let l = &self.k.lists[n.l[p] as usize];
        let mut z = if n.hide { l.pairs.len() } else { l.up } as u32;
        if n.last {
            z += l.up as u32 * self.fin[p][b]
        } else {
            for bl in &l.blocks {
                let q = n.kids[bl.0 as usize];
                if q & END == 0 {
                    z += self.size[q as usize][b]
                }
            }
        }
        if self.may(b, p) {
            z += l.hand.len() as u32 + self.size_of(c, bet(s, p, true))
        }
        z
    }
    pub fn size_of(&self, c: usize, b: usize) -> u32 {
        if self.size[c][b] > 0 { self.size[c][b] } else { self.node_size(c, b, 0) }
    }
    /// Third round, player a's card is on the table; the other one (1 - a) holds a card that wins or loses. Values: 2 for each choice of 1 - a, 1 for a.
    pub fn fin_size(&self, a: usize, b: usize) -> u32 {
        if !self.live(b) {
            return 0;
        }
        let (s, o, pend) = unbet(b);
        let r = 1 - a;
        if pend {
            let p = 1 - o;
            let n = if p == a { 1 } else { 2 };
            let mut z = 2 * n + self.fin_size(a, bet(s + 1, o, false));
            if self.again(b, p) {
                z += n + self.fin_size(a, bet(s + 1, p, true))
            }
            z
        } else if self.may(b, r) {
            4 + self.fin_size(a, bet(s, r, true))
        } else {
            0
        }
    }
    pub fn root(&self) -> usize {
        if self.first == 9 { bet(0, 2, false) } else { bet(0, 1 - self.first, true) }
    }
    pub fn values(&self) -> usize {
        self.size_of(0, self.root()) as usize
    }
}
