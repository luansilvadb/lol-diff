//! Champions 1 to 44 in the alphabetical order of their aliases: aatrox to hecarim.
//! One file per champion that needs a complement, so people can work side by side.

mod aatrox;
mod ahri;
mod akali;
mod akshan;
mod alistar;
mod ambessa;
mod amumu;
mod anivia;
mod annie;
mod aphelios;
mod ashe;
mod aurelionsol;
mod aurora;
mod azir;
mod bard;
mod belveth;
mod blitzcrank;
mod brand;
mod braum;
mod briar;
mod caitlyn;
mod camille;
mod cassiopeia;
mod chogath;
mod corki;
mod darius;
mod diana;
mod draven;
mod drmundo;
mod ekko;
mod elise;
mod evelynn;
mod ezreal;
mod fiddlesticks;
mod fiora;
mod fizz;
mod galio;
mod gangplank;
mod garen;
mod gnar;
mod gragas;
mod graves;
mod gwen;
mod hecarim;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "aatrox" => aatrox::PIECES,
        "ahri" => ahri::PIECES,
        "akali" => akali::PIECES,
        "akshan" => akshan::PIECES,
        "alistar" => alistar::PIECES,
        "ambessa" => ambessa::PIECES,
        "amumu" => amumu::PIECES,
        "anivia" => anivia::PIECES,
        "annie" => annie::PIECES,
        "aphelios" => aphelios::PIECES,
        "ashe" => ashe::PIECES,
        "aurelionsol" => aurelionsol::PIECES,
        "aurora" => aurora::PIECES,
        "azir" => azir::PIECES,
        "bard" => bard::PIECES,
        "belveth" => belveth::PIECES,
        "blitzcrank" => blitzcrank::PIECES,
        "brand" => brand::PIECES,
        "braum" => braum::PIECES,
        "briar" => briar::PIECES,
        "caitlyn" => caitlyn::PIECES,
        "camille" => camille::PIECES,
        "cassiopeia" => cassiopeia::PIECES,
        "chogath" => chogath::PIECES,
        "corki" => corki::PIECES,
        "darius" => darius::PIECES,
        "diana" => diana::PIECES,
        "draven" => draven::PIECES,
        "drmundo" => drmundo::PIECES,
        "ekko" => ekko::PIECES,
        "elise" => elise::PIECES,
        "evelynn" => evelynn::PIECES,
        "ezreal" => ezreal::PIECES,
        "fiddlesticks" => fiddlesticks::PIECES,
        "fiora" => fiora::PIECES,
        "fizz" => fizz::PIECES,
        "galio" => galio::PIECES,
        "gangplank" => gangplank::PIECES,
        "garen" => garen::PIECES,
        "gnar" => gnar::PIECES,
        "gragas" => gragas::PIECES,
        "graves" => graves::PIECES,
        "gwen" => gwen::PIECES,
        "hecarim" => hecarim::PIECES,
        _ => return None,
    })
}
