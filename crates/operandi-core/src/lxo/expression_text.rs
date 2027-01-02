//! LXO import: an Expression's formula in Operandi's words. Two functions
//! have the same name in the file and here but not the same result:
//!
//! - `mod(a, b)` keeps the sign of `a` in the file. Operandi's `mod` takes
//!   the sign of `b`; its `fmod` keeps the sign of `a`.
//! - `log(a)` is the natural logarithm in the file and base 10 here, where
//!   the natural one is `ln`.

/// The file's function names that mean something else here, and Operandi's
/// name for what they do.
const RENAMED: [(&str, &str); 2] = [("mod", "fmod"), ("log", "ln")];

/// `formula` with each function of [`RENAMED`] under Operandi's name. Only
/// a whole word followed by `(` is a function.
pub(super) fn in_operandi_words(formula: &str) -> String {
    let mut out = String::with_capacity(formula.len());
    let mut rest = formula;
    while let Some(start) = rest.find(is_word) {
        let (before, word_on) = rest.split_at(start);
        let end = word_on.find(|c| !is_word(c)).unwrap_or(word_on.len());
        let (word, after) = word_on.split_at(end);
        out.push_str(before);
        let called = after.trim_start().starts_with('(');
        let renamed = RENAMED.iter().find(|(file, _)| called && *file == word);
        out.push_str(renamed.map_or(word, |(_, here)| here));
        rest = after;
    }
    out.push_str(rest);
    out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::in_operandi_words;

    #[test]
    fn only_whole_function_names_change() {
        for (file, here) in [
            ("mod(A, B)", "fmod(A, B)"),
            ("7 * mod (A - 4, 9)\n", "7 * fmod (A - 4, 9)\n"),
            ("log(mod(A, log(B)))", "ln(fmod(A, ln(B)))"),
            (
                "log10(A) + log2(B) + fmod(A, B)",
                "log10(A) + log2(B) + fmod(A, B)",
            ),
            ("mod + log", "mod + log"),
            ("", ""),
        ] {
            assert_eq!(in_operandi_words(file), here);
        }
    }
}
