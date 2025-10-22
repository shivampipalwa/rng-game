# ✨ Guessing Game\!

A simple, colorful command-line interface (CLI) game written in **Rust**. Challenge yourself to guess the secret number between 1 and 100\!

## 🚀 Getting Started

### Prerequisites

You need to have **Rust** installed on your system.

### Installation & Run

1. **Clone the repository** (if hosted on GitHub/GitLab):

   ```bash
   git clone https://github.com/shivampipalwa/rng-game.git
   cd guessing-game
   ```

2. **Run the game** directly:

   ```bash
   cargo run
   ```

## 🎮 How to Play

1. The game selects a **random secret number** between 1 and 100.
2. Enter your guess at the prompt.
3. The game will give you feedback in color:
   -  **Yellow** (⬇️ or ⬆️): Your guess was too low or too high.
   -  **Red** (⚠️): You entered invalid input (not a number).
   -  **Green** (🎉): You guessed the number correctly\!

---

## 💻 Code

The core logic is contained in `main.rs`, using the **`rand`** crate for number generation and the **`colored`** crate for all the terminal formatting and colors.

---

## 🔗 Built With

-  [**Rust**](https://www.rust-lang.org/) - The programming language
-  [**rand**](https://crates.io/crates/rand) - For generating the secret number
-  [**colored**](https://crates.io/crates/colored) - For beautiful terminal output

---
