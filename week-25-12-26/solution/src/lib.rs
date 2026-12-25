mod basics;
mod board;
pub use basics::{count_flips, merge_overrides, parse_switch};
pub use board::{BatchError, BoardError, SwitchBoard};
