//! Champions 88 to 130 in the alphabetical order of their aliases: morgana to soraka.
//! One file per champion that needs a complement, so people can work side by side.

mod morgana;
mod naafiri;
mod nami;
mod nasus;
mod nautilus;
mod neeko;
mod nidalee;
mod nilah;
mod nocturne;
mod nunu;
mod olaf;
mod orianna;
mod ornn;
mod pantheon;
mod poppy;
mod pyke;
mod qiyana;
mod quinn;
mod rakan;
mod rammus;
mod reksai;
mod rell;
mod renata;
mod renekton;
mod rengar;
mod riven;
mod rumble;
mod ryze;
mod samira;
mod sejuani;
mod senna;
mod seraphine;
mod sett;
mod shaco;
mod shen;
mod shyvana;
mod singed;
mod sion;
mod sivir;
mod skarner;
mod smolder;
mod sona;
mod soraka;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "morgana" => morgana::PIECES,
        "naafiri" => naafiri::PIECES,
        "nami" => nami::PIECES,
        "nasus" => nasus::PIECES,
        "nautilus" => nautilus::PIECES,
        "neeko" => neeko::PIECES,
        "nidalee" => nidalee::PIECES,
        "nilah" => nilah::PIECES,
        "nocturne" => nocturne::PIECES,
        "nunu" => nunu::PIECES,
        "olaf" => olaf::PIECES,
        "orianna" => orianna::PIECES,
        "ornn" => ornn::PIECES,
        "pantheon" => pantheon::PIECES,
        "poppy" => poppy::PIECES,
        "pyke" => pyke::PIECES,
        "qiyana" => qiyana::PIECES,
        "quinn" => quinn::PIECES,
        "rakan" => rakan::PIECES,
        "rammus" => rammus::PIECES,
        "reksai" => reksai::PIECES,
        "rell" => rell::PIECES,
        "renata" => renata::PIECES,
        "renekton" => renekton::PIECES,
        "rengar" => rengar::PIECES,
        "riven" => riven::PIECES,
        "rumble" => rumble::PIECES,
        "ryze" => ryze::PIECES,
        "samira" => samira::PIECES,
        "sejuani" => sejuani::PIECES,
        "senna" => senna::PIECES,
        "seraphine" => seraphine::PIECES,
        "sett" => sett::PIECES,
        "shaco" => shaco::PIECES,
        "shen" => shen::PIECES,
        "shyvana" => shyvana::PIECES,
        "singed" => singed::PIECES,
        "sion" => sion::PIECES,
        "sivir" => sivir::PIECES,
        "skarner" => skarner::PIECES,
        "smolder" => smolder::PIECES,
        "sona" => sona::PIECES,
        "soraka" => soraka::PIECES,
        _ => return None,
    })
}
