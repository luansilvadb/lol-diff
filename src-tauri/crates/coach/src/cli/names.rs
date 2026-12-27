//! Items by the names the player sees.

use coach::Lane;
use fighters::Sheets;

/// In the order of the tables.
pub const LANES: [&str; 5] = ["top", "jungle", "middle", "bottom", "support"];

pub struct Names {
    texts: serde_json::Value,
    /// Every item with its English name, by id.
    items: Vec<(u32, String)>,
}

impl Names {
    pub fn new(sheets: &Sheets) -> Result<Names, String> {
        let mut items: Vec<(u32, String)> =
            sheets.items().map(|i| (i.id, i.name.clone())).collect();
        items.sort();
        Ok(Names {
            texts: super::load::portuguese()?,
            items,
        })
    }

    /// In Portuguese; what no text names keeps the name of its sheet.
    pub fn item(&self, id: u32) -> String {
        let translated = self.texts["items"][id.to_string()]["name"].as_str();
        translated.map_or_else(
            || {
                let sheet = self.items.iter().find(|(known, _)| *known == id);
                sheet.map_or_else(|| id.to_string(), |(_, name)| name.clone())
            },
            str::to_string,
        )
    }

    fn told(&self, kind: &str, id: u32) -> String {
        let name = self.texts[kind][id.to_string()]["name"].as_str();
        name.map_or_else(|| id.to_string(), str::to_string)
    }

    pub fn rune(&self, id: u32) -> String {
        self.told("runes", id)
    }

    pub fn spell(&self, id: u32) -> String {
        self.told("summoners", id)
    }

    /// What the shard gives: no text names them.
    pub fn shard(&self, id: u32) -> String {
        let name = match id {
            5001 => "health by level",
            5005 => "attack speed",
            5007 => "haste",
            5008 => "adaptive force",
            5010 => "move speed",
            5011 => "health",
            5013 => "tenacity",
            _ => return id.to_string(),
        };
        name.to_string()
    }

    pub fn list(&self, ids: &[u32]) -> String {
        let names: Vec<String> = ids.iter().map(|&id| self.item(id)).collect();
        names.join(" > ")
    }

    /// An item by id, or by its name in either language.
    pub fn find(&self, text: &str) -> Result<u32, String> {
        if let Ok(id) = text.parse() {
            return Ok(id);
        }
        let wanted = text.to_lowercase();
        let same = |id: u32, name: &str| {
            name.to_lowercase() == wanted || self.item(id).to_lowercase() == wanted
        };
        let found = self.items.iter().find(|(id, name)| same(*id, name));
        found
            .map(|(id, _)| *id)
            .ok_or_else(|| format!("no item named {text}"))
    }
}

pub fn lane(text: &str) -> Option<Lane> {
    Some(match text.to_lowercase().as_str() {
        "top" | "topo" => Lane::Top,
        "jungle" | "selva" | "jg" => Lane::Jungle,
        "middle" | "mid" | "meio" => Lane::Middle,
        "bottom" | "bot" | "adc" | "atirador" | "embaixo" => Lane::Bottom,
        "support" | "sup" | "suporte" => Lane::Support,
        _ => return None,
    })
}
