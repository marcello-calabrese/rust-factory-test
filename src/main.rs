use std::path::Path;
use std::process::ExitCode;
use std::{env, fmt, fs};

#[derive(Debug, PartialEq, Eq)]
struct Counts {
    lines: usize,
    words: usize,
    chars: usize,
}

impl Counts {
    fn of(text: &str) -> Self {
        Self {
            lines: text.lines().count(),
            words: text.split_whitespace().count(),
            chars: text.chars().count(),
        }
    }
}

impl fmt::Display for Counts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "lines: {}, words: {}, chars: {}",
            self.lines, self.words, self.chars
        )
    }
}

fn main() -> ExitCode {
    // args_os: a file name that is not valid Unicode must not panic.
    let mut args = env::args_os().skip(1);
    let (Some(file), None) = (args.next(), args.next()) else {
        eprintln!("Usage: wordcount <FILE>");
        return ExitCode::from(2);
    };

    let path = Path::new(&file);
    match fs::read_to_string(path) {
        Ok(text) => {
            println!("{}", Counts::of(&text));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("wordcount: {}: {err}", path.display());
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str, lines: usize, words: usize, chars: usize) {
        let expected = Counts {
            lines,
            words,
            chars,
        };
        assert_eq!(Counts::of(text), expected, "for {text:?}");
    }

    #[test]
    fn rule_2_last_line_counts_with_or_without_newline() {
        check("one\ntwo\n", 2, 2, 8);
        check("one\ntwo", 2, 2, 7);
        check("\n\n", 2, 0, 2);
    }

    #[test]
    fn rule_3_words_are_runs_of_non_whitespace() {
        check("  a \t b  ", 1, 2, 9);
    }

    #[test]
    fn rule_4_chars_are_unicode_not_bytes() {
        check("perch\u{e9} no", 1, 2, 9);
    }

    #[test]
    fn rule_5_empty_text_is_all_zero() {
        check("", 0, 0, 0);
    }
}
