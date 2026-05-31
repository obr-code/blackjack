use std::io::stdout;
use std::io::Write;
use blackjack::engine::*;
use blackjack::utils::input;


fn main() {
	loop {
		println!("0: test-random");
		match input().as_str() {
			"0" => {
				print!("\rrepeat: ");
				stdout().flush().unwrap();
				if let Ok(rep) = input().parse() {
					Test::random(BlackJackEngine, rep);
				}
			},
			_ => continue,
		}
	}
}
