//! A table of pairs where everyone with a usual build may be picked, and nobody changes anything.

use serde_json::{json, Value};

pub fn alike(typical: &Value) -> Value {
    let builds = typical["builds"].as_object().unwrap().iter();
    let picks = builds.flat_map(|(id, lanes)| {
        let lanes = lanes.as_object().unwrap().keys();
        lanes.map(move |lane| json!({ "champion": id, "lane": lane, "rate": 1.0 }))
    });
    let picks: Vec<Value> = picks.collect();
    let rows = vec![vec![0; 3 * picks.len()]; picks.len()];
    let base = vec![[0; 3]; picks.len()];
    json!({ "patch": typical["patch"], "picks": picks, "base": base, "against": rows, "beside": rows })
}
