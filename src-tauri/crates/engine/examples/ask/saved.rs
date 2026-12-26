//! What to ask, read from a file the app keeps or from the command line.

use std::error::Error;

use engine::plan::{ItemQuestion, ItemSeat};
use engine::screens::{ScreenRequest, WhyRequest};
use serde_json::Value;

fn seconds(clock: &str) -> Option<f64> {
    let (minutes, seconds) = clock.split_once(':')?;
    Some(minutes.parse::<f64>().ok()? * 60.0 + seconds.parse::<f64>().ok()?)
}

// The app writes a question as what changed from the one before (core/history/moments/changes.ts):
// null for what is gone, and a list by the places that changed.
fn change(value: &mut Value, changed: &Value) {
    let Value::Object(changed) = changed else {
        *value = changed.clone();
        return;
    };
    for (key, new) in changed {
        let place = match &mut *value {
            Value::Array(list) => key.parse().ok().and_then(|at: usize| list.get_mut(at)),
            Value::Object(map) if new.is_null() => {
                map.remove(key);
                None
            }
            Value::Object(map) => Some(map.entry(key.as_str()).or_insert(Value::Null)),
            _ => None,
        };
        match place {
            Some(old) if old.is_null() => *old = new.clone(),
            Some(old) => change(old, new),
            None => {}
        }
    }
}

// The last one recorded by then: a recommendation that did not change is not recorded again, and
// one that answers the question before it says so instead of repeating it.
fn on_screen(moments: &[Value], until: f64) -> Option<Value> {
    let by_then = moments.iter().filter(|moment| moment["t"].as_f64().is_some_and(|t| t <= until));
    by_then.fold(None, |last: Option<Value>, moment| {
        let advice = &moment["advice"];
        match (advice.get("question"), advice.get("changed"), last) {
            (Some(question), _, _) => Some(question.clone()),
            (None, Some(changed), Some(mut last)) => {
                change(&mut last, changed);
                Some(last)
            }
            (_, _, last) => last,
        }
    })
}

/// What is asked: a recommendation, with the item somebody asked about, or a whole screen, whose
/// recommendation comes with it if it has one.
#[derive(Default)]
pub struct Asked {
    pub question: Option<ItemQuestion>,
    pub about: Option<WhyRequest>,
    pub screen: Option<ScreenRequest>,
}

pub fn asked(args: &[String]) -> Result<Asked, Box<dyn Error>> {
    let what = args.first().ok_or("a file or a champion")?;
    if !what.ends_with(".json") {
        let me = ItemSeat { champion: Some(what.clone()), role: args.get(1).cloned(), ..ItemSeat::default() };
        return Ok(Asked { question: Some(ItemQuestion { me, ..ItemQuestion::default() }), ..Asked::default() });
    }
    let text = std::fs::read_to_string(what)?;
    let saved: Value = serde_json::from_str(&text)?;
    for said in ["note", "error"] {
        if let Some(text) = saved[said].as_str().filter(|text| !text.is_empty()) {
            println!("{said}: {text}");
        }
    }
    if saved["base"].is_object() {
        println!("base: {}", saved["base"]);
    }
    if saved["request"].is_object() {
        let about: WhyRequest = serde_json::from_value(saved["request"].clone())?;
        return Ok(Asked { question: Some(about.question.clone()), about: Some(about), screen: None });
    }
    if saved["screen"].is_string() {
        // From the text, which has the objects in the order they were asked with.
        let screen = Some(serde_json::from_str(&text)?);
        let question = saved.get("question").cloned().map(serde_json::from_value).transpose()?;
        return Ok(Asked { question, about: None, screen });
    }
    let until = args.get(1).and_then(|clock| seconds(clock)).unwrap_or(f64::MAX);
    let question = match (saved["moments"].as_array(), saved.get("question")) {
        (Some(moments), _) => on_screen(moments, until).ok_or("no recommendation with its question by then")?,
        (None, Some(question)) => question.clone(),
        (None, None) => saved,
    };
    Ok(Asked { question: Some(serde_json::from_value(question)?), ..Asked::default() })
}
