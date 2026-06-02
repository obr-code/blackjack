use crate::blackjack::Action;
use crate::blackjack::{Card, GameSettings};
use crate::engine::traits::Engine;
use crate::engine::chart;
use fixed::types::extra::U63;
use fixed::FixedU64;

type Ratio = FixedU64<U63>;

pub trait CountTracker {
	fn rank(&self, rank: u8) -> u8;
	fn decrease(&mut self, rank: u8);
}

#[derive(Clone, Copy, Debug)]
pub struct EngineData {
	bin: u16,
}
impl EngineData {
	pub const fn new(settings: GameSettings) -> Self {
		let mut bin = 0;
		if settings.hit_on_soft_17 {
			bin += 1 << 14;
		}
		if settings.surrender {
			bin += 1 << 15;
		}
		return Self {
			bin,
		};
	}
	pub const fn new_round(&mut self) {
		return;
	}
	pub const fn player_score(&self) -> u8 {
		return ((self.bin >> 0) & 0b11111) as u8;
	}
	pub const fn dealer_score(&self) -> u8 {
		return ((self.bin >> 5) & 0b11111) as u8;
	}
	pub const fn player_has_face(&self) -> bool {
		return self.bin & (1 << 10) != 0;
	}
	pub const fn dealer_has_face(&self) -> bool {
		return self.bin & (1 << 11) != 0;
	}
	pub const fn player_soft(&self) -> bool {
		return self.bin & (1 << 12) != 0;
	}
	pub const fn dealer_soft(&self) -> bool {
		return self.bin & (1 << 13) != 0;
	}
	pub const fn player_blackjack(&self) -> bool {
		return self.player_soft() && self.player_has_face();
	}
	pub const fn dealer_blackjack(&self) -> bool {
		return self.dealer_soft() && self.dealer_has_face();
	}
	pub const fn hit_on_soft_17(&self) -> bool {
		return self.bin & (1 << 14) != 0;
	}
	pub const fn surrender(&self) -> bool {
		return self.bin & (1 << 15) != 0;
	}
	pub const fn player_burst(&self) -> bool {
		return self.player_score() > 21;
	}
	pub const fn dealer_burst(&self) -> bool {
		return self.dealer_score() > 21;
	}
	pub const fn player_score_add(&mut self, x: u8) {
		self.bin += (x as u16) << 0;
	}
	pub const fn dealer_score_add(&mut self, x: u8) {
		self.bin += (x as u16) << 5;
	}
	pub const fn player_score_sub(&mut self, x: u8) {
		self.bin -= (x as u16) << 0;
	}
	pub const fn dealer_score_sub(&mut self, x: u8) {
		self.bin -= (x as u16) << 5;
	}
	pub const fn player_has_face_set(&mut self, b: bool) {
		if b {
			self.bin |=  (1 << 10);
		} else {
			self.bin &= !(1 << 10);
		}
	}
	pub const fn dealer_has_face_set(&mut self, b: bool) {
		if b {
			self.bin |=  (1 << 11);
		} else {
			self.bin &= !(1 << 11);
		}
	}
	pub const fn player_soft_set(&mut self, b: bool) {
		if b {
			self.bin |=  (1 << 12);
		} else {
			self.bin &= !(1 << 12);
		}
	}
	pub const fn dealer_soft_set(&mut self, b: bool) {
		if b {
			self.bin |=  (1 << 13);
		} else {
			self.bin &= !(1 << 13);
		}
	}
}

#[derive(Clone, Copy, Debug)]
pub struct X7Engine {
	data: EngineData,
	ct: X7CountTracker,
}
impl Engine for X7Engine {
	fn player_hitted(&mut self, rank: u8) {
		self.ct.decrease(rank);
		self.data.player_score_add(Card::IDX[rank as usize].val);
		if rank == 00 {
			self.data.player_soft_set(true);
		}
		if rank >= 10 {
			self.data.player_has_face_set(true);
		}
		if self.data.player_burst() {
			if self.data.player_soft() {
				self.data.player_score_sub(10);
				self.data.player_soft_set(false);
			}
		}
	}
	fn dealer_hitted(&mut self, rank: u8) {
		self.ct.decrease(rank);
		self.data.dealer_score_add(Card::IDX[rank as usize].val);
		if rank == 00 {
			self.data.dealer_soft_set(true);
		}
		if rank >= 10 {
			self.data.dealer_has_face_set(true);
		}
		if self.data.dealer_burst() {
			if self.data.dealer_soft() {
				self.data.dealer_score_sub(10);
				self.data.dealer_soft_set(false);
			}
		}
	}
	fn action(&self, double: bool, split: bool) -> Action { // O(N^N)
		// println!("dealer has {}", self.data.dealer_score());
		let mut sum = 0;
		for rank in 0..13 {
			sum += self.ct.rank(rank) as u64;
		}

		let hit   = self.hit_win_rate(sum, 7).strict_to_num::<f64>();
		let stand = self.stand_win_rate(sum, 7).strict_to_num::<f64>();
		let double = if double {hit * 2.0 - 0.4} else {0.0};
		let split = if split {
			let mut clone = self.clone();
			clone.data.player_score_sub(clone.data.player_score() >> 1);
			// clone.hit_win_rate(sum, 7).max(self.stand_win_rate(sum, 7)).strict_to_num::<f64>()
			0.0
		} else {0.0};

		if hit >= stand && hit >= double && hit >= split {return Action::Hit;}
		if stand >= double && stand >= split {return Action::Stand;}
		if double >= split {return Action::Double;}
		else {return Action::Split;}
	}

	fn bet(&self) -> f64 {
		let mut sum = 0;
		for rank in 0..13 {
			sum += self.ct.rank(rank) as u64;
		}
		let mut ratio = Ratio::from_num(0.0);

		for rank in 0..13 {
			if self.ct.rank(rank) > 0 {
				let mut clone = self.clone();
				clone.ct.decrease(rank);
				clone.data.dealer_score_add(Card::IDX[rank as usize].val);
				if rank == 00 {
					clone.data.dealer_soft_set(true);
				}
				if rank >= 10 {
					clone.data.dealer_has_face_set(true);
				}
				if clone.data.dealer_burst() {
					if clone.data.dealer_soft() {
						clone.data.dealer_soft_set(false);
						clone.data.dealer_score_sub(10);
					} else {
						ratio += Ratio::from_num((self.ct.rank(rank) as f64) / (sum as f64));
						continue;
					}
				}

				ratio += Ratio::from_num((self.ct.rank(rank) as f64) / (sum as f64)) * clone.hit_win_rate(sum-1, 6);
			}
		}
	
		if ratio >= 0.5 {
			return 100.0;
		} else {
			return 1.0;
		}
	}
	fn new_round(&mut self) {
		self.data.player_score_sub(self.data.player_score());
		self.data.dealer_score_sub(self.data.dealer_score());
		self.data.player_has_face_set(false);
		self.data.dealer_has_face_set(false);
		self.data.player_soft_set(false);
		self.data.dealer_soft_set(false);
	}
	fn new(settings: GameSettings) -> Self { // O(1)
		return Self::new(settings);
	}
}
impl X7Engine {
	pub const fn new(settings: GameSettings) -> Self { // O(1)
		return Self {
			data: EngineData::new(settings),
			ct: X7CountTracker::new(settings.deck as u8),
		};
	}
	pub fn update(&mut self, rank: u8) { // O(1)
		self.ct.decrease(rank);
	}

	pub fn hit_win_rate(&self, sum: u64, depth: u8) -> Ratio { // O(N^N)
		if depth == 0 { return Ratio::from_num(0.5); }
		let mut ratio = Ratio::from_num(0.0);

		for rank in 0..13 {
			if self.ct.rank(rank) > 0 {
				let mut clone = self.clone();
				clone.ct.decrease(rank);
				clone.data.player_score_add(Card::IDX[rank as usize].val);
				if rank == 00 {
					clone.data.player_soft_set(true);
				}
				if rank >= 10 {
					clone.data.player_has_face_set(true);
				}
				if clone.data.player_burst() {
					if clone.data.player_soft() {
						clone.data.player_soft_set(false);
						clone.data.player_score_sub(10);
					} else {
						continue;
					}
				}
				ratio += Ratio::from_num((self.ct.rank(rank) as f64) / (sum as f64)) * (
					clone.hit_win_rate(sum-1, depth-1).max(clone.stand_win_rate(sum-1, depth-1))
				);
			}
		}
	
		return ratio;
	}

	pub fn stand_win_rate(&self, sum: u64, depth: u8) -> Ratio {
		if depth == 0 { return Ratio::from_num(0.5); }
		let mut ratio = Ratio::from_num(0.0);

		let dealer = self.data.dealer_score() + if self.data.dealer_blackjack() {1} else {0};
		let player = self.data.player_score() + if self.data.player_blackjack() {1} else {0};
		if dealer > player {
			return Ratio::from_num(0.0);
		} else if dealer > 17 {  // add hit on 17
		// || self.data.dealer_score() == 17
		// && !self.data.dealer_soft()
		// || !self.data.hit_on_soft_17() {
			if dealer == player {
				return Ratio::from_num(0.5);
			} else {
				if player == 22 {
					return Ratio::from_num(1.5);
				} else {
					return Ratio::from_num(1.0);
				}
			}
		}

		for rank in 0..13 {
			if self.ct.rank(rank) > 0 {
				let mut clone = self.clone();
				clone.ct.decrease(rank);
				clone.data.dealer_score_add(Card::IDX[rank as usize].val);
				if rank == 00 {
					clone.data.dealer_soft_set(true);
				}
				if rank >= 10 {
					clone.data.dealer_has_face_set(true);
				}
				if clone.data.dealer_burst() {
					if clone.data.dealer_soft() {
						clone.data.dealer_soft_set(false);
						clone.data.dealer_score_sub(10);
					} else {
						ratio += Ratio::from_num((self.ct.rank(rank) as f64) / (sum as f64));
						continue;
					}
				}

				ratio += Ratio::from_num((self.ct.rank(rank) as f64) / (sum as f64)) * clone.stand_win_rate(sum-1, depth-1);
			}
		}
	
		return ratio;
	}

	pub fn action_default(&self) -> Action {
		if self.data.player_soft() { // SOFT
			if self.data.player_score() >= 18 {
				return Action::Stand;
			} else if self.data.player_score() <= 12 {
				return Action::Hit;
			} else {
				return chart::SOFT[(self.data.player_score()-13) as usize][((self.data.dealer_score()-1) % 10) as usize];
			}
		} else { // HARD
			if self.data.player_score() >= 17 {
				return Action::Stand;
			} else if self.data.player_score() <= 8 {
				return Action::Hit;
			} else {
				return chart::HARD[(self.data.player_score()-8) as usize][((self.data.dealer_score()-1) % 10) as usize];
			}
		}
	}
}

#[derive(Clone, Copy, Debug)]
pub struct X7CountTracker { // 7-deck count-tracker
	bin: u64,
}
impl CountTracker for X7CountTracker {
	fn rank(&self, rank: u8) -> u8 {
		let mut count = self.bin;
		count /= Self::PRECOMPUTED[rank as usize];
		count %= 30;
		return count as u8;
	}
	fn decrease(&mut self, rank: u8) {
		self.bin -= Self::PRECOMPUTED[rank as usize];
	}
}
impl X7CountTracker {
	const PRECOMPUTED: [u64; 13] = [
		30_u64.pow(0),
		30_u64.pow(1),
		30_u64.pow(2),
		30_u64.pow(3),
		30_u64.pow(4),
		30_u64.pow(5),
		30_u64.pow(6),
		30_u64.pow(7),
		30_u64.pow(8),
		30_u64.pow(9),
		30_u64.pow(10),
		30_u64.pow(11),
		30_u64.pow(12),
	];
	pub const fn new(x_deck: u8) -> Self {
		assert!(!(x_deck > 7));

		let mut bin = 0_u64;
		let mut rank = 0; while rank < 13 {
			bin += Self::PRECOMPUTED[rank as usize] * (x_deck as u64) * 4;
			rank += 1; 
		}
		return Self {
			bin: bin,
		};
	}
}
