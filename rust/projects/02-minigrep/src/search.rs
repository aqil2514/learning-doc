pub fn search_text<'a>(full_text: &'a str, word: &str, ignore_case: bool) -> Vec<(usize, &'a str)> {
    let formatted_word = if ignore_case {
        word.to_lowercase()
    } else {
        String::from(word)
    };

    let lines = full_text.lines();
    let mut result: Vec<(usize, &str)> = Vec::new();

    for (i, line) in lines.enumerate() {
        let formatted_line = if ignore_case {
            line.to_lowercase()
        } else {
            String::from(line)
        };

        if formatted_line.contains(&formatted_word) {
            result.push((i + 1, line));
        };
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::file;

    use super::*;

    #[test]
    fn correct_row() {
        let full_text = file::read_file("catatan.txt").unwrap();

        let text = search_text(&full_text, "rust", false);

        let expected_vec: Vec<(usize, &str)> = vec![
            (2, "Hari ini aku mulai belajar rust lagi."),
            (3, "Compiler rust cerewet, tapi pesannya membantu."),
            (9, "Kata trust juga mengandung rust, lho."),
        ];

        assert_eq!(text, expected_vec)
    }

    #[test]
    fn not_found() {
        let full_text = file::read_file("catatan.txt").unwrap();
        let text = search_text(&full_text, "rustxx", false);

        assert!(text.is_empty())
    }

    #[test]
    fn ignore_case() {
        const TEKS: &str = "\
        belajar rust\n\
        Rust itu seru\n\
        RUST huruf besar\n\
        belajar python";

        let text1 = search_text(TEKS, "Rust", false);
        let text2 = search_text(TEKS, "rUsT", true);

        assert_eq!(text1, vec![(2, "Rust itu seru")]);
        assert_eq!(
            text2,
            vec![
                (1, "belajar rust"),
                (2, "Rust itu seru"),
                (3, "RUST huruf besar")
            ]
        );
    }
}
