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

		print!("\rcredit: ");
		stdout().flush().unwrap();
		let credit = input_while(|s| s.parse::<f64>().is_ok()).parse::<f64>().unwrap();

		println!("\nsettings:\n\n\t0 -> manual\n\t1 -> classical\n");
		let settings = match input_while(|input| input == "0" || input == "1").as_str() {
			"0" => GameSettings::manual(),
			"1" => GameSettings::classical(),
			_ => unreachable!(),
		};
		let mut engine = X7_Engine::new(settings);
	
		for _ in 0..occ {
			let mut game = Game::new(settings);
			engine = X7_Engine::new(settings);

			while settings.penetration < game.cards_left() {
				let game_result = game.auto(&mut engine);
				match game_result.winner {
					Contestant::Dealer => { dealer_win += 1; },
					Contestant::Player => { player_win += 1; },
					Contestant::Nobody => { nobody_win += 1; },
				};
				print!("\rplayer: {:?} - dealer: {:?} - nobody: {:?} - credit: -", player_win, dealer_win, nobody_win);
				stdout().flush().unwrap();
			}
		}

		dbg!(dealer_win);
		dbg!(player_win);
		dbg!(nobody_win);
	}
}

