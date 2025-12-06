/// Check Palindrome function used to check
/// if the string forward and reverse are same
pub fn check_palindrome(words: &str) -> String {
    // convert the word to lowercase
    let words_to_lower = words.to_lowercase();

    if words_to_lower == words_to_lower.chars().rev().collect::<String>() {
        return format!("Yes, the words ({}) are palindrome", words);
    } else {
        return format!("No, the words ({}) are not palindrome", words);
    }
}
