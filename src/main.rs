use std::io::stdout;
use std::io::Write;
use blackjack::blackjack::*;
use blackjack::test::*;
use blackjack::utils::*;


fn main() {
	loop {
		println!("0: auto\n1: -");
		match input().as_str() {
			"0" => {
				print!("\rrepeat: "); stdout().flush().unwrap();
				if let Ok(rep) = input().parse() {
					Test::random(rep);
				}
			},
			// "1" => {
			// 	print!("\rcredit: "); stdout().flush().unwrap();
			// 	let credit = input_while(|s| s.parse::<f64>().is_ok()).parse::<f64>().unwrap();

			// 	println!("\nsettings:\n\n\t0 -> manual\n\t1 -> classical\n");
			// 	let settings = match input_while(|input| input == "0" || input == "1").as_str() {
			// 		"0" => GameSettings::manual(),
			// 		"1" => GameSettings::classical(),
			// 		_ => unreachable!(),
			// 	};

			// 	let mut engine = Engine::new(settings, credit);
			// 	let mut flag = true;

			// 	while flag || input_while(|s| s == "y" || s == "n") == "y" {
			// 		Game::manual(&mut engine);
			// 		print!("\nreplay (y/n): "); stdout().flush().unwrap();
			// 		flag = false;
			// 	}
			// },
			_ => continue,
		}
	}
}
