//! Une lecture simple du HTML produit par le générateur, pour le vérifier.

/// Une balise ouvrante.
#[derive(Clone, Debug, Default)]
pub struct Tag {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    /// Le contenu brut d'un `<script>` ou d'un `<style>`.
    pub raw: String,
}

impl Tag {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Les balises ouvrantes d'un document, dans l'ordre.
pub fn tags(html: &str) -> Vec<Tag> {
    let mut found = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        if let Some(comment) = rest.strip_prefix("!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
            continue;
        }
        if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let (mut tag, after) = tag(rest);
        rest = after;
        if matches!(tag.name.as_str(), "script" | "style") {
            let end = rest.find(&format!("</{}", tag.name)).unwrap_or(rest.len());
            tag.raw = rest[..end].to_owned();
            rest = &rest[end..];
        }
        found.push(tag);
    }
    found
}

/// Lit une balise après son `<` et rend la suite du document.
fn tag(text: &str) -> (Tag, &str) {
    let end = text
        .find(|c: char| c.is_whitespace() || matches!(c, '>' | '/'))
        .unwrap_or(text.len());
    let mut tag = Tag {
        name: text[..end].to_ascii_lowercase(),
        ..Tag::default()
    };
    let mut rest = &text[end..];
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        if rest.is_empty() {
            return (tag, rest);
        }
        if let Some(after) = rest.strip_prefix('>') {
            return (tag, after);
        }
        // Un `=` isolé compte comme un nom : la lecture avance toujours.
        let first = rest.chars().next().map_or(0, char::len_utf8);
        let end = rest[first..]
            .find(|c: char| c.is_whitespace() || matches!(c, '=' | '>' | '/'))
            .map_or(rest.len(), |i| i + first);
        let name = rest[..end].to_ascii_lowercase();
        rest = &rest[end..];
        let mut value = "";
        if let Some(after) = rest.trim_start().strip_prefix('=') {
            let after = after.trim_start();
            let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''));
            (value, rest) = match quote {
                Some(quote) => after[1..].split_once(quote).unwrap_or((&after[1..], "")),
                None => {
                    let end = after
                        .find(|c: char| c.is_whitespace() || c == '>')
                        .unwrap_or(after.len());
                    after.split_at(end)
                }
            };
        }
        tag.attributes.push((name, unescape(value)));
    }
}

/// Le texte d'une valeur échappée.
fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags_and_attributes() {
        let html = "<!DOCTYPE html><!-- <b> --><a href=\"/x?a=1&amp;b=2\" hidden title='a > b'>x</a><br/><img alt=x>";
        let tags = tags(html);
        let names: Vec<&str> = tags.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["a", "br", "img"]);
        assert_eq!(tags[0].attribute("href"), Some("/x?a=1&b=2"));
        assert_eq!(tags[0].attribute("hidden"), Some(""));
        assert_eq!(tags[0].attribute("title"), Some("a > b"));
        assert_eq!(tags[2].attribute("alt"), Some("x"));
    }

    #[test]
    fn scripts_are_not_parsed_as_html() {
        let tags = tags("<script>if (a<b) {}</script><p>x</p>");
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].raw, "if (a<b) {}");
    }

    #[test]
    fn malformed_html_ends() {
        for html in ["<a", "<a =", "<a href=\"x", "<é", "<a é", "<script>"] {
            tags(html);
        }
    }
}
