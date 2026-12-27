//! The pieces of a stream back into one message. A block keeps every field it came with, also one that is new to this app:
//! the next question sends it back as it was, and Claude checks that.

use super::Reply;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What comes while an answer is written.
pub(crate) enum Piece<'a> { /** more words */ Text(&'a str), /** a new block, such as a call of a tool or a search */ Begin(&'a Value) }

#[derive(Default)]
pub(super) struct Made {
    blocks: Vec<Value>,
    /// The input of a tool comes as pieces of JSON text, by the place of its block.
    inputs: BTreeMap<usize, String>,
    stop: String,
    container: Option<String>,
    pub model: String,
    /// The numbers of the answer itself. Each later one takes the place of the one before.
    pub usage: Value,
    pub whole: bool,
}

impl Made {
    /// Takes one event. An event or a piece that is new to this app changes nothing.
    pub(super) fn take<'a>(&mut self, e: &'a Value) -> Option<Piece<'a>> {
        match e["type"].as_str()? {
            "message_start" => {
                let m = &e["message"];
                *self = Made { model: m["model"].as_str().unwrap_or("").into(), usage: m["usage"].clone(), container: id(&m["container"]), ..Made::default() };
            }
            "content_block_start" => {
                self.blocks.push(e["content_block"].clone());
                return Some(Piece::Begin(&e["content_block"]));
            }
            "content_block_delta" => {
                let (i, d) = (at(e)?, &e["delta"]);
                let b = self.blocks.get_mut(i)?;
                match d["type"].as_str()? {
                    "text_delta" => { let t = d["text"].as_str()?; more(&mut b["text"], t); return Some(Piece::Text(t)); }
                    "thinking_delta" => more(&mut b["thinking"], d["thinking"].as_str()?),
                    "signature_delta" => b["signature"] = d["signature"].clone(),
                    "input_json_delta" => self.inputs.entry(i).or_default().push_str(d["partial_json"].as_str()?),
                    "citations_delta" => match b["citations"].as_array_mut() { Some(l) => l.push(d["citation"].clone()), None => b["citations"] = json!([d["citation"]]) },
                    _ => {}
                }
            }
            "content_block_stop" => {
                let i = at(e)?;
                // No pieces: the block came whole, or the tool takes nothing.
                if let Some(s) = self.inputs.remove(&i) && let Some(b) = self.blocks.get_mut(i) { b["input"] = if s.trim().is_empty() { json!({}) } else { serde_json::from_str(&s).unwrap_or(Value::Null) }; }
            }
            "message_delta" => {
                if let Some(s) = e["delta"]["stop_reason"].as_str() { self.stop = s.into(); }
                if let Some(c) = id(&e["delta"]["container"]) { self.container = Some(c); }
                if let (Some(new), Some(old)) = (e["usage"].as_object(), self.usage.as_object_mut()) { old.extend(new.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), v.clone()))); }
            }
            "message_stop" => self.whole = true,
            _ => {}
        }
        None
    }
    pub(super) fn reply(self) -> Reply { Reply { content: self.blocks, stop: self.stop, container: self.container } }
}

fn at(e: &Value) -> Option<usize> { e["index"].as_u64().map(|i| i as usize) }
fn id(container: &Value) -> Option<String> { container["id"].as_str().map(String::from) }
fn more(to: &mut Value, t: &str) { match to { Value::String(s) => s.push_str(t), v => *v = t.into() } }
