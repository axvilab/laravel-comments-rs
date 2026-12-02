#![cfg(feature = "markdown")]

use laravel_comments::markdown::to_html;

#[test]
fn renders_markdown() {
    assert_eq!(
        to_html("**bold** _it_ ~~gone~~"),
        "<p><strong>bold</strong> <em>it</em> <del>gone</del></p>\n"
    );
    assert_eq!(
        to_html("[site](https://example.com)"),
        "<p><a href=\"https://example.com\" rel=\"nofollow ugc noopener noreferrer\">site</a></p>\n"
    );
    assert!(to_html("```\nlet x = 1;\n```").contains("<pre><code>let x = 1;\n</code></pre>"));
    assert!(to_html("> quoted").contains("<blockquote>"));
}

/// Every way to sneak script or a request into the page comes out inert.
#[test]
fn renders_no_script_or_requests() {
    let attacks = [
        "<script>alert(1)</script>",
        "<img src=x onerror=alert(1)>",
        "<a href=\"javascript:alert(1)\">x</a>",
        "[x](javascript:alert(1))",
        "[x](JaVaScRiPt:alert(1))",
        "[x](data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==)",
        "[x](vbscript:msgbox(1))",
        "![x](https://tracker.example/pixel.gif)",
        "![x](javascript:alert(1))",
        "<iframe src=\"https://evil.example\"></iframe>",
        "<svg onload=alert(1)>",
        "<style>body{display:none}</style>",
        "<div style=\"background:url(javascript:alert(1))\">x</div>",
        "<a href=\"https://ok.example\" onclick=\"alert(1)\">x</a>",
        "[x](https://ok.example \"title\" onmouseover=alert(1))",
        "<form action=\"https://evil.example\"><input name=x></form>",
        "<meta http-equiv=\"refresh\" content=\"0;url=https://evil.example\">",
        "<<script>script>alert(1)<</script>/script>",
        "&lt;script&gt;alert(1)&lt;/script&gt;",
        "<details open ontoggle=alert(1)>",
    ];
    for attack in attacks {
        let html = to_html(attack).to_lowercase();
        // Text comes out escaped (`&lt;`), so every `<` in the output opens a real tag.
        for tag in tags(&html) {
            let name = tag
                .trim_start_matches(['<', '/'])
                .split([' ', '>'])
                .next()
                .unwrap_or_default();
            assert!(
                ["a", "p", "code", "pre", "em", "strong", "del", "blockquote"].contains(&name),
                "{attack:?} rendered the tag {tag:?}"
            );
            for forbidden in ["javascript:", "vbscript:", "data:", "on", "style=", "src="] {
                let attribute = if forbidden == "on" { " on" } else { forbidden };
                assert!(
                    !tag.contains(attribute),
                    "{attack:?} rendered {tag:?}, which has {forbidden:?}"
                );
            }
        }
    }
}

/// The tags in `html`, from `<` to `>`.
fn tags(html: &str) -> Vec<&str> {
    let mut tags = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        let end = rest[start..].find('>').map_or(rest.len(), |end| start + end + 1);
        tags.push(&rest[start..end]);
        rest = &rest[end..];
    }
    tags
}

#[test]
fn raw_html_shows_as_text() {
    assert_eq!(to_html("<b>hi</b>"), "<p>&lt;b&gt;hi&lt;/b&gt;</p>\n");
}
