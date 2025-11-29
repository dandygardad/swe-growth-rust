use std::io;

fn check_palindrome(words: &str) -> String {
    // convert the word to lowercase
    let words_to_lower = words.to_lowercase();

    // check if thew
    if words_to_lower == words_to_lower.chars().rev().collect::<String>() {
        return format!("Yes, the words ({}) are palindrome", words);
    } else {
        return format!("Yes, the words ({}) are not palindrome", words);
    }
}

fn main() {
    println!("== WELCOME TO PALINDROME CHECKER ==");

    while true {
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
