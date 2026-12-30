//! The truco engine for the browser: one hand at a time, answers as JSON.
use deep_truco::live::Live;
use deep_truco::play::Act;
use deep_truco::{Cards, Table};
use std::cell::RefCell;
use std::fmt::Write;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

thread_local! {
    /// The states of each turned card, kept between hands.
    static CARDS: RefCell<[Option<Arc<Cards>>; 9]> = const { RefCell::new([const { None }; 9]) };
}

#[wasm_bindgen]
pub struct Hand(Live);

#[wasm_bindgen]
impl Hand {
    /// `scores`: the text of the solved scores. `dealer`, `other`: points. `turned`: place of the turned rank among the plain ones, 0 to 8.
    /// `first`: the file of this score and turned card. `cards`: kinds of the dealer's three cards, then of the other's.
    /// `person`: 0 dealer, 1 other, 2 nobody.
    #[wasm_bindgen(constructor)]
    pub fn new(
        scores: &str,
        dealer: usize,
        other: usize,
        turned: usize,
        first: Vec<u8>,
        cards: &[u8],
        person: usize,
        seed: f64,
    ) -> Result<Hand, JsValue> {
        let wrong = |m: &str| JsValue::from_str(m);
        if dealer > 11 || other > 11 || turned > 8 || cards.len() != 6 {
            return Err(wrong("score, turned card or hands out of range"));
        }
        let known = CARDS.with_borrow_mut(|c| c[turned].get_or_insert_with(|| Arc::new(Cards::new(turned))).clone());
        let mut table = Table::empty();
        table.read(scores);
        let hands = [[cards[0], cards[1], cards[2]], [cards[3], cards[4], cards[5]]];
        Live::new(known, &table, dealer, other, first, hands, person, seed as u64)
            .map(Hand)
            .ok_or_else(|| wrong("the file does not belong to this score"))
    }

    /// `{mover, stake, asked, offers: [{act, card, share}], result: {winner, points, shown} | null, passes, slack}`
    pub fn state(&self) -> String {
        let l = &self.0;
        let (stake, asked) = l.stake();
        let mut s = format!("{{\"mover\":{},\"stake\":{stake},\"asked\":{asked},\"offers\":[", l.mover());
        if l.mover() < 2 {
            for (i, o) in l.offers().iter().enumerate() {
                let act = match o.act {
                    Act::Card(13) => "hide",
                    Act::Card(_) => "card",
                    Act::Accept => "accept",
                    Act::Fold => "fold",
                    Act::Raise => "raise",
                    Act::Show => "show",
                };
                let card = o.card.map_or("null".to_string(), |c| c.to_string());
                let _ = write!(s, "{}{{\"act\":\"{act}\",\"card\":{card},\"share\":{:.4}}}", if i > 0 { "," } else { "" }, o.share);
            }
        }
        s += "],\"result\":";
        match l.result() {
            Some((w, points, shown)) => {
                let _ = write!(s, "{{\"winner\":{w},\"points\":{points},\"shown\":{shown}}}");
            }
            None => s += "null",
        }
        let _ = write!(s, ",\"passes\":{},\"slack\":{:.5}}}", l.passes, l.slack);
        s
    }

    /// Makes one of the offers.
    pub fn act(&mut self, offer: usize) -> Result<(), JsValue> {
        if self.0.mover() > 1 || offer >= self.0.offers().len() {
            return Err(JsValue::from_str("no such offer"));
        }
        self.0.act(offer);
        Ok(())
    }

    /// An offer drawn as the strategy says.
    pub fn draw(&mut self) -> usize {
        self.0.draw()
    }
}
