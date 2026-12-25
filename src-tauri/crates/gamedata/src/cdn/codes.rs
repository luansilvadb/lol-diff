//! Why data is held (`HeldReason::code`).

// Never publishable: the database would be broken.
pub const SOURCE_UNREADABLE: &str = "source-unreadable";
pub const UNREADABLE: &str = "unreadable";
pub const DUPLICATE_ID: &str = "duplicate-id";
pub const INCOMPLETE_CHAMPION: &str = "champion-incomplete";
pub const INCOMPLETE_ITEM: &str = "item-incomplete";
/// meta.json does not match the files, or a whole kind of record is missing.
pub const DATABASE_INCOMPLETE: &str = "database-incomplete";
pub const BAD_NUMBER: &str = "bad-number";
pub const BROKEN_REFERENCE: &str = "broken-reference";
pub const MISSING_ICON: &str = "icon-missing";
pub const FEWER_CHAMPIONS: &str = "fewer-champions";
pub const ENGINE_FAILED: &str = "engine-failed";
/// The table of usual builds lacks somebody, or names what the database does not have.
pub const BROKEN_TABLE: &str = "table-broken";

// Suspicious changes: published once the owner approves them.
pub const ITEMS_REMOVED: &str = "items-removed";
pub const NUMBER_JUMP: &str = "number-jump";
pub const TEXTS_EMPTIED: &str = "texts-emptied";
pub const BUILDS_CHANGED: &str = "builds-changed";
/// Optional data that records had and now lack: a source arrived with less than before.
pub const COVERAGE_LOST: &str = "coverage-lost";
/// The owner went back to an older release: nothing newer goes out without approval.
pub const ROLLED_BACK: &str = "rolled-back";
/// More of the champions or items than usual came without a combat sheet.
pub const SHEETS_MISSING: &str = "sheets-missing";
/// A champion whose sheet dealt damage has a sheet that deals none.
pub const DAMAGE_LOST: &str = "damage-lost";
/// An ability lands, or hurts, several times as much or as little as before.
pub const SHEET_JUMP: &str = "sheet-jump";
/// A legendary item whose sheet had effects has a sheet with none.
pub const PIECES_LOST: &str = "pieces-lost";
