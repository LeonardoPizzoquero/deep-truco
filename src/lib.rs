//! Truco paulista for two players, solved: near-perfect play for every score.
#[cfg(feature = "parallel")]
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

mod cards;
mod game;
mod learn;
pub mod live;
pub mod play;
#[cfg(feature = "parallel")]
pub mod rules;
mod table;
pub use cards::*;
pub use game::*;
pub use learn::*;
pub use table::*;

/// Kinds of card: 0 to 8 the plain ranks from weak to strong, 9 to 12 the manilhas (diamonds, spades, hearts, clubs).
pub const K: usize = 13;
/// A card played face down.
pub const HIDE: usize = 13;
pub const NB: usize = 32;
pub const STAKES: [i32; 5] = [1, 3, 6, 9, 12];
/// Mark of a finished hand in a list of next states; the last bit is the winner.
pub const END: u32 = 1 << 31;
