//! Champions 45 to 87 in the alphabetical order of their aliases: heimerdinger to mordekaiser.
//! One file per champion that needs a complement, so people can work side by side.

mod heimerdinger;
mod hwei;
mod illaoi;
mod irelia;
mod ivern;
mod janna;
mod jarvaniv;
mod jax;
mod jayce;
mod jhin;
mod jinx;
mod kaisa;
mod kalista;
mod karma;
mod karthus;
mod kassadin;
mod katarina;
mod kayle;
mod kayn;
mod kennen;
mod khazix;
mod kindred;
mod kled;
mod kogmaw;
mod ksante;
mod leblanc;
mod leesin;
mod leona;
mod lillia;
mod lissandra;
mod locke;
mod lucian;
mod lulu;
mod lux;
mod malphite;
mod malzahar;
mod maokai;
mod masteryi;
mod mel;
mod milio;
mod missfortune;
mod monkeyking;
mod mordekaiser;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "heimerdinger" => heimerdinger::PIECES,
        "hwei" => hwei::PIECES,
        "illaoi" => illaoi::PIECES,
        "irelia" => irelia::PIECES,
        "ivern" => ivern::PIECES,
        "janna" => janna::PIECES,
        "jarvaniv" => jarvaniv::PIECES,
        "jax" => jax::PIECES,
        "jayce" => jayce::PIECES,
        "jhin" => jhin::PIECES,
        "jinx" => jinx::PIECES,
        "kaisa" => kaisa::PIECES,
        "kalista" => kalista::PIECES,
        "karma" => karma::PIECES,
        "karthus" => karthus::PIECES,
        "kassadin" => kassadin::PIECES,
        "katarina" => katarina::PIECES,
        "kayle" => kayle::PIECES,
        "kayn" => kayn::PIECES,
        "kennen" => kennen::PIECES,
        "khazix" => khazix::PIECES,
        "kindred" => kindred::PIECES,
        "kled" => kled::PIECES,
        "kogmaw" => kogmaw::PIECES,
        "ksante" => ksante::PIECES,
        "leblanc" => leblanc::PIECES,
        "leesin" => leesin::PIECES,
        "leona" => leona::PIECES,
        "lillia" => lillia::PIECES,
        "lissandra" => lissandra::PIECES,
        "locke" => locke::PIECES,
        "lucian" => lucian::PIECES,
        "lulu" => lulu::PIECES,
        "lux" => lux::PIECES,
        "malphite" => malphite::PIECES,
        "malzahar" => malzahar::PIECES,
        "maokai" => maokai::PIECES,
        "masteryi" => masteryi::PIECES,
        "mel" => mel::PIECES,
        "milio" => milio::PIECES,
        "missfortune" => missfortune::PIECES,
        "monkeyking" => monkeyking::PIECES,
        "mordekaiser" => mordekaiser::PIECES,
        _ => return None,
    })
}
