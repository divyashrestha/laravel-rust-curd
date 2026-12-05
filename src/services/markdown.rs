use pulldown_cmark::{Options, Parser, html};

/// Renders Markdown to sanitized HTML safe for display.
///
/// Strips scripts, event handlers, and dangerous attributes to prevent XSS.
pub fn render(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(markdown, options);
    let raw_html = {
        let mut output = String::with_capacity(markdown.len() * 2);
        html::push_html(&mut output, parser);
        output
    };

    ammonia::clean(&raw_html)
}

/// Estimates reading time in whole minutes (minimum 1) from plain text word count.
pub fn reading_time_minutes(markdown: &str) -> u32 {
    let words: usize = markdown.split_whitespace().count();
    // Average reading speed ~200 words per minute.
    (words as f64 / 200.0).ceil().max(1.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_basic_markdown() {
        let html = render("# Hello\n\nSome **bold** text.");
        assert!(html.contains("<h1>"));
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn strips_script_tags() {
        let html = render("<script>alert('xss')</script>Safe text");
        assert!(!html.contains("<script"));
        assert!(html.contains("Safe text"));
    }

    #[test]
    fn strips_event_handlers() {
        let html = render("[click](javascript:alert('xss'))");
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn calculates_reading_time() {
        let short = "one two three";
        assert_eq!(reading_time_minutes(short), 1);

        let long = "word ".repeat(400);
        assert_eq!(reading_time_minutes(&long), 2);
    }
}
