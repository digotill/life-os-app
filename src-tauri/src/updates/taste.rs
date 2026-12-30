//! What the user likes, in their own words (`news_likes`, "music, films, space"). It only puts things first: nothing is left out because of it.

use serde_json::Value;

/// Until they write their own. The page has the same words (`src/lib/updates/topics.ts`), a test holds the two together.
pub const LIKES: &str = "science, space, music, films, design, Windows apps";
const MOST: usize = 12;

pub fn valid(v: &Value) -> bool { v.as_str().is_some_and(|s| s.chars().count() <= 200) }
/// The things they like, each on its own. An empty field: nothing goes first.
pub fn chosen(settings: &Value) -> Vec<String> {
    let v = &settings["news_likes"];
    if valid(v) { v.as_str() } else { Some(LIKES) }.unwrap_or_default().split([',', ';', '\n']).map(|s| super::net::plain(s, 40)).filter(|s| !words(s).is_empty()).take(MOST).collect()
}

/// Words that mean the same in a headline.
const SAME: [&[&str]; 6] = [&["image", "picture", "photo"], &["video", "film", "movie"], &["gym", "fitness", "workout", "exercise"], &["music", "song"], &["voice", "speech"], &["app", "program", "tool"]];

/// The words of a text, small and without the "s" of more than one.
pub fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !["and", "the", "for", "with", "of", "a", "in", "new"].contains(w))
        .map(|w| w.strip_suffix('s').filter(|x| x.len() > 2 && !x.ends_with('s')).unwrap_or(w).to_string()).collect()
}
/// The words to look for on a site: the usual one of those that mean the same.
pub fn ask(like: &str) -> String { words(like).into_iter().map(|w| SAME.iter().find(|s| s.contains(&w.as_str())).map_or(w, |s| s[0].to_string())).collect::<Vec<_>>().join(" ") }
/// The first thing they like that a text is about: all of its words are there, or others that mean the same.
pub fn hit<'a>(likes: &'a [String], text: &str) -> Option<&'a str> {
    let have = words(text);
    likes.iter().find(|l| words(l).iter().all(|w| have.contains(w) || SAME.iter().any(|s| s.contains(&w.as_str()) && s.iter().any(|x| have.iter().any(|h| h == x))))).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn own_words_find_what_is_said_in_other_words() {
        assert_eq!(chosen(&json!({})).len(), 6);
        let l = chosen(&json!({ "news_likes": "AI pictures, AI video, gym, 3D" }));
        assert_eq!(hit(&l, "An open AI model for images"), Some("AI pictures"));
        assert_eq!(hit(&l, "302 open exercise drawings"), Some("gym"));
        assert_eq!(hit(&l, "A paint tool"), None, "the letters of a word inside another are no word");
        assert_eq!((ask("AI pictures"), ask("workouts")), ("ai image".into(), "gym".into()));
        assert!(chosen(&json!({ "news_likes": " , ;" })).is_empty() && hit(&[], "gym").is_none());
        assert!(valid(&json!("")) && !valid(&json!("x".repeat(201))) && !valid(&json!(5)));
    }
}
