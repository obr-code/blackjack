use rand::seq::SliceRandom;
use rand::thread_rng;
use std::cmp::Ordering::*;
use std::io::stdout;
use std::io::Write;
use crate::blackjack;
use crate::utils::*;
use crate::test::*;
use crate::engine::{fast::*, slow::*, traits::*};

#[derive(Clone, Copy, Debug)]
pub enum Contestant {
	Player,
	Dealer,
	Nobody,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct Card {
	pub val: u8,
	pub rank: u8,
}
impl Card {
	pub const A:    Card = Card { val: 11, rank: 00 };
	pub const II:   Card = Card { val: 02, rank: 01 };
	pub const III:  Card = Card { val: 03, rank: 02 };
	pub const IV:   Card = Card { val: 04, rank: 03 };
	pub const V:    Card = Card { val: 05, rank: 04 };
	pub const VI:   Card = Card { val: 06, rank: 05 };
	pub const VII:  Card = Card { val: 07, rank: 06 };
	pub const VIII: Card = Card { val: 08, rank: 07 };
	pub const IX:   Card = Card { val: 09, rank: 08 };
	pub const X:    Card = Card { val: 10, rank: 09 };
	pub const J:    Card = Card { val: 10, rank: 10 };
	pub const Q:    Card = Card { val: 10, rank: 11 };
	pub const K:    Card = Card { val: 10, rank: 12 };
	pub const IDX: [Card; 13] = [
		Card::A,
		Card::II,
		Card::III,
		Card::IV,
		Card::V,
		Card::VI,
		Card::VII,
		Card::VIII,
		Card::IX,
		Card::X,
		Card::J,
		Card::Q,
		Card::K,
	];
	pub fn from_string(s: &str) -> Option<Card> {
		match s {
			"1" | "A" => return Some(Card::A),
			"2" | "II" => return Some(Card::II),
			"3" | "III" => return Some(Card::III),
			"4" | "IV" => return Some(Card::IV),
			"5" | "V" => return Some(Card::V),
			"6" | "VI" => return Some(Card::VI),
			"7" | "VII" => return Some(Card::VII),
			"8" | "VIII" => return Some(Card::VIII),
			"9" | "IX" => return Some(Card::IX),
			"10" | "X" => return Some(Card::X),
			"11" | "J" => return Some(Card::J),
			"12" | "Q" => return Some(Card::Q),
			"13" | "K" => return Some(Card::K),
			_ => return None,
		}
	}
}
pub struct Deck52;
impl Deck52 {
	pub const fn default() -> [Card; 52] {
		return [
			Card::A   ,Card::A   ,Card::A   ,Card::A   ,
			Card::II  ,Card::II  ,Card::II  ,Card::II  ,
			Card::III ,Card::III ,Card::III ,Card::III ,
			Card::IV  ,Card::IV  ,Card::IV  ,Card::IV  ,
			Card::V   ,Card::V   ,Card::V   ,Card::V   ,
			Card::VI  ,Card::VI  ,Card::VI  ,Card::VI  ,
			Card::VII ,Card::VII ,Card::VII ,Card::VII ,
			Card::VIII,Card::VIII,Card::VIII,Card::VIII,
			Card::IX  ,Card::IX  ,Card::IX  ,Card::IX  ,
			Card::X   ,Card::X   ,Card::X   ,Card::X   ,
			Card::J   ,Card::J   ,Card::J   ,Card::J   ,
			Card::Q   ,Card::Q   ,Card::Q   ,Card::Q   ,
			Card::K   ,Card::K   ,Card::K   ,Card::K   ,
		];
	}
}

#[derive(Clone, Copy, Debug)]
pub struct GameSettings {
	pub deck: usize,
	pub cut_card: usize,
	pub blackjack_payout: f64,
	pub hit_on_soft_17: bool,
	pub double_split: bool,
	pub surrender: bool,
}
impl GameSettings {
	pub fn manual() -> Self {
		let deck = {
			print!("\nnumber of deck (max 70): ");
			stdout().flush().unwrap();
			input_while(|input| input.chars().all(|c| c.is_ascii_digit()))
				.parse().unwrap()
		};
		let cut_card = {
			print!("\npenetration (%): ");
			stdout().flush().unwrap();
			100 - (input_while(|input| input.chars().all(|c| c.is_ascii_digit()))
				.parse::<usize>().unwrap() * deck * 52) / 100 
		};
		let blackjack_payout = {
			print!("\nblackjack payout (%): ");
			stdout().flush().unwrap();
			(input_while(|input| input.chars().all(|c| c.is_ascii_digit()))
				.parse::<usize>().unwrap() as f64) / 100.0
		};
		let hit_on_soft_17 = {
				print!("\ndealer hit 17 ? (y/n): ");
				stdout().flush().unwrap();
				input_while(|input| input == "y" || input == "n") == "y"
		};
		let double_split = {
			print!("\ndouble split available ? (y/n): ");
			stdout().flush().unwrap();
			input_while(|input| input == "y" || input == "n") == "y"
		};
		let surrender = {
			print!("\nsurrender is available ? (y/n): ");
			stdout().flush().unwrap();
			input_while(|input| input == "y" || input == "n") == "y"
		};
		return GameSettings {
			deck,
			cut_card,
			blackjack_payout,
			hit_on_soft_17,
			double_split,
			surrender,
		};
	}
	pub const fn classical() -> Self {
		return Self {
			deck: 6,
			cut_card: (6*52*30)/100,
			blackjack_payout: 1.5,
			hit_on_soft_17: false,
			double_split: true,
			surrender: true,
		};
	}
}

#[derive(Default, Clone)]
pub struct Round {
	pub dealer_score: u8,
	pub player_score: u8,
	pub dealer_hand: [u8; 13],
	pub player_hand: [u8; 13],
	pub dealer_soft: bool,
	pub player_soft: bool,
	pub bet: f64,
}
impl Round {
	pub fn new(bet: f64) -> Self {
		return Self {
			dealer_score: 0,
			player_score: 0,
			dealer_hand: [0; 13],
			player_hand: [0; 13],
			dealer_soft: false,
			player_soft: false,
			bet: bet,
		};
	}
	pub fn dealer_blackjack(&self) -> bool {
		return self.dealer_soft && self.dealer_hand[1..10].iter().all(|x| *x == 0);
	}
	pub fn player_blackjack(&self) -> bool {
		return self.player_soft && self.player_hand[1..10].iter().all(|x| *x == 0);
	}
}

pub struct Shoe;
impl Shoe {
	pub fn random(settings: GameSettings) -> Vec<Card> {
		let mut shoe = vec![];

		for _ in 0..settings.deck {
			shoe.append(&mut Deck52::default().into());
		}
		shoe.shuffle(&mut thread_rng());

		return shoe;
	}
}

pub struct GameResult {
	pub winner: Contestant,
	pub blackjack: bool,
}
impl GameResult {
	pub fn new(winner: Contestant, blackjack: bool) -> Self {
		Self {
			winner,
			blackjack,
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
	Hit,
	Stand,
	Surrender,
	Double,
	Split,
	DoubleSplit,
}

pub struct Game {
	shoe: Vec<Card>,
	pub settings: GameSettings,
	pub round: Round,
}
impl Game {
	pub fn new(settings: GameSettings) -> Self {
		return Self {
			shoe: Shoe::random(settings),
			settings: settings,
			round: Round::default(),
		};
	}
	pub fn with_shoe(shoe: Vec<Card>, settings: GameSettings) -> Self {
		return Self {
			shoe: shoe,
			settings: settings,
			round: Round::default(),
		};
	}
	pub fn new_round(&mut self) {
		self.round = Round::default();
	}
	pub fn double(&mut self) {
		self.round.bet *= 2.0;
	}
	pub fn hit_player(&mut self) -> u8 {
		let card = self.shoe.pop().unwrap();

		self.round.player_hand[card.rank as usize] += 1;
		self.round.player_score += card.val;
		// Ace
		if card == Card::A {
			self.round.player_soft = true;
		}

		return card.rank;
	}
	pub fn hit_dealer(&mut self) -> u8 {
		let card = self.shoe.pop().unwrap();

		self.round.dealer_hand[card.rank as usize] += 1;
		self.round.dealer_score += card.val;
		// Ace
		if card == Card::A {
			self.round.dealer_soft = true;
		}
		
		return card.rank;
	}
	pub fn player_burst(&self) -> bool {
		return self.round.player_score > 21;
	}
	pub fn dealer_burst(&self) -> bool {
		return self.round.dealer_score > 21;
	}
	pub fn player_blackjack(&self) -> bool {
		return self.round.player_blackjack();
	}
	pub fn dealer_blackjack(&self) -> bool {
		return self.round.dealer_blackjack();
	}
	pub fn player_score(&self) -> u8 {
		return self.round.player_score;
	}
	pub fn dealer_score(&self) -> u8 {
		return self.round.dealer_score;
	}
	pub fn auto(&mut self, engine: &mut impl Engine) -> GameResult {
		self.new_round();
		engine.new_round();

		self.round.bet = engine.bet();
		engine.dealer_hitted(self.hit_dealer());
		engine.player_hitted(self.hit_player());
		engine.player_hitted(self.hit_player());
		
		let mut flag = true;
		// PLAYER
		while let action = engine.action(flag, flag) && action != Action::Stand {
			if action == Action::Double {
				self.double();
			}
			flag = false;
			// println!("player hit {}", self.player_score());
			engine.player_hitted(self.hit_player());

			if self.player_burst() {
				if self.round.player_soft {
					self.round.player_score -= 10;
					self.round.player_soft = false;
				} else {
					// println!("player burst a {}", self.player_score());
					return GameResult {
						winner: Contestant::Dealer,
						blackjack: self.dealer_blackjack(),
					};
				}
			}
		}
		// println!("player stand on {}", self.player_score());

		// DEALER
		let dealer_action = |game: &Self| -> Action {
			if game.dealer_score() <= game.player_score().min(16)
			|| game.settings.hit_on_soft_17
			&& game.dealer_score() == 17
			&& game.round.dealer_soft
			{
				Action::Hit
			} else {
				Action::Stand
			}
		};

		while dealer_action(&self) == Action::Hit {
			// println!("dealer hit {}", self.dealer_score());
			engine.dealer_hitted(self.hit_dealer());

			if self.dealer_burst() {
				if self.round.dealer_soft {
					self.round.dealer_score -= 10;
					self.round.dealer_soft = false;
				} else {
					// println!("dealer burst a {}", self.dealer_score());
					return GameResult {
						winner: Contestant::Player,
						blackjack: self.player_blackjack(),
					};
				}
			}
		};
		// println!("dealer stand on {}", self.dealer_score());
		// GAMERESULT
		match ((self.player_score() + if self.player_blackjack() { 1 } else { 0 })
		).cmp(&(self.dealer_score() + if self.dealer_blackjack() { 1 } else { 0 })
		) {
			Greater => return GameResult {
				winner: Contestant::Player,
				blackjack: self.player_blackjack(),
			},
			Less => return GameResult {
				winner: Contestant::Dealer,
				blackjack: self.dealer_blackjack(),
			},
			Equal => return GameResult {
				winner: Contestant::Nobody,
				blackjack: false,
			},
		}
	}
	pub fn cards_left(&self) -> usize {
		return self.shoe.len();
	}

// 	pub fn manual(engine: &mut impl Engine) -> GameResult {

// 		let hit_player = |round: &mut Round, engine: &mut impl Engine| {
// 			print!("dealer hit: "); stdout().flush().unwrap();
// 			let s = input_while(|s| Card::from_string(&s).is_some());
// 			let card = Card::from_string(&s).unwrap();
// 			if card == Card::A {
// 				round.player_soft = true;
// 			}
// 			round.player_hand[card.rank as usize] += 1;
// 			round.player_score += card.val;
// 			engine.player_hitted(card.rank);
// 			println!();
// 		};

// 		let hit_dealer = |round: &mut Round, engine: &mut Engine| {
// 			print!("dealer hit: "); stdout().flush().unwrap();
// 			let s = input_while(|s| Card::from_string(&s).is_some());
// 			let card = Card::from_string(&s).unwrap();
// 			if card == Card::A {
// 				round.dealer_soft = true;
// 			}
// 			round.dealer_hand[card.rank as usize] += 1;
// 			round.dealer_score += card.val;
// 			engine.show_card(card.rank);
// 			println!();
// 		};

// 		let settings = engine.settings;
// 		let mut round = Round::new(engine.bet());

// 		hit_dealer(&mut round, engine);
// 		hit_player(&mut round, engine);
		
// 		// PLAYER
// 		while engine.action(&round) == Action::Hit {
// 			hit_player(&mut round, engine);

// 			if round.player_score > 21 {
// 				if round.player_soft {
// 					round.player_score -= 10;
// 					round.player_soft = false;
// 				} else {
// 					return GameResult {
// 						winner: Contestant::Dealer,
// 						blackjack: round.dealer_blackjack(),
// 					};
// 				}
// 			}
// 		}

// 		// DEALER
// 		let dealer_action = |round: &Round| -> Action {
// 			if round.dealer_score <= round.player_score.min(16)
// 			|| settings.hit_on_soft_17
// 			&& round.dealer_score == 17
// 			&& round.dealer_soft
// 			{
// 				Action::Hit
// 			} else {
// 				Action::Stand
// 			}
// 		};

// 		while dealer_action(&round) == Action::Hit {
// 			hit_dealer(&mut round, engine);

// 			if round.dealer_score > 21 {
// 				if round.dealer_soft {
// 					round.dealer_score -= 10;
// 					round.dealer_soft = false;
// 				} else {
// 					return GameResult {
// 						winner: Contestant::Player,
// 						blackjack: round.player_blackjack(),
// 					};
// 				}
// 			}
// 		};
// 		// GAMERESULT
// 		match ((round.player_score + if round.player_blackjack() { 1 } else { 0 })
// 		).cmp(&(round.dealer_score + if round.dealer_blackjack() { 1 } else { 0 })
// 		) {
// 			Greater => return GameResult {
// 				winner: Contestant::Player,
// 				blackjack: round.player_blackjack(),
// 			},
// 			Less => return GameResult {
// 				winner: Contestant::Dealer,
// 				blackjack: round.dealer_blackjack(),
// 			},
// 			Equal => return GameResult {
// 				winner: Contestant::Nobody,
// 				blackjack: false,
// 			},
// 		}
// 	}
}