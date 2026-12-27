use super::{Counted, Strike};

/// Every `every`th counted event on the same enemy deals `hits` to up to `targets` enemies beside it,
/// and not to it.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct NthBeside {
    pub counted: Counted,
    pub every: u8,
    pub targets: f64,
    pub hits: Vec<Strike>,
}
