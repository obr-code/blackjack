use crate::blackjack::*;


#[derive(Clone, Copy, Debug)]
pub struct SlowEngine {
	pub settings: GameSettings,
	ranks: [usize; 13],
	pub credit: f64,
}
impl SlowEngine {
	pub fn new(settings: GameSettings, credit: f64) -> Self {
		return Self {
			settings: settings,
			ranks: [settings.deck << 2; 13],
			credit: credit,
		}
	}
}
impl SlowEngine {
	pub fn show_card(&mut self, rank: u8) {
		self.ranks[rank as usize] -= 1;
	}
	pub fn action(&self, round: &Round) -> Action {
		// DEFAULT
		if round.player_score == 21 {
			return Action::Stand;
		}
		if round.player_score < round.dealer_score
		|| round.player_score <= 11
		|| round.player_score <= 15
		&& round.player_soft
		{
			return Action::Hit;
		}
		// RELFLEXION
		let hit = SlowEngine::hit_eval(&round, &self.ranks, 10);
		let stand = SlowEngine::stand_eval(&round, &self.ranks);

		if hit >= stand {
			return Action::Hit;
		} else {
			return Action::Stand;
		}
	}

	fn hit_eval(round: &Round, ranks: &[usize; 13], depth: u8) -> f64 { // O(N^N); O(N)
		let mut eval = 0f64;
		let sum: usize = ranks.iter().sum();

		for idx in 0..13 {
			//
			let ratio = (ranks[idx] as f64) / (sum as f64);
			//
			if ranks[idx] == 0 { continue; }
			let mut ranks = ranks.clone();
			let mut round = round.clone();
			//
			let card = Card::IDX[idx];

			ranks[card.rank as usize] -= 1;
			round.player_score += card.val;
			if card == Card::A {
				round.player_soft = true;
			}
			//
			if round.player_score > 21 {
				if round.player_soft {
					round.player_score -= 10;
					round.player_soft = false;
				} else {
					continue;
				}
			}

			eval += ratio * {
				// STAND BY DEFAULT
				if round.player_score == 21
				|| depth == 0 {
					SlowEngine::stand_eval(&round, &ranks)
				// HIT BY DEFAULT
				} else
				if round.player_score < round.dealer_score
				|| round.player_score <= 11
				|| round.player_score <= 15
				&& round.player_soft
				{
					SlowEngine::hit_eval(&round, &ranks, depth-1)
				//
				} else {
					(
						SlowEngine::hit_eval(&round, &ranks, depth-1)
					).max(
						SlowEngine::stand_eval(&round, &ranks)
					)
				}
			}
		}

		return eval.min(1.0);
	}

	fn stand_eval(round: &Round, ranks: &[usize; 13]) -> f64 { // O(N^N); O(N)
		let mut eval = 0f64;
		let sum: usize = ranks.iter().sum();
		//
		if round.dealer_score > round.player_score { return 0.0; }
		else if round.dealer_score >= 17 {
			if round.dealer_score == round.player_score {
				return 0.5;
			} else {
				return 1.0;
			}
		} // add hit_on_17's feature

		for idx in 0..13 {
			//
			let ratio = (ranks[idx] as f64) / (sum as f64);
			//
			if ranks[idx] == 0 { continue; }
			let mut ranks = ranks.clone();
			let mut round = round.clone();
			//
			let card = Card::IDX[idx];

			ranks[card.rank as usize] -= 1;
			round.dealer_score += card.val;
			if card == Card::A {
				round.dealer_soft = true;
			}
			//
			if round.dealer_score > 21 {
				if round.dealer_soft {
					round.dealer_score -= 10;
					round.dealer_soft = false;
				} else {
					eval += ratio;
					continue;
				}
			}
			//
			eval += ratio * SlowEngine::stand_eval(&round, &ranks);
		}

		return eval.min(1.0);
	}

	pub fn bet(&self) -> f64 {
		let mut eval = 0.0;
		let sum: usize = self.ranks.iter().sum();
		
		for idx in 0..13 {
			//
			let ratio = (self.ranks[idx] as f64) / (sum as f64);
			//
			if self.ranks[idx] == 0 { continue; }
			let mut ranks = self.ranks.clone();
			let mut round = Round::new(0f64);

			let card = Card::IDX[idx];
			
			ranks[card.rank as usize] -= 1;
			round.dealer_score += card.val;
			if card == Card::A {
				round.dealer_soft = true;
			}

			eval += ratio * SlowEngine::hit_eval(&round, &ranks, 5);
		}
		dbg!(eval);
		if eval > 0.5 {
			return 100.0;
		} else {
			return 001.0;
		}
	}
}
