//! Champions 88 to 130 in the alphabetical order of their aliases: morgana to soraka.
//! One file per champion that needs a complement, so people can work side by side.

mod nasus;
mod neeko;
mod nidalee;
mod pantheon;
mod pyke;
mod riven;
mod rumble;
mod samira;
mod senna;
mod sett;
mod shyvana;
mod sion;
mod skarner;
mod smolder;
mod sona;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "nasus" => nasus::PIECES,
        "neeko" => neeko::PIECES,
        "nidalee" => nidalee::PIECES,
        "pantheon" => pantheon::PIECES,
        "pyke" => pyke::PIECES,
        "riven" => riven::PIECES,
        "rumble" => rumble::PIECES,
        "samira" => samira::PIECES,
        "senna" => senna::PIECES,
        "sett" => sett::PIECES,
        "shyvana" => shyvana::PIECES,
        "sion" => sion::PIECES,
        "skarner" => skarner::PIECES,
        "smolder" => smolder::PIECES,
        "sona" => sona::PIECES,
        _ => return None,
    })
}
