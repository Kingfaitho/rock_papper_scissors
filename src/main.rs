use std::io;
use rand::Rng;

fn main() {
    println!("🎮 Welcome to Rock-Paper-Scissors!");
    println!("Instructions: Type 'rock', 'paper', or 'scissors' to play. Type 'exit' to quit.");

    loop {
        println!("\n🗿📄✂️ Make your choice");

        let user_choice = get_user_choice();
        if user_choice == "exit" {
            println!("👋 Thanks for playing! Goodbye!");
            break;
        }

        let computer_choice = get_computer_choice();
        println!("💻 Computer chose: {}", computer_choice);

        match determine_winner(&user_choice, &computer_choice) {
            GameResult::Win => println!("🏆 You win!"),
            GameResult::Lose => println!("💥 You lose!"),
            GameResult::Tie => println!("🤝 It's a tie!"),
        }
    }
}

/// Reads and validates user input
fn get_user_choice() -> String {
    let mut choice = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("❌ Failed to read line");

    let choice = choice.trim().to_lowercase();
    match choice.as_str() {
        "rock" | "paper" | "scissors" | "exit" => choice,
        _ => {
            println!("❌ Invalid choice. Please enter 'rock', 'paper', 'scissors', or 'exit'.");
            get_user_choice()
        }
    }
}

/// Generates a random choice for the computer
fn get_computer_choice() -> String {
    let choices = ["rock", "paper", "scissors"];
    let index = rand::thread_rng().gen_range(0..choices.len());
    choices[index].to_string()
}

/// Enumeration for game result
enum GameResult {
    Win,
    Lose,
    Tie,
}

/// Determines the game outcome
fn determine_winner(user: &str, computer: &str) -> GameResult {
    match (user, computer) {
        ("rock", "scissors") => GameResult::Win,
        ("paper", "rock") => GameResult::Lose,
        ("scissors", "paper") => GameResult::Win,
        (a,b) if a == b => GameResult::Tie,
        _ => GameResult::Lose,
       
    }   
}