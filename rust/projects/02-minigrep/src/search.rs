use regex::RegexBuilder;

use crate::errors::AppError;

pub fn search_text<'a>(
    full_text: &'a str,
    pattern: &str,
    ignore_case: bool,
) -> Result<Vec<(usize, &'a str)>, AppError> {
    let regex = RegexBuilder::new(pattern)
        .case_insensitive(ignore_case)
        .build()?;

    let lines = full_text.lines();
    let mut result: Vec<(usize, &str)> = Vec::new();

    for (i, line) in lines.enumerate() {
        if regex.is_match(line) {
            result.push((i + 1, line));
        };
    }

    Ok(result)
}

#[cfg(test)]
mod tests {

    use super::*;

    const TEKS: &str = "\
        belajar rust\n\
        Rust itu seru\n\
        RUST huruf besar\n\
        belajar python";

    #[test]
    fn mengembalikan_teks_kalau_ketemu() {
        let text = search_text(TEKS, "rust", false).unwrap();

        let expected_vec: Vec<(usize, &str)> = vec![(1, "belajar rust")];

        assert_eq!(text, expected_vec)
    }

    #[test]
    fn tidak_mengembalikan_apa_apa_jika_tidak_ketemu() {
        let text = search_text(TEKS, "rustxx", false);

        assert!(text.unwrap().is_empty())
    }

    #[test]
    fn ignore_case_false() {
        let text = search_text(TEKS, "Rust", false);

        assert_eq!(text.unwrap(), vec![(2, "Rust itu seru")]);
    }

    #[test]
    fn ignore_case_true() {
        let text = search_text(TEKS, "rUsT", true);

        assert_eq!(
            text.unwrap(),
            vec![
                (1, "belajar rust"),
                (2, "Rust itu seru"),
                (3, "RUST huruf besar")
            ]
        );
    }
}
