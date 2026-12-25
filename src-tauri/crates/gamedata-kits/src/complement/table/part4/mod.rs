//! Champions 131 to 173 in the alphabetical order of their aliases: swain to zyra.
//! One file per champion that needs a complement, so people can work side by side.

mod swain;
mod sylas;
mod syndra;
mod tahmkench;
mod taliyah;
mod talon;
mod taric;
mod thresh;
mod tristana;
mod trundle;
mod twistedfate;
mod twitch;
mod udyr;
mod urgot;
mod varus;
mod vayne;
mod veigar;
mod velkoz;
mod vi;
mod viktor;
mod vladimir;
mod volibear;
mod warwick;
mod xerath;
mod xinzhao;
mod yasuo;
mod yone;
mod yunara;
mod yuumi;
mod zaahen;
mod zed;
mod zeri;

use super::super::piece::Piece;

pub fn pieces(champion: &str) -> Option<&'static [Piece]> {
    Some(match champion {
        "swain" => swain::PIECES,
        "sylas" => sylas::PIECES,
        "syndra" => syndra::PIECES,
        "tahmkench" => tahmkench::PIECES,
        "taliyah" => taliyah::PIECES,
        "talon" => talon::PIECES,
        "taric" => taric::PIECES,
        "thresh" => thresh::PIECES,
        "tristana" => tristana::PIECES,
        "trundle" => trundle::PIECES,
        "twistedfate" => twistedfate::PIECES,
        "twitch" => twitch::PIECES,
        "udyr" => udyr::PIECES,
        "urgot" => urgot::PIECES,
        "varus" => varus::PIECES,
        "vayne" => vayne::PIECES,
        "veigar" => veigar::PIECES,
        "velkoz" => velkoz::PIECES,
        "vi" => vi::PIECES,
        "viktor" => viktor::PIECES,
        "vladimir" => vladimir::PIECES,
        "volibear" => volibear::PIECES,
        "warwick" => warwick::PIECES,
        "xerath" => xerath::PIECES,
        "xinzhao" => xinzhao::PIECES,
        "yasuo" => yasuo::PIECES,
        "yone" => yone::PIECES,
        "yunara" => yunara::PIECES,
        "yuumi" => yuumi::PIECES,
        "zaahen" => zaahen::PIECES,
        "zed" => zed::PIECES,
        "zeri" => zeri::PIECES,
        _ => return None,
    })
}
