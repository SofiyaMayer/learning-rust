use std::io;
use std::cmp::Ordering;
use rand::Rng;


fn main() {
	println!("This is a guessing game");
	loop {
		println!("Enter your guess number:");

		let mut guess = String::new();
		let secret_number = rand::rng().random_range(1..=100);
		println!("The secret number is {secret_number}");
		
		io::stdin()
			.read_line(&mut guess)
			.expect("Failed to read the line");

		let guess: u32 = match guess.trim().parse() {
			Ok(num) => num,
			Err(_) => continue,
		};
		println!("You entered {guess}");

		match guess.cmp(&secret_number) {
			Ordering::Less => println!("Number is too small!"),
			Ordering::Greater => println!("Number is too big!"),
			Ordering::Equal => {
				println!("Congrats! You win! Yaaaay!");
				break;
			}
		}
	}
}
