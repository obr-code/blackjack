use crate::blackjack::Action;
use crate::blackjack::{Card, GameSettings};
use crate::engine::traits::Engine;
use fixed::types::extra::U63;
use fixed::FixedU64;

type Ratio = FixedU64<U63>;

pub trait CountTracker {
	fn rank(&self, rank: u8) -> u8;
	fn decrease(&mut self, rank: u8);
}

#[derive(Clone, Copy)]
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
		self.bin += (x << 0) as u16;
	}
	pub const fn dealer_score_add(&mut self, x: u8) {
		self.bin += (x << 5) as u16;
	}
	pub const fn player_score_sub(&mut self, x: u8) {
		self.bin -= (x << 0) as u16;
	}
	pub const fn dealer_score_sub(&mut self, x: u8) {
		self.bin -= (x << 5) as u16;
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
#[derive(Clone, Copy)]
pub struct X7_Engine {
	data: EngineData,
	ct: X7_CT,
}
impl Engine for X7_Engine {
	fn player_hitted(&mut self, rank: u8) {
		self.ct.decrease(rank);
		self.data.player_score_add(rank);
	}
	fn dealer_hitted(&mut self, rank: u8) {
		self.ct.decrease(rank);
		self.data.dealer_score_add(rank);
	}
	fn action(&self) -> Action { // O(N^N)
		let mut sum = 0;
		for rank in 0..13 {
			dbg!(self.ct.rank(rank));
			sum += self.ct.rank(rank) as u64;
		}

		let hit   = self.hit_win_rate(sum);
		let stand = self.stand_win_rate(sum);

		if hit >= stand {
			return Action::Hit;
		} else {
			return Action::Stand;
		}
	}
	fn bet(&self) -> f64 {
		return 0.0;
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
impl X7_Engine {
	pub const fn new(settings: GameSettings) -> Self { // O(1)
		return Self {
			data: EngineData::new(settings),
			ct: X7_CT::new(settings.deck as u8),
		};
	}
	pub fn update(&mut self, rank: u8) { // O(1)
		self.ct.decrease(rank);
	}

	pub fn hit_win_rate(&self, sum: u64) -> Ratio { // O(N^N)
		let mut numerator = Ratio::from_num(0);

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

				numerator += Ratio::from_num(self.ct.rank(rank))
				* clone.hit_win_rate(sum-1).max(clone.stand_win_rate(sum-1));
			}
		}
		dbg!(sum);
		return numerator / Ratio::from_num(sum);
	}

	pub fn stand_win_rate(&self, sum: u64) -> Ratio {

		if self.data.dealer_score() > self.data.player_score() {
			return Ratio::from_num(0.0);
		} else if self.data.dealer_score() >= 17 {
			if !(self.data.hit_on_soft_17()
			&& self.data.dealer_score() == 17
			&& self.data.dealer_soft()) {
				if self.data.dealer_score() + if self.data.dealer_blackjack() {1} else {0}
				== self.data.player_score() + if self.data.player_blackjack() {1} else {0} {
					return Ratio::from_num(0.5);
				} else {
					return Ratio::from_num(1.0);
				}
			}
		}

		let mut numerator = Ratio::from_num(0);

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
						numerator += Ratio::from_num(self.ct.rank(rank));
						continue;
					}
				}
				numerator += self.stand_win_rate(sum - 1);
			}
		}
		dbg!(sum);
		return numerator / Ratio::from_num(sum);
	}
}

#[derive(Clone, Copy)]
pub struct X7_CT { // 7-deck count-tracker
	bin: u64,
}
impl CountTracker for X7_CT {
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
impl X7_CT {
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
			bin = Self::PRECOMPUTED[rank as usize] * (x_deck as u64) * 4;
			rank += 1; 
		}
		return Self {
			bin: bin,
		};
	}
}