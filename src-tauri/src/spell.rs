//! What Windows knows of a word. WebView2 checks one language, English, so the page asks which of its words are Portuguese and
//! accepts those, and the right-click menu asks what a wrong word should be (lib/typing). Read only: it never adds to a Windows dictionary.

use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};

const ENGLISH: [PCWSTR; 2] = [w!("en-GB"), w!("en-US")];
const PORTUGUESE: [PCWSTR; 2] = [w!("pt-BR"), w!("pt-PT")];

/// The checkers of these languages that this PC has.
fn checkers(tags: &[PCWSTR]) -> windows::core::Result<Vec<ISpellChecker>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let factory: ISpellCheckerFactory = CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER)?;
        let mut all = Vec::new();
        for tag in tags {
            if factory.IsSupported(*tag)?.as_bool() {
                all.push(factory.CreateSpellChecker(*tag)?);
            }
        }
        Ok(all)
    }
}

/// One of them knows the word.
fn right(checkers: &[ISpellChecker], word: &str) -> bool {
    checkers.iter().any(|c| unsafe {
        let Ok(errors) = c.Check(&HSTRING::from(word)) else { return false };
        let mut error = None;
        errors.Next(&mut error) != S_OK
    })
}

/// The first `most` words that a checker would write for this one.
fn better(checker: &ISpellChecker, word: &str, most: usize) -> Vec<String> {
    let mut all = Vec::new();
    let Ok(list) = (unsafe { checker.Suggest(&HSTRING::from(word)) }) else { return all };
    let mut one = [PWSTR::null()];
    while all.len() < most && unsafe { list.Next(&mut one, None) } == S_OK {
        all.push(webview2_com::take_pwstr(one[0]));
    }
    all
}

/// Which of `words` are Portuguese. Nothing on a PC without the Portuguese checker.
#[tauri::command(async)]
pub fn spell_other(words: Vec<String>) -> Vec<String> {
    let known = checkers(&PORTUGUESE).unwrap_or_default();
    words.into_iter().take(500).filter(|w| w.len() <= 120 && right(&known, w)).collect()
}

/// What a wrong word should be, the best first: three in English, one in Portuguese. None when the word is right in one of them,
/// or when this PC cannot tell.
#[tauri::command(async)]
pub fn spell_suggest(word: String) -> Option<Vec<String>> {
    let (english, portuguese) = (checkers(&ENGLISH).ok()?, checkers(&PORTUGUESE).unwrap_or_default());
    let first = english.first()?;
    if word.len() > 120 || right(&english, &word) || right(&portuguese, &word) { return None; }
    let mut all = better(first, &word, 3);
    for more in portuguese.first().map(|c| better(c, &word, 1)).unwrap_or_default() {
        if !all.contains(&more) { all.push(more); }
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_portuguese_and_not_noise() {
        let known = spell_other(["saudade", "obrigado", "xqzvw"].map(String::from).into());
        println!("{known:?}");
        // A PC without the Portuguese checker answers nothing.
        assert!(known.is_empty() || known == ["saudade", "obrigado"], "{known:?}");
    }
    #[test]
    fn offers_words_for_a_wrong_one_only() {
        let say = |w: &str| spell_suggest(w.into());
        println!("{:?}", say("wrold"));
        // A PC without the English checker answers nothing.
        assert!(say("wrold").is_none_or(|l| l.len() <= 4 && l.iter().any(|w| w == "world")), "{:?}", say("wrold"));
        assert_eq!((say("world"), say("x".repeat(200).as_str())), (None, None));
    }
}
