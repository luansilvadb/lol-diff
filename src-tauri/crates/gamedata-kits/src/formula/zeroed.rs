//! A formula that names a number the game holds as zero loses that part without a trace: find it.

use serde_json::Value as Json;

use super::context::Context;

fn walk<'a>(node: &'a Json, found: &mut Vec<&'a str>) {
    match node {
        Json::Object(map) => {
            if let Some(name) = map.get("mDataValue").and_then(Json::as_str) {
                found.push(name);
            }
            map.values().for_each(|value| walk(value, found));
        }
        Json::Array(list) => list.iter().for_each(|value| walk(value, found)),
        _ => {}
    }
}

/// The names in the formula `calculation` whose value is zero at every rank.
pub fn zeroed(ctx: &Context, calculation: &str) -> Vec<String> {
    let name = calculation.split(['*', '.']).next().unwrap_or(calculation);
    let Some(node) = ctx.family.iter().find_map(|s| s.calculation(name)) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    walk(node, &mut names);
    let empty = |n: &&str| ctx.data(n).is_some_and(|f| f.terms.is_empty());
    names.into_iter().filter(empty).map(str::to_string).collect()
}
