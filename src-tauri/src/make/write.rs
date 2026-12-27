//! One tool, written by Claude: the words that go out, a long answer that goes on after its end, and the page in the answer.
//! Only the words typed on the page, the tool itself and what the look found in it go to Claude. Nothing that a tool keeps, no
//! file of Life OS and no name.

use crate::claude::{user, Ask, Door, Fault, Kind, Piece, Stop, Told};
use serde_json::{json, Value};

/// Seconds one part of an answer may take.
const LONG: u64 = 20 * 60;
/// Times a page that reached the end of an answer goes on.
const MORE: usize = 4;
/// Wishes from before that are said again, and letters of each.
const WISHES: usize = 4;
const EACH: usize = 600;

/// The names of the colours are the ones in src/lib/make/theme.ts (tests/make.test.mjs).
pub const RULES: &str = r#"You make small tools for the owner of Life OS, a calm personal app on a laptop. A tool is one HTML page that runs in a locked frame inside the app.

Answer with the whole page and nothing else, from <!doctype html> to </html>, with its style and its script inside. No word before or after it and no code fence.
- <title>: the name of the tool, 1 to 4 words. Keep the name when you change a tool.
- <meta name="description" content="...">: one short sentence. For a new tool what it does, for a change what is different now.

The frame
- There is no internet: no address, library, font or picture from outside. Draw with CSS, SVG, canvas or data: pictures.
- These do not exist or do nothing: links to other pages, new windows, alert, confirm, prompt, downloads, localStorage, cookies, IndexedDB, workers, eval, camera, microphone, reading the clipboard, the place of the laptop.
- A form is not sent anywhere. Listen to its submit event and call preventDefault().
- To keep something: await lifeos.keep(text) keeps one text for this tool, 1 MB at most, and gives true or false. await lifeos.kept() gives it back, "" at first. Use JSON. Read it once at the start, keep after each change, and take older or broken data without an error. Say it on the page when keep gives false.

The look
- Take every colour from these names, they change with light and dark: --bg the page, --card a card on it, --field what one writes in, --line thin lines, --ink words, --soft quiet words, --accent the main colour, --accent-ink words on it, --gold a second colour, --good, --warn, --bad. Mix with color-mix() when you need one between. Never write a colour of your own, except when the tool is about colours.
- body: margin 0, padding 20px, background var(--bg), color var(--ink), font 17px/1.45 var(--font). A heading and a large number use var(--serif), weight 400.
- Quiet and roomy. Corners: 16px on a card, 12px on a field, 999px on a button. One filled button in --accent, the others with a thin line. No gradients, no emoji, no decoration that says nothing.
- It must work from 360 px to 1400 px wide without scrolling sideways, and use a wide window well.
- Everything works with the keyboard: real buttons, inputs and labels, a focus that can be seen, Enter in a form. What is pressed is 44 px high.
- Motion is short, and only transform and opacity move.

The work
- An empty field, a wrong word, zero, a very large number and a very long name give no error. Say in calm words what is missing.
- Words in simple English and short sentences, unless another language is asked for.
- The page is opened anew each time the owner comes back to it. A clock that runs keeps the moment it started or ends, and goes on from there.
- When you change a tool, leave all that was not asked for as it is, also the form of what it keeps, so that what was kept still opens."#;

const GO_ON: &str = "Your answer reached its longest length. Go on exactly where it stopped, with the next letter. Repeat nothing and say nothing about it.";

/// What is asked for.
pub enum Want<'a> {
    New(&'a str),
    /// The tool as it is, the wishes that led to it, the oldest first, and the new one.
    Change { html: &'a str, before: &'a [String], wish: &'a str },
    /// The tool and what the look found.
    Repair { html: &'a str, bad: &'a [String] },
}

fn cut(t: &str, most: usize) -> String { if t.chars().count() > most { t.chars().take(most).collect::<String>() + " …" } else { t.into() } }

/// The first message. The tool stands in front with a mark of its own: asked again about the same version, after a stop, a fault or
/// for the second half of a long answer, it costs a twentieth.
fn first(w: &Want) -> Value {
    let tool = |html: &str| json!({ "type": "text", "text": format!("The tool as it is now:\n<tool>\n{html}\n</tool>"), "cache_control": { "type": "ephemeral" } });
    let words = |t: String| json!({ "type": "text", "text": t });
    let blocks = match w {
        Want::New(wish) => vec![words(format!("Make this tool:\n<wish>\n{wish}\n</wish>"))],
        Want::Change { html, before, wish } => {
            let old: String = before[before.len().saturating_sub(WISHES)..].iter().map(|b| format!("<before>\n{}\n</before>\n", cut(b, EACH))).collect();
            vec![tool(html), words(format!("{}{old}Change it now:\n<wish>\n{wish}\n</wish>", if old.is_empty() { "" } else { "Asked for before, the oldest first:\n" }))]
        }
        Want::Repair { html, bad } => vec![tool(html), words(format!("The app opened this tool in its frame and looked at it. This is wrong:\n{}\nRepair that and change nothing else.", bad.iter().map(|b| format!("- {b}\n")).collect::<String>()))],
    };
    json!({ "role": "user", "content": blocks })
}

/// Asks, and asks again for the rest when the answer reached its longest length. `say` hears all that is written so far and how often
/// it went on.
pub fn ask(door: &Door, want: &Want, stop: Stop, say: &mut dyn FnMut(&str, usize)) -> Result<String, Fault> {
    let first = first(want);
    let mut all = String::new();
    for round in 0..=MORE {
        let mut a = Ask::new(Kind::Make, RULES, "", LONG);
        a.messages = vec![first.clone()];
        // Only the words of the first part go back, without the thought before them.
        if round > 0 { a.messages.extend([json!({ "role": "assistant", "content": [{ "type": "text", "text": all }] }), user(GO_ON)]); }
        let mut part = String::new();
        let got = door.talk(&mut a, stop, &mut |p| if let Piece::Text(t) = p { part.push_str(t); say(&join(&all, &part), round); }, &mut |_| Told { text: "There is no such tool.".into(), bad: true });
        match got {
            Ok(_) => return Ok(join(&all, &part)),
            // Nothing but thought: going on would end the same way.
            Err(Fault::Long) if round < MORE && !part.trim().is_empty() => { all = join(&all, &part).trim_end().to_string(); say(&all, round + 1); }
            Err(e) => return Err(e),
        }
    }
    Err(Fault::Long)
}

/// Two parts of one page. The second often says the last letters of the first once more, or opens a fence again.
fn join(a: &str, b: &str) -> String {
    if a.is_empty() { return b.into(); }
    let b = b.strip_prefix("```html\n").or_else(|| b.strip_prefix("```\n")).unwrap_or(b);
    // 8 letters at least: "  " or "</" at the seam is chance, and belongs to both.
    let twice = b.char_indices().map(|(i, c)| i + c.len_utf8()).take(400).filter(|&i| i >= 8 && a.ends_with(&b[..i])).last().unwrap_or(0);
    format!("{a}{}", &b[twice..])
}

/// The page in an answer, or what Claude said in place of one.
pub fn page(answer: &str) -> Result<String, String> {
    let low = answer.to_ascii_lowercase(); // the same length, letter for letter
    let Some(from) = low.find("<!doctype html").or_else(|| low.find("<html")) else {
        let said = cut(answer.trim(), 400);
        return Err(if said.is_empty() { Fault::Shape.to_string() } else { format!("Claude made no tool. It said: {said}") });
    };
    let end = low.rfind("</html>").filter(|e| *e > from).map_or(answer.len(), |e| e + 7);
    Ok(answer[from..end].trim_end().trim_end_matches("```").trim_end().to_string() + "\n")
}

fn plain(t: &str) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    ["&lt;<", "&gt;>", "&quot;\"", "&#39;'", "&apos;'", "&nbsp; ", "&amp;&"].iter().fold(t, |t, p| { let (k, v) = p.split_at(p.len() - 1); t.replace(k, v) })
}

/// What stands in `<title>`.
pub fn title(html: &str) -> String {
    let low = html.to_ascii_lowercase();
    let Some(i) = low.find("<title").and_then(|i| Some(i + low[i..].find('>')? + 1)) else { return String::new() };
    plain(&html[i..low[i..].find("</title").map_or(i, |e| i + e)])
}

/// The one line about it, from `<meta name="description">`.
pub fn said(html: &str) -> String {
    let low = html.to_ascii_lowercase();
    let find = || {
        let i = low.find("name=\"description\"").or_else(|| low.find("name='description'"))?;
        let (from, to) = (low[..i].rfind('<')?, i + low[i..].find('>')?);
        let at = from + low[from..to].find("content=")? + 8;
        let q = html[at..].chars().next().filter(|c| "\"'".contains(*c))?;
        Some(html[at + 1..at + 1 + html[at + 1..].find(q)?].to_string())
    };
    cut(&plain(&find().unwrap_or_default()), 200)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude::tests::{text, Act, Fake};

    fn go(f: &Fake, w: &Want) -> (Result<String, Fault>, Vec<(usize, usize)>) {
        let mut seen = vec![];
        let r = ask(&f.door, w, &|| false, &mut |t, n| seen.push((t.len(), n)));
        (r, seen)
    }

    #[test]
    fn a_long_answer_goes_on_where_it_ended() {
        let think = json!({ "type": "thinking", "thinking": "", "signature": "x" });
        let f = Fake::new(vec![Act::Say(vec![think, text("<!doctype html><title>Tea</title><p>one two three ")], "max_tokens"), Act::Say(vec![text("one two three four</p>")], "max_tokens"), Act::Say(vec![text("<b>end</b></html>")], "end_turn")]);
        let (r, seen) = go(&f, &Want::New("tea"));
        assert_eq!(r.unwrap(), "<!doctype html><title>Tea</title><p>one two three four</p><b>end</b></html>");
        assert_eq!(seen.last().unwrap().1, 2, "it went on twice");
        assert!(seen.windows(2).all(|w| w[0].0 <= w[1].0 + 20), "the count never falls back to the start");
        let asked = f.asked();
        assert_eq!(asked.len(), 3);
        for a in &asked { assert_eq!(a["messages"][0], asked[0]["messages"][0], "the start stays the same, or nothing is kept of it"); assert_eq!(a["messages"].as_array().unwrap().last().unwrap()["role"], "user"); }
        assert_eq!(asked[1]["messages"][1], json!({ "role": "assistant", "content": [{ "type": "text", "text": "<!doctype html><title>Tea</title><p>one two three" }] }), "words alone, no thought");
        assert_eq!((&asked[0]["model"], &asked[0]["output_config"]["effort"], &asked[0]["system"][0]["cache_control"]["type"]), (&json!("claude-opus-5-6"), &json!("high"), &json!("ephemeral")));
    }

    #[test]
    fn it_does_not_go_on_for_ever() {
        let f = Fake::new((0..9).map(|_| Act::Say(vec![text("<p>more and more")], "max_tokens")).collect());
        assert_eq!(go(&f, &Want::New("x")).0, Err(Fault::Long));
        assert_eq!(f.asked().len(), MORE + 1);
        let f = Fake::new(vec![Act::Say(vec![json!({ "type": "thinking", "thinking": "", "signature": "x" })], "max_tokens"), Act::Say(vec![text("x")], "end_turn")]);
        assert_eq!((go(&f, &Want::New("x")).0, f.asked().len()), (Err(Fault::Long), 1), "only thought: no second try");
    }

    #[test]
    fn a_change_sends_the_tool_and_the_last_wishes_and_no_more() {
        let f = Fake::new(vec![Act::Say(vec![text("<html></html>")], "end_turn")]);
        let before: Vec<String> = (1..=7).map(|n| format!("wish {n} {}", "x".repeat(2000))).collect();
        go(&f, &Want::Change { html: "<p>now</p>", before: &before, wish: "bigger numbers" }).0.unwrap();
        let a = &f.asked()[0];
        let b = a["messages"][0]["content"].as_array().unwrap();
        assert_eq!((b.len(), &b[0]["cache_control"]["type"], &b[1]["cache_control"]), (2, &json!("ephemeral"), &Value::Null));
        assert_eq!(b[0]["text"], "The tool as it is now:\n<tool>\n<p>now</p>\n</tool>");
        let t = b[1]["text"].as_str().unwrap();
        assert!(!t.contains("wish 3 ") && t.contains("wish 4 ") && t.contains("wish 7 ") && t.ends_with("Change it now:\n<wish>\nbigger numbers\n</wish>") && t.len() < 3000);
        assert_eq!(a["messages"].as_array().unwrap().len(), 1);
        let mut keys: Vec<&str> = a.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(keys, ["max_tokens", "messages", "model", "output_config", "stream", "system"], "no tool, no search, nothing that says who asks");
    }

    #[test]
    fn the_page_is_found_in_the_answer() {
        assert_eq!(page("Here it is:\n```html\n<!DOCTYPE html><title>É</title></HTML>\n```\nEnjoy").unwrap(), "<!DOCTYPE html><title>É</title></HTML>\n");
        assert_eq!(page("<html><p>no end```").unwrap(), "<html><p>no end\n");
        assert!(page("I need to know more. Which tea?").unwrap_err().ends_with("It said: I need to know more. Which tea?"));
        assert_eq!(page("  ").unwrap_err(), Fault::Shape.to_string());
        let h = "<!doctype html><TITLE lang=en>Tea &amp;\n timer</TITLE><meta content='Says \"done\" &lt;3' name='description'><p>";
        assert_eq!((title(h).as_str(), said(h).as_str()), ("Tea & timer", "Says \"done\" <3"));
        assert_eq!((title("<p>"), said("<meta name=\"description\">"), title("<title>x")), (String::new(), String::new(), String::new()));
        assert_eq!(join("abc = 1;\n  ", "  x"), "abc = 1;\n    x", "a short twin at the seam is chance");
    }
}
