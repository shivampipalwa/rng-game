use colored::Colorize;
use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("{}", "\n==================================".yellow().bold());
    println!("{}", "  ✨  Guessing Game!  ✨  ".cyan().bold());
    println!("{}", "==================================".yellow().bold());

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("\n{}", "👉 Enter your guess (1 to 100):".blue().bold());

        let mut guess = String::new();
        match io::stdin().read_line(&mut guess) {
            Ok(num) => {
                println!("  You guessed: {}", num.to_string().magenta());
            }
            Err(e) => {
                println!("{}", format!("❌ Failed to read the input: {}", e).red());
                continue;
            }
        }

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{}", "  ⚠️  Please enter a valid number!".red().bold());
                continue;
            }
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{}", "  ⬇️  Too small!! Try a higher number.".yellow()),
            Ordering::Greater => println!("{}", "  ⬆️  Too big!! Try a lower number.".yellow()),
            Ordering::Equal => {
                println!("{}", "\n**********************************".green().bold());
                println!(
                    "  🎉  You win!! The number was {}.  🎉",
                    secret_number.to_string().green().bold()
                );
                println!("{}", "**********************************".green().bold());
                break;
            }
        }
    }
    println!("{}", "\nThanks for playing! 👋".cyan());
}
