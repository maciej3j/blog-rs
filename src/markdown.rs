use pulldown_cmark::{Options, Parser, html};

pub fn slugify(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut last_was_dash = false;

    for ch in title.trim().to_lowercase().chars() {
        let mapped = match ch {
            'ą' => Some('ą'),
            'ć' => Some('ć'),
            'ę' => Some('ę'),
            'ł' => Some('ł'),
            'ń' => Some('ń'),
            'ó' => Some('ó'),
            'ś' => Some('ś'),
            'ź' | 'ż' => Some('z'),
            c if c.is_ascii_alphanumeric() => Some(c),
            _ => None,
        };

        match mapped {
            Some(c) => {
                slug.push(c);
                last_was_dash = false;

            },
            None if !last_was_dash && !slug.is_empty() => {
                slug.push('-');
                last_was_dash = true;
            }
            _ => {}
        }
    }
    if slug.ends_with('-') {
        slug.pop();
    }
    slug

}
pub struct ParsedPostFile {
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub published: bool,
    pub content_md: String,
    pub content_html: String,
}

pub fn parse_markdown_file(raw: &str) -> Result<ParsedPostFile, String> {
    let stripped = raw.trim_start().strip_prefix("---").ok_or("Missing opener '---'")?;
    let (frontmatter, body) = stripped.split_once("\n---").ok_or("Missing closing '---'")?;

    let mut title = None;
    let mut slug = None;

    let mut summary = String::new();
    let mut published = false;
    for line in frontmatter.lines() {
        let Some((key, val)) = line.split_once(":") else {continue};
        let key = key.trim();
        let val = val.trim().trim_matches('"');

        match key {
            "title"=> title = Some (val.to_string()),
            "slug" => slug = Some(val.to_string()),
            "summary" => summary = val.to_string(),
            "published" => published = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    let title = title.ok_or("Missing 'title'")?;
    let slug = slug.unwrap_or_else(|| slugify(&title));
    let content_md = body.trim().to_string();
    let content_html = render_markdown(&content_md);
    Ok(ParsedPostFile {
        title, slug, summary, published, content_md, content_html
    })
}

pub fn render_markdown(md: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(md, options);

    let mut unsafe_html = String::new();
    html::push_html(&mut unsafe_html, parser);
    ammonia::clean(&unsafe_html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_markdown_and_strips_xss() {
        let input = "# Welcome\n This is **bold** text.\n<script>alert('xss')</script>";
        let output = render_markdown(input);

        assert!(output.contains("<h1>Welcome</h1>"));
        assert!(output.contains("<strong>bold</strong>"));
        assert!(!output.contains("<script>"));

    }
}
