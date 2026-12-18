//! Article metadata parsed from the HTML host page at compile time.

use crate::model::entry::Entry;

/// Everything the book displays that isn't derived from code.
#[derive(Debug)]
pub struct Content {
    /// Article rows extracted from the source HTML.
    pub articles: Vec<Entry>,
    /// Epigraphs shown under the title.
    pub epigraphs: &'static [&'static str],
}

/// The HTML page is the single source of truth for article links and titles.
const HTML: &str = include_str!("../../index.html");

/// Epigraphs are application copy, not article metadata.
const EPIGRAPHS: &[&str] = &[
    "We write to taste life twice. — Anaïs Nin",
    "The unexamined life is not worth living. — Socrates",
    "Old pond — a frog jumps in; the sound of water. — Bashō",
    "What is essential is invisible to the eye. — Saint-Exupéry",
    "In all things of nature there is something of the marvelous. — Aristotle",
    "Fall seven times, stand up eight. — Japanese proverb",
    "No one steps into the same river twice. — Heraclitus",
    "Everything flows, nothing stands still. — Heraclitus",
    "The journey of a thousand miles begins with a single step. — Laozi",
    "Muddy water, let stand — it becomes clear. — Laozi",
    "Do your work, then step back; the only path to serenity. — Laozi",
    "When the wind changes, some build walls; others build windmills. — Proverb",
    "Not all those who wander are lost. — Tolkien",
    "The world is a book; those who do not travel read only one page. — Augustine",
    "We travel not to escape life, but for life not to escape us. — Anonymous",
    "Wherever you go, go with all your heart. — Confucius",
    "Everything has beauty, but not everyone sees it. — Confucius",
    "The obstacle is the way. — Marcus Aurelius",
    "You could leave life right now; let that determine what you do and say. — Marcus Aurelius",
    "He who has a why to live can bear almost any how. — Nietzsche",
    "In the depths of winter, I finally learned that within me lay an invincible summer. — Camus",
    "Freedom is what you do with what has been done to you. — Sartre",
    "One must imagine Sisyphus happy. — Camus",
    "Better a diamond with a flaw than a pebble without. — Confucius",
    "The bamboo that bends is stronger than the oak that resists. — Japanese proverb",
    "Sit quietly, doing nothing; spring comes, and the grass grows by itself. — Zen proverb",
    "Before enlightenment: chop wood, carry water. After: chop wood, carry water. — Zen proverb",
    "The best time to plant a tree was twenty years ago; the second-best time is now. — Chinese proverb",
    "A fallen blossom returned to the bough — it was a butterfly. — Moritake",
    "It is not that we have a short time to live, but that we waste much of it. — Seneca",
    "Begin at once to live, and count each separate day as a separate life. — Seneca",
    "Luck is what happens when preparation meets opportunity. — Seneca",
    "Reality is merely an illusion, albeit a very persistent one. — Einstein",
    "Imagination is more important than knowledge. — Einstein",
    "Simplicity is the ultimate sophistication. — Leonardo da Vinci",
    "Less, but better. — Dieter Rams",
    "Perfection is achieved when there is nothing left to take away. — Saint-Exupéry",
    "In the beginner's mind there are many possibilities; in the expert's mind there are few. — Shunryu Suzuki",
    "Study the past if you would define the future. — Confucius",
    "The wind howls, but the mountain stays still. — Japanese proverb",
    "A room without books is like a body without a soul. — Cicero",
    "Somewhere, something incredible is waiting to be known. — Carl Sagan",
    "Look up at the stars and not down at your feet. — Hawking",
    "Time flies over us, but leaves its shadow behind. — Nathaniel Hawthorne",
    "Do not spoil what you have by desiring what you have not; remember that what you now have was once only a hoped-for thing. — Epicurus",
    "Genius is one percent inspiration, ninety-nine percent perspiration. — Edison",
    "Peace comes from within; do not seek it without. — Buddha",
    "If I have seen further, it is by standing on the shoulders of giants. — Newton",
    "The best mirror is an old friend. — Japanese proverb",
    "Know thyself. — Delphic maxim",
];

impl Content {
    /// Parses article anchors from the HTML host page.
    ///
    /// # Panics
    ///
    /// Panics when the article-index container is missing or malformed.
    pub fn load() -> Self {
        let articles = parse_article_links(HTML);
        assert!(!articles.is_empty(), "index.html contains no article links");
        Self {
            articles,
            epigraphs: EPIGRAPHS,
        }
    }
}

/// Extracts href and anchor text from the controlled article-index markup.
fn parse_article_links(document: &str) -> Vec<Entry> {
    let marker = "<div id=\"article-index\"";
    let start = document
        .find(marker)
        .expect("index.html is missing #article-index");
    let section = &document[start..];
    let end = section
        .find("</div>")
        .expect("#article-index is missing its closing </div>");
    let mut remaining = &section[..end];
    let mut articles = Vec::new();

    while let Some(anchor_start) = remaining.find("<a ") {
        let after_anchor = &remaining[anchor_start..];
        let opening_end = after_anchor
            .find('>')
            .expect("article anchor has no closing >");
        let opening = &after_anchor[..=opening_end];
        assert!(
            opening.contains("target=\"_blank\""),
            "article links must open in a new tab"
        );
        let href_marker = "href=\"";
        let href_start = opening
            .find(href_marker)
            .map(|index| index + href_marker.len())
            .expect("article anchor is missing href");
        let href_end = opening[href_start..]
            .find('"')
            .map(|index| href_start + index)
            .expect("article anchor href is not quoted");
        let href = opening[href_start..href_end].to_owned();

        let content = &after_anchor[opening_end + 1..];
        let closing = content
            .find("</a>")
            .expect("article anchor is missing </a>");
        let title = content[..closing].trim().to_owned();
        assert!(!title.is_empty(), "article anchor text must not be empty");
        articles.push(Entry::from_link(&href, &title));
        remaining = &content[closing + "</a>".len()..];
    }

    articles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_article_index_is_the_content_source() {
        let content = Content::load();
        assert_eq!(content.articles.len(), 12);
        assert_eq!(
            content.articles[0].href,
            "pages/012--nov-18-2026--vs-code-and-zed-historical-volume-study--gemini-4-carbon--high.html"
        );
        assert_eq!(
            content.articles[0].title,
            "VS Code and Zed Historical Volume Study"
        );
        assert_eq!(content.epigraphs.len(), 50);
    }

    #[test]
    fn article_links_have_nonempty_paths_and_titles() {
        assert!(
            Content::load()
                .articles
                .iter()
                .all(|article| !article.href.trim().is_empty() && !article.title.trim().is_empty())
        );
    }
}
