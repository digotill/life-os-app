//! Reads the two kinds of news feed, RSS and Atom, without trusting them: a broken one gives the entries that are whole.

use super::net::{self, link, plain, unescape};
use chrono::{DateTime, FixedOffset};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry { pub title: String, pub link: String, /** the text as it came, with its markup */ pub body: String, pub at: Option<DateTime<FixedOffset>> }

impl Entry {
    pub fn text(&self, max: usize) -> String { plain(&self.body, max) }
}

const MOST: usize = 120;

/// What stands in the first `<tag …>…</tag>`, with `<![CDATA[` and `&lt;` taken away.
pub fn field(block: &str, tag: &str) -> Option<String> {
    let inner = &block[open(block, tag)?.1..];
    let inner = inner.split_once(&format!("</{tag}>"))?.0.trim();
    Some(match inner.strip_prefix("<![CDATA[") { Some(c) => c.split("]]>").next().unwrap_or(c).to_string(), None => unescape(inner) })
}

/// Where `<tag` starts and where its `>` ends; `<title>` is not `<titles>`.
fn open(s: &str, tag: &str) -> Option<(usize, usize)> {
    let want = format!("<{tag}");
    let mut from = 0;
    while let Some(i) = s[from..].find(&want) {
        let at = from + i;
        let after = at + want.len();
        if s[after..].starts_with(['>', ' ', '\n', '\r', '\t', '/']) { return Some((at, after + s[after..].find('>')? + 1)); }
        from = after;
    }
    None
}

/// The value of an attribute in the first `<tag …>` that has it.
pub fn attr(block: &str, tag: &str, name: &str) -> Option<String> {
    let mut rest = block;
    while let Some((a, b)) = open(rest, tag) {
        let head = &rest[a..b];
        for q in ['"', '\''] {
            if let Some((_, r)) = head.split_once(&format!(" {name}={q}")) && let Some((v, _)) = r.split_once(q) { return Some(unescape(v)); }
        }
        rest = &rest[b..];
    }
    None
}

/// The link of an Atom entry: the page itself, not its editor or its files.
fn atom_link(block: &str) -> Option<String> {
    let mut rest = block;
    while let Some((a, b)) = open(rest, "link") {
        let head = &rest[a..b];
        if !head.contains("rel=") || head.contains("rel=\"alternate\"") { return attr(head, "link", "href"); }
        rest = &rest[b..];
    }
    None
}

pub fn date(s: &str) -> Option<DateTime<FixedOffset>> {
    let s = s.trim();
    DateTime::parse_from_rfc3339(s).or_else(|_| DateTime::parse_from_rfc2822(s)).ok()
        .or_else(|| DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%z").ok())
        .or_else(|| DateTime::parse_from_rfc2822(&s.replace(" UTC", " +0000").replace(" BRT", " -0300")).ok())
        .filter(net::sane)
}

/// The entries in the order of the feed. One without a title or a good link is left out.
pub fn entries(xml: &str) -> Vec<Entry> {
    let tag = if open(xml, "item").is_some() { "item" } else { "entry" };
    let end = format!("</{tag}>");
    let mut out = vec![];
    let mut rest = xml;
    while let Some((_, b)) = open(rest, tag) {
        let Some((block, after)) = rest[b..].split_once(&end) else { break };
        rest = after;
        let title = plain(&field(block, "title").unwrap_or_default(), 300);
        let url = field(block, "link").filter(|l| !l.is_empty()).or_else(|| atom_link(block)).and_then(|l| link(&l));
        if let (false, Some(link)) = (title.is_empty(), url) {
            let body = ["content:encoded", "description", "content", "summary"].iter().filter_map(|t| field(block, t)).max_by_key(String::len).unwrap_or_default();
            let at = ["pubDate", "published", "updated", "dc:date"].iter().find_map(|t| date(&field(block, t)?));
            out.push(Entry { title, link, body, at });
        }
        if out.len() == MOST { break; }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_kinds_of_feed_are_read() {
        let rss = r#"<?xml version="1.0"?><rss><channel><title>The channel</title><link>https://a.example/</link>
<item><title><![CDATA[Tom & Jerry]]></title><link>https://a.example/1?x=1&amp;y=2</link><description>&lt;p&gt;One &amp;amp; two&lt;/p&gt;</description><pubDate>Tue, 22 Dec 2026 06:05:00 GMT</pubDate></item>
<item><title>No link</title></item>
<item><title>Bad link</title><link>javascript:alert(1)</link></item>
<item><title>Second</title><link>
 https://a.example/2 </link><pubDate>Tue, 22 Dec 2026 04:05:00 -0300</pubDate></item></channel></rss>"#;
        let e = entries(rss);
        assert_eq!(e.iter().map(|e| (e.title.as_str(), e.link.as_str())).collect::<Vec<_>>(), [("Tom & Jerry", "https://a.example/1?x=1&y=2"), ("Second", "https://a.example/2")]);
        assert_eq!(e[0].text(50), "One & two");
        assert_eq!(e[1].at.unwrap() - e[0].at.unwrap(), chrono::TimeDelta::hours(1));
        let atom = r#"<feed><title>Releases</title><link rel="self" href="https://a.example/feed"/><entry><id>x</id><updated>2026-12-20T10:00:00Z</updated>
<link rel="edit" href="https://a.example/edit"/><link rel="alternate" type="text/html" href="https://a.example/v2"/><title>v2.0.1</title><content type="html">&lt;ul&gt;&lt;li&gt;Faster&lt;/li&gt;&lt;/ul&gt;</content></entry></feed>"#;
        let e = entries(atom);
        assert_eq!((e.len(), e[0].title.as_str(), e[0].link.as_str(), e[0].text(50).as_str()), (1, "v2.0.1", "https://a.example/v2", "Faster"));
        assert_eq!(attr("<item><media:thumbnail width=\"240\" url=\"https://a.example/a.jpg\"/></item>", "media:thumbnail", "url").as_deref(), Some("https://a.example/a.jpg"));
    }

    #[test]
    fn a_broken_feed_gives_what_is_whole() {
        for bad in ["", "<html><body>busy</body></html>", "<item", "<item>", "<item><title>x", "<item><title>ação</title><link>https://a.example/</link>", "<rss><channel></channel></rss>", "{\"a\":1}"] { assert!(entries(bad).is_empty(), "{bad}"); }
        let cut = "<rss><item><title>Whole</title><link>https://a.example/1</link></item><item><title>Half</title><li";
        assert_eq!(entries(cut).len(), 1);
        let many = "<item><title>x</title><link>https://a.example/1</link></item>".repeat(500);
        assert_eq!(entries(&many).len(), MOST);
        assert_eq!(date("soon"), None);
    }
}
