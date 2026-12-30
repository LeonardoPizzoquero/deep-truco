//! What each side may hold, and every state the cards can be in.
use super::*;

pub fn choose(n: i32, k: i32) -> f64 {
    if k > n || n < 0 {
        return 0.;
    }
    (0..k).map(|i| (n - i) as f64 / (i + 1) as f64).product()
}
/// What a player may hold: hand, cards left. Moves are blocks of (state) pairs; the k-th pair of a block is the k-th state of the child list.
#[derive(Clone, Default)]
pub struct List {
    pub hand: Vec<u16>,
    pub rest: Vec<[u8; 3]>,
    pub n: usize,
    pub blocks: Vec<(u8, u32, u32, u32)>,
    pub pairs: Vec<u16>,
    pub up: usize,
    pub acts: [Vec<f32>; 2],
} // block: move, start, len, child list. up: pairs without hiding. acts: moves of each state without / with hiding
#[derive(Clone)]
pub struct C {
    pub l: [u32; 2],
    pub turn: u8,
    pub hide: bool,
    pub last: bool,
    pub tie: u8,
    pub kids: [u32; 14],
    f: std::sync::OnceLock<Fit>,
} // kids: next state, or END | winner. last: leads the third round
/// `weight(i, j) = a[i] b[j]` + the few exceptions, where both may hold the same kind of card. i: player 0, j: player 1
#[derive(Clone, Default)]
pub struct Fit {
    pub a: Vec<f32>,
    pub b: Vec<f32>,
    pub odd: Vec<(u16, u16, f32)>,
}
pub struct Cards {
    pub cap: Vec<i32>,
    pub hands: Vec<[u8; 3]>,
    pub nh: usize,
    pub lists: Vec<List>,
    pub c: Vec<C>,
}
impl Cards {
    pub fn new(blocked: usize) -> Self {
        let cap: Vec<i32> = (0..K)
            .map(|c| {
                if c > 8 {
                    1
                } else if c == blocked {
                    3
                } else {
                    4
                }
            })
            .collect();
        let mut hands = vec![];
        for a in 0..K {
            for b in a..K {
                for c in b..K {
                    let mut n = [0; K];
                    for x in [a, b, c] {
                        n[x] += 1
                    }
                    if (0..K).all(|i| n[i] <= cap[i]) {
                        hands.push([a as u8, b as u8, c as u8])
                    }
                }
            }
        }
        let nh = hands.len();
        let mut lists = vec![List { hand: (0..nh as u16).collect(), rest: hands.clone(), n: 3, ..Default::default() }];
        let mut at = 0;
        while at < lists.len() {
            let l = lists[at].clone();
            let mut blocks = vec![];
            let mut pairs = vec![];
            let mut up = 0;
            let mut acts = [vec![0f32; l.hand.len()], vec![0f32; l.hand.len()]];
            if l.n > 0 {
                for m in 0..14 {
                    if m == HIDE {
                        up = pairs.len();
                        if l.n != 2 {
                            break;
                        }
                    }
                    let mut c = List { n: l.n - 1, ..Default::default() };
                    let start = pairs.len();
                    for i in 0..l.hand.len() {
                        let r = &l.rest[i][..l.n];
                        for k in 0..l.n {
                            if k > 0 && r[k] == r[k - 1] {
                                continue;
                            }
                            if m == HIDE || r[k] as usize == m {
                                let mut q = [0u8; 3];
                                let mut z = 0;
                                for (y, &x) in r.iter().enumerate() {
                                    if y != k {
                                        q[z] = x;
                                        z += 1
                                    }
                                }
                                pairs.push(i as u16);
                                acts[1][i] += 1.;
                                if m < HIDE {
                                    acts[0][i] += 1.
                                }
                                c.hand.push(l.hand[i]);
                                c.rest.push(q)
                            }
                        }
                    }
                    if pairs.len() > start {
                        blocks.push((m as u8, start as u32, (pairs.len() - start) as u32, lists.len() as u32));
                        lists.push(c)
                    }
                }
                if up == 0 {
                    up = pairs.len()
                }
            }
            let o = &mut lists[at];
            o.blocks = blocks;
            o.pairs = pairs;
            o.up = up;
            o.acts = acts;
            at += 1
        }
        let mut s = Self { cap, hands, nh, lists, c: vec![] };
        let mut memo = HashMap::new();
        s.build([0, 0], 1, None, [2, 2], 0, &mut memo);
        s
    }
    /// How likely each pair of hands is in a state. Worked out the first time it is asked for.
    pub fn odds<'a>(&self, n: &'a C) -> &'a Fit {
        n.f.get_or_init(|| self.fit(n.l))
    }
    /// Works out all of them at once.
    #[cfg(feature = "parallel")]
    pub fn fitted(self) -> Self {
        self.c.par_iter().for_each(|c| {
            self.odds(c);
        });
        self
    }
    fn fit(&self, l: [u32; 2]) -> Fit {
        let cnt = |x: usize| {
            let mut a = [0i32; K];
            for &q in &self.hands[x] {
                a[q as usize] += 1
            }
            a
        };
        let h = |p: usize| -> Vec<[i32; K]> { self.lists[l[p] as usize].hand.iter().map(|&x| cnt(x as usize)).collect() };
        let (ha, hb) = (h(0), h(1));
        let low = |h: &Vec<[i32; K]>| {
            let mut m = h[0];
            for x in h {
                for c in 0..K {
                    m[c] = m[c].min(x[c])
                }
            }
            m
        };
        let (la, lb) = (low(&ha), low(&hb));
        let t = |a: &[i32; K], b: &[i32; K]| (0..K).map(|c| choose(self.cap[c], a[c]) * choose(self.cap[c] - a[c], b[c])).product::<f64>();
        let w0 = t(&la, &lb);
        let total = choose(39, 3) * choose(36, 3);
        if w0 == 0. {
            return Fit { a: vec![0.; ha.len()], b: vec![0.; hb.len()], odd: vec![] };
        }
        let a: Vec<f64> = ha.iter().map(|x| t(x, &lb) / total).collect();
        let b: Vec<f64> = hb.iter().map(|x| t(&la, x) / w0).collect();
        let mut odd = vec![];
        for i in 0..a.len() {
            for j in 0..b.len() {
                let d = t(&ha[i], &hb[j]) / total - a[i] * b[j];
                if d.abs() > 1e-15 {
                    odd.push((i as u16, j as u16, d as f32))
                }
            }
        }
        Fit { a: a.iter().map(|&x| x as f32).collect(), b: b.iter().map(|&x| x as f32).collect(), odd }
    }
    /// Depth first; a state gets its number before its children, so children always come later.
    pub fn build(
        &mut self,
        l: [u32; 2],
        turn: u8,
        table: Option<u8>,
        res: [u8; 2],
        done: usize,
        memo: &mut HashMap<([u32; 2], u8, Option<u8>, [u8; 2], usize), u32>,
    ) -> u32 {
        let key = (l, turn, table, res, done);
        if let Some(&x) = memo.get(&key) {
            return x;
        }
        let id = self.c.len() as u32;
        memo.insert(key, id);
        let last = done == 2;
        let tie = if res[0] < 2 { res[0] } else { 1 };
        self.c.push(C { l, turn, hide: done == 1 && table.is_none(), last, tie, kids: [END; 14], f: Default::default() });
        if last {
            return id;
        }
        for (m, _, _, child) in self.lists[l[turn as usize] as usize].blocks.clone() {
            if m as usize == HIDE && !self.c[id as usize].hide {
                continue;
            }
            let mut k = l;
            k[turn as usize] = child;
            let next = match table {
                None => self.build(k, 1 - turn, Some(m), res, done, memo),
                Some(t) => {
                    let v = |x: u8| if x as usize == HIDE { -1 } else { x as i32 };
                    let r = if v(m) > v(t) {
                        turn
                    } else if v(m) < v(t) {
                        1 - turn
                    } else {
                        2
                    };
                    let end = if done == 0 {
                        None
                    } else if r < 2 && (res[0] == r || res[0] == 2) {
                        Some(r)
                    } else if r == 2 && res[0] < 2 {
                        Some(res[0])
                    } else {
                        None
                    };
                    match end {
                        Some(w) => END | w as u32,
                        None => {
                            let mut q = res;
                            q[done] = r;
                            self.build(k, if r < 2 { r } else { 1 - turn }, None, q, done + 1, memo)
                        }
                    }
                }
            };
            self.c[id as usize].kids[m as usize] = next
        }
        id
    }
}
