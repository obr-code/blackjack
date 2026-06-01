use std::io::stdin;
pub fn input() -> String {
	let mut buf = String::new();
	stdin().read_line(&mut buf)
		.expect("input error");
	return buf.trim().into();
}

pub fn input_while<F>(condition: F) -> String
where
	F: Fn(&String) -> bool,
{
	loop {
		let input = input();
		if condition(&input) {
			std::mem::drop(condition);
			return input;
		}
	}
}

