//! Champions 1 to 44 in the alphabetical order of their aliases: aatrox to hecarim.
//! One file per champion that needs a complement, so people can work side by side.

mod aatrox;
mod ahri;
mod amumu;
mod aphelios;
mod ashe;
mod aurelionsol;
mod aurora;
mod azir;
mod bard;
mod belveth;
mod blitzcrank;
mod braum;
mod briar;
mod caitlyn;
mod camille;
mod chogath;
mod corki;
mod darius;
mod diana;
mod draven;
mod ekko;
mod elise;
mod evelynn;
mod ezreal;
mod fiora;
mod galio;
mod gangplank;
mod garen;
mod gnar;
mod graves;
mod gwen;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "aatrox" => aatrox::PIECES,
        "ahri" => ahri::PIECES,
        "amumu" => amumu::PIECES,
        "aphelios" => aphelios::PIECES,
        "ashe" => ashe::PIECES,
        "aurelionsol" => aurelionsol::PIECES,
        "aurora" => aurora::PIECES,
        "azir" => azir::PIECES,
        "bard" => bard::PIECES,
        "belveth" => belveth::PIECES,
        "blitzcrank" => blitzcrank::PIECES,
        "braum" => braum::PIECES,
        "briar" => briar::PIECES,
        "caitlyn" => caitlyn::PIECES,
        "camille" => camille::PIECES,
        "chogath" => chogath::PIECES,
        "corki" => corki::PIECES,
        "darius" => darius::PIECES,
        "diana" => diana::PIECES,
        "draven" => draven::PIECES,
        "ekko" => ekko::PIECES,
        "elise" => elise::PIECES,
        "evelynn" => evelynn::PIECES,
        "ezreal" => ezreal::PIECES,
        "fiora" => fiora::PIECES,
        "galio" => galio::PIECES,
        "gangplank" => gangplank::PIECES,
        "garen" => garen::PIECES,
        "gnar" => gnar::PIECES,
        "graves" => graves::PIECES,
        "gwen" => gwen::PIECES,
        _ => return None,
    })
}
