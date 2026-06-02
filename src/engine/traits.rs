use crate::blackjack::{Action, GameSettings};


pub trait Engine {
	fn new(settings: GameSettings) -> Self;

	fn player_hitted(&mut self, rank: u8);
	fn dealer_hitted(&mut self, rank: u8);
	
	fn new_round(&mut self);

	fn bet(&self) -> f64;
	fn action(&self, double: bool, split: bool) -> Action;
}