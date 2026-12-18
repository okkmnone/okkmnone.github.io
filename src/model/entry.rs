//! An article row, with display metadata derived from its URL filename.
//!
//! URL filenames look like `NNN--mon-dd-yyyy--slug[--model[--effort]].html`.

/// Words kept lower-case inside a title (unless they come first).
const SMALL_WORDS: [&str; 18] = [
    "a", "an", "the", "and", "or", "but", "nor", "so", "yet", "at", "by", "for", "in", "of", "on",
    "to", "up", "as",
];

/// Recognised trailing "effort" fields of the model tag.
const EFFORTS: [&str; 4] = ["low", "medium", "high", "max"];

/// One row of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Relative URL from the HTML article index.
    pub href: String,
    /// Human title, e.g. `A Walk to the Harbor`.
    pub title: String,
    /// Display date, e.g. `Sep 27, 2026`.
    pub date: String,
    /// Model tag, e.g. `gpt-6-astra · max`; empty when the name has none.
    pub tag: String,
}

impl Entry {
    /// Derives display metadata from an article URL filename (test helper).
    #[cfg(test)]
    pub fn parse(href: &str) -> Self {
        Self::from_parts(href, None)
    }

    /// Parses an article link, retaining the anchor text as its display title.
    pub fn from_link(href: &str, title: &str) -> Self {
        Self::from_parts(href, Some(title))
    }

    fn from_parts(href: &str, anchor_title: Option<&str>) -> Self {
        let stem = href
            .strip_suffix(".html")
            .or_else(|| href.strip_suffix(".htm"))
            .unwrap_or(href);
        // The first field is the zero-padded sequence number, which is not displayed.
        let mut fields = stem.split("--").skip(1);
        let date = format_date(fields.next().unwrap_or_default());
        let slug = fields.next().unwrap_or_default();
        let title = anchor_title
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map_or_else(|| title_case(slug), str::to_owned);
        let tag = model_tag(fields.collect());
        Self {
            href: href.to_owned(),
            title,
            date,
            tag,
        }
    }
}

/// Upper-cases the first character.
fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |head| {
        head.to_uppercase().chain(chars).collect()
    })
}

/// `aug-23-2026` -> `Aug 23, 2026`.
fn format_date(raw: &str) -> String {
    let mut parts = raw.split('-');
    let month = parts.next().unwrap_or_default();
    let day = parts.next().unwrap_or_default();
    let year = parts.next().unwrap_or_default();
    format!("{} {day}, {year}", capitalize(month))
}

/// `a-walk-to-the-harbor` -> `A Walk to the Harbor`.
fn title_case(slug: &str) -> String {
    slug.split('-')
        .enumerate()
        .map(|(i, word)| {
            if i > 0 && SMALL_WORDS.contains(&word) {
                word.to_owned()
            } else {
                capitalize(word)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Joins the model fields; a recognised trailing effort is split off with a `·`.
fn model_tag(mut fields: Vec<&str>) -> String {
    let effort = fields
        .last()
        .copied()
        .filter(|last| EFFORTS.contains(last))
        .and_then(|_| fields.pop());
    let model = fields.join(" ");
    match effort {
        Some(effort) => format!("{model} · {effort}"),
        None => model,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_entry() {
        let e = Entry::parse("003--sep-27-2026--a-walk-to-the-harbor.html");
        assert_eq!(e.date, "Sep 27, 2026");
        assert_eq!(e.title, "A Walk to the Harbor");
        assert_eq!(e.tag, "");
    }

    #[test]
    fn recognised_effort_is_split_off() {
        let e = Entry::parse("004--sep-23-2026--linux-distro--gpt-6-astra--max.html");
        assert_eq!(e.title, "Linux Distro");
        assert_eq!(e.tag, "gpt-6-astra · max");
    }

    #[test]
    fn unrecognised_effort_stays_in_the_model() {
        // `xhigh` is not in EFFORTS, exactly as in the original JavaScript.
        let e = Entry::parse("008--nov-12-2026--rust-1.100.0--grok-4.7--xhigh.html");
        assert_eq!(e.title, "Rust 1.100.0");
        assert_eq!(e.tag, "grok-4.7 xhigh");
    }

    #[test]
    fn model_without_effort() {
        let e = Entry::parse(
            "005--sep-30-2026--binary-distribution-trade-off-analysis--claude-opus-4-7.html",
        );
        assert_eq!(e.title, "Binary Distribution Trade Off Analysis");
        assert_eq!(e.tag, "claude-opus-4-7");
    }

    #[test]
    fn small_words_stay_lower_case_except_first() {
        assert_eq!(title_case("the-end-of-an-era"), "The End of an Era");
    }

    #[test]
    fn htm_suffix_is_accepted() {
        let e = Entry::parse("001--aug-23-2026--x.htm");
        assert_eq!(e.title, "X");
    }
}
