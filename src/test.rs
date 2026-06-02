use std::io::{stdout, Write};
use crate::blackjack::*;
use crate::utils::input_while;
use crate::engine::{fast::*, traits::*};


pub struct Test;
impl Test {
	pub fn random(occ: usize) {
		let mut dealer_win = 0;
		let mut player_win = 0;
		let mut nobody_win = 0;

		let mut credit = 0.0;

		println!("\nsettings:\n\n\t0 -> manual\n\t1 -> classical\n");
		let settings = match input_while(|input| input == "0" || input == "1").as_str() {
			"0" => GameSettings::manual(),
			"1" => GameSettings::classical(),
			_ => unreachable!(),
		};

	
		for _ in 0..occ {
			let mut game = Game::new(settings);
			let mut engine = X7Engine::new(settings);

			while settings.cut_card < game.cards_left() {
				let game_result = game.auto(&mut engine);
				match game_result.winner {
					Contestant::Dealer => { dealer_win += 1; credit -= game.round.bet; },
					Contestant::Player => { player_win += 1; credit += game.round.bet * if game_result.blackjack {1.5} else {1.0}; },
					Contestant::Nobody => { nobody_win += 1; },
				};
				print!("\rplayer: {}\tdealer: {}\tnobody: {}\tcredit: {}", player_win, dealer_win, nobody_win, credit);
				stdout().flush().unwrap();
			}
		}

		dbg!(dealer_win);
		dbg!(player_win);
		dbg!(nobody_win);
	}
}

