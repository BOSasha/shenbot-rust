pub fn check_banned_words(text: &str, banned_words: &[String]) -> bool {
    let text_lower = text.to_lowercase();
    banned_words.iter().any(|word| text_lower.contains(word))
}