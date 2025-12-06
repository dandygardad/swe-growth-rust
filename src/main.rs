use std::io;

use crate::helper::check_palindrome::check_palindrome;

mod helper;

fn main() {
    println!("== WELCOME TO PALINDROME CHECKER ==");

    // Set to infinite loop, after get the result, user keep input it until type '\exit'
    loop {
        let mut words = String::new();
        println!("Enter words to check if palindrome (type '\\exit' for exit):");
        io::stdin()
            .read_line(&mut words)
            .expect("Failed to read the words, please try again");

        // Trim the words
        let words = words.trim();

        if words == "\\exit" {
            break;
        }
        println!("\nHere's the result: {}", check_palindrome(words));
        println!("\n================================\n");
    }

    println!("\n\n=== Thanks for using this app! ===")
}
