//! Champions 45 to 87 in the alphabetical order of their aliases: heimerdinger to mordekaiser.
//! One file per champion that needs a complement, so people can work side by side.

mod heimerdinger;
mod hwei;
mod irelia;
mod janna;
mod jax;
mod jayce;
mod jhin;
mod jinx;
mod kaisa;
mod kalista;
mod karma;
mod katarina;
mod kennen;
mod kindred;
mod kogmaw;
mod ksante;
mod leblanc;
mod lillia;
mod lucian;
mod lulu;
mod lux;
mod masteryi;
mod mel;
mod monkeyking;
mod mordekaiser;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "heimerdinger" => heimerdinger::PIECES,
        "hwei" => hwei::PIECES,
        "irelia" => irelia::PIECES,
        "janna" => janna::PIECES,
        "jax" => jax::PIECES,
        "jayce" => jayce::PIECES,
        "jhin" => jhin::PIECES,
        "jinx" => jinx::PIECES,
        "kaisa" => kaisa::PIECES,
        "kalista" => kalista::PIECES,
        "karma" => karma::PIECES,
        "katarina" => katarina::PIECES,
        "kennen" => kennen::PIECES,
        "kindred" => kindred::PIECES,
        "kogmaw" => kogmaw::PIECES,
        "ksante" => ksante::PIECES,
        "leblanc" => leblanc::PIECES,
        "lillia" => lillia::PIECES,
        "lucian" => lucian::PIECES,
        "lulu" => lulu::PIECES,
        "lux" => lux::PIECES,
        "masteryi" => masteryi::PIECES,
        "mel" => mel::PIECES,
        "monkeyking" => monkeyking::PIECES,
        "mordekaiser" => mordekaiser::PIECES,
        _ => return None,
    })
}
