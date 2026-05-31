use crate::blackjack::*;


pub struct Test;
impl Test {
	pub fn random(engine: impl Engine, occ: usize) {
		let mut dealer_win = 0;
		let mut player_win = 0;
		let mut nobody_win = 0;

		let game_infos = GameInfos::manual();
	
		for _ in 0..occ {
			let mut blackjack = BlackJack::new(game_infos);
			while blackjack.infos.cut < (blackjack.shoe.len()/52) as u8 {
				
				let action = engine.compute(&blackjack);
				if let Some(result) = blackjack.play(action) {
					match result {
						GameResult::DealerWon => dealer_win += 1,
						GameResult::NobodyWon => player_win += 1,
						GameResult::PlayerWon => nobody_win += 1,
					}
				} else { continue; }
				break;
			}
		}

		dbg!(player_win);
		dbg!(dealer_win);
		dbg!(nobody_win);
	}
}

pub trait Engine {
	fn compute(&self, blackjack: &BlackJack) -> Action;
}
pub struct BlackJackEngine;
impl Engine for BlackJackEngine {
	fn compute(&self, blackjack: &BlackJack) -> Action {
		let limit = (21 - blackjack.player).min(10) as usize;
		
		if limit == 10 || blackjack.disc[..limit].iter().sum::<usize>() > blackjack.disc[limit..].iter().sum::<usize>() {
			return Action::Hit;
		} else {
			return Action::Stand;
		}
	}
}
