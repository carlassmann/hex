//! Joins the texts of a long clip's fixed-length chunks.
//!
//! A chunk cut mid-sentence makes the model close its text with a period, so
//! the joined transcript read "so zu konfigurieren. dass dabei". When the next
//! chunk continues in lowercase, the sentence did not end there.

/// Abbreviations whose period is part of the word, not a sentence end.
const ABBREVIATIONS: &[&str] = &[
    "usw", "bzw", "etc", "ca", "vs", "evtl", "ggf", "inkl", "zzgl", "nr", "dr", "mr", "mrs", "ms",
    "st", "vgl", "sog", "z", "u", "d", "o",
];

pub(crate) fn join_chunk_texts(texts: &[String]) -> String {
    let mut joined = String::new();
    for text in texts {
        if !joined.is_empty() {
            if continues_in_lowercase(text) {
                drop_seam_period(&mut joined);
            }
            joined.push(' ');
        }
        joined.push_str(text);
    }
    joined
}

fn continues_in_lowercase(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_lowercase)
}

fn drop_seam_period(joined: &mut String) {
    let Some(before_period) = joined.strip_suffix('.') else {
        return;
    };
    if before_period.ends_with('.') {
        return;
    }
    let last_word = before_period
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default();
    if is_abbreviation(last_word) {
        return;
    }
    joined.pop();
}

fn is_abbreviation(word: &str) -> bool {
    word.contains('.') || ABBREVIATIONS.contains(&word.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn join(texts: &[&str]) -> String {
        join_chunk_texts(
            &texts
                .iter()
                .map(|text| text.to_string())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn a_lowercase_continuation_removes_the_seam_period() {
        assert_eq!(
            join(&["die Sensoren so zu konfigurieren.", "dass dabei auch"]),
            "die Sensoren so zu konfigurieren dass dabei auch"
        );
        assert_eq!(
            join(&["so it can be deployed.", "on Cloudflare"]),
            "so it can be deployed on Cloudflare"
        );
    }

    #[test]
    fn a_new_sentence_keeps_its_period() {
        assert_eq!(join(&["Das passt.", "Und dann"]), "Das passt. Und dann");
    }

    #[test]
    fn abbreviations_ellipses_and_other_marks_are_kept() {
        assert_eq!(
            join(&["Assets, Testcases usw.", "kannst du"]),
            "Assets, Testcases usw. kannst du"
        );
        assert_eq!(join(&["richtig K.O.", "von den"]), "richtig K.O. von den");
        assert_eq!(join(&["und dann...", "weiter"]), "und dann... weiter");
        assert_eq!(join(&["Wirklich?", "ja"]), "Wirklich? ja");
    }

    #[test]
    fn single_and_empty_inputs_join_as_before() {
        assert_eq!(join(&[]), "");
        assert_eq!(join(&["Nur ein Stück."]), "Nur ein Stück.");
    }
}
