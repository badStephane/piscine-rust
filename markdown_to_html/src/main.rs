use markdown_to_html::*;
fn main() {
    const EXAMPLE: &str = "# This is a nice converter

 ## It handle *all* titles

## From # to ### with no problems

### With attention to details ;)
###With attention to details ;)

> Blockquotes are handled too
>if well formatted of course

And **bold** and *italics* of course work as well.

****

**bold on
multiple
lines
also**";

    println!("{}", markdown_to_html(EXAMPLE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subject_example() {
        const EXAMPLE: &str = "# This is a nice converter

 ## It handle *all* titles

## From # to ### with no problems

### With attention to details ;)
###With attention to details ;)

> Blockquotes are handled too
>if well formatted of course

And **bold** and *italics* of course work as well.

****

**bold on
multiple
lines
also**";

        const EXPECTED: &str = "<h1>This is a nice converter</h1>\n\n<h2>It handle <em>all</em> titles</h2>\n\n<h2>From # to ### with no problems</h2>\n\n<h3>With attention to details ;)</h3>\n###With attention to details ;)\n\n<blockquote>Blockquotes are handled too</blockquote>\n>if well formatted of course\n\nAnd <strong>bold</strong> and <em>italics</em> of course work as well.\n\n<strong></strong>\n\n<strong>bold on\nmultiple\nlines\nalso</strong>";

        assert_eq!(markdown_to_html(EXAMPLE), EXPECTED);
    }

    #[test]
    fn test_titles() {
        const EXAMPLE: &str = "# first title\n## second title\n### third title\n\n#not valid title\n # valid title with no new line\n";
        const EXPECTED: &str = "<h1>first title</h1>\n<h2>second title</h2>\n<h3>third title</h3>\n\n#not valid title\n <h1>valid title with no new line</h1>\n";

        assert_eq!(markdown_to_html(EXAMPLE), EXPECTED);
    }

    #[test]
    fn test_strong_italic() {
        const EXAMPLE: &str = "**bold** and *italic* text\n## Nested in ** a title ** element *do work*\n";
        const EXPECTED: &str = "<strong>bold</strong> and <em>italic</em> text\n<h2>Nested in <strong> a title </strong> element <em>do work</em></h2>\n";

        assert_eq!(markdown_to_html(EXAMPLE), EXPECTED);
    }
}
