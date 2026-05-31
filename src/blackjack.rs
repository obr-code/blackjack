use rand::seq::SliceRandom;
use rand::thread_rng;
use std::cmp::Ordering::*;
use std::io::stdout;
use std::io::Write;
use crate::utils::*;

#[derive(Clone, Copy)]
pub struct GameInfos {
	pub deck: u8,
	pub burn: u8,
	pub cut: u8,
	pub dealer_hit_17: bool,
	pub surrender: bool,
}
impl GameInfos {
	pub fn manual() -> Self {
		return GameInfos {
			deck: {
				print!("\nnumber of deck (max 70): ");
				stdout().flush().unwrap();
				input_while(|input| input.chars().all(|c| c.is_ascii_digit())).parse().unwrap()
			},
			burn: {
				print!("\nnumber of deck burned: ");
				stdout().flush().unwrap();
				input_while(|input| input.chars().all(|c| c.is_ascii_digit())).parse().unwrap()
			},
			cut: {
				print!("\nnumber of cutted cards: ");
				stdout().flush().unwrap();
				input_while(|input| input.chars().all(|c| c.is_ascii_digit())).parse().unwrap()
			},
			dealer_hit_17: {
				print!("\ndealer hit 17 ? (y/n): ");
				stdout().flush().unwrap();
				input_while(|input| input == "y" || input == "n") == "y"
			},
			surrender: {
				print!("\nsurrender is available ? (y/n): ");
				stdout().flush().unwrap();
				input_while(|input| input == "y" || input == "n") == "y"
			},
		}
	}
}

pub struct Deck52;
impl Deck52 {
	pub const fn default() -> [u8; 52] {
		return [
			01,01,01,01,
			02,02,02,02,
			03,03,03,03,
			04,04,04,04,
			05,05,05,05,
			06,06,06,06,
			07,07,07,07,
			08,08,08,08,
			09,09,09,09,
			10,10,10,10,
			10,10,10,10,
			10,10,10,10,
			10,10,10,10,
		];
	}
}

pub struct Shoe;
impl Shoe {
	pub fn random(deck: u8, burn: u8) -> Vec<u8> {
		let mut shoe = vec![];

		for _ in 0..deck {
			shoe.append(&mut Deck52::default().into());
		}
		shoe.shuffle(&mut thread_rng());
		shoe.truncate(shoe.len() - (burn as usize));

		return shoe;
	}
}
pub enum GameResult {
	PlayerWon,
	DealerWon,
	NobodyWon,
}
#[derive(PartialEq, Eq)]
pub enum Action {
	Hit,
	Stand,
}
pub struct BlackJack {
	pub shoe: Vec<u8>,
	pub disc: [usize; 10],
	pub infos: GameInfos,
	pub dealer: u8,
	pub player: u8,
	pub bet: usize,
}
impl BlackJack {
	pub fn new(game_infos: GameInfos) -> Self {
		// CONDITIONS
		if game_infos.deck > 70
		|| game_infos.cut + game_infos.burn/52 >= game_infos.deck
		{
			eprintln!("error: setup is invalid");
		}

		return Self {
			shoe: Shoe::random(game_infos.deck, game_infos.burn),
			disc: [0; 10],
			infos: game_infos,
			dealer: 0,
			player: 0,
			bet: 0,
		};
	}
	pub fn with_shoe(shoe: Vec<u8>, game_infos: GameInfos) -> Self {
		return Self {
			shoe: shoe,
			disc: [0; 10],
			infos: game_infos,
			dealer: 0,
			player: 0,
			bet: 0,
		};
	}

	pub fn draw(&mut self) -> u8 {
		let card = self.shoe.pop().unwrap();
		self.disc[(card-1) as usize] += 1;
		return card;
	}

	pub fn play(&mut self, action: Action) -> Option<GameResult> {
		// PLAYER TURN
		if action == Action::Hit {
			self.player += self.draw();
			// PLAYER BUST
			if self.player > 21 {
				return Some(GameResult::DealerWon);
			}
		}

		// DEALER TURN
		if self.dealer < 17 {
			self.dealer += self.draw();
		}
		if action == Action::Stand {
			while self.dealer < 17 {
				self.dealer += self.draw();
			}
			// DEALER BUST
			if self.dealer > 21 {
				return Some(GameResult::PlayerWon);
			}
			match self.dealer.cmp(&self.player) {
				Greater => return Some(GameResult::DealerWon),
				Equal   => return Some(GameResult::NobodyWon),
				Less    => return Some(GameResult::NobodyWon),
			}
		}
		// DEALER BUST
		if self.dealer > 21 {
			return Some(GameResult::PlayerWon);
		}

		return None;
	}
}