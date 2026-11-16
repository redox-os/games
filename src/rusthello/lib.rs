#![crate_name = "rusthello_lib"]
#![crate_type = "lib"]

use std::result;

use reversi::{ReversiError, game::PlayerAction};

pub mod ai_player;
pub mod human_player;
pub mod interface;

pub enum OtherAction {
    Help,
    Quit,
}

pub type Action = PlayerAction<OtherAction>;
pub type Result<T> = result::Result<T, ReversiError>;
