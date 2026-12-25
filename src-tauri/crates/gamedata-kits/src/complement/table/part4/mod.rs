//! Champions 131 to 173 in the alphabetical order of their aliases: swain to zyra.
//! One file per champion that needs a complement, so people can work side by side.

mod swain;
mod sylas;
mod syndra;
mod tahmkench;
mod taliyah;
mod talon;
mod taric;
mod teemo;
mod thresh;
mod tristana;
mod trundle;
mod tryndamere;
mod twistedfate;
mod twitch;
mod udyr;
mod urgot;
mod varus;
mod vayne;
mod veigar;
mod velkoz;
mod vex;
mod vi;
mod viego;
mod viktor;
mod vladimir;
mod volibear;
mod warwick;
mod xayah;
mod xerath;
mod xinzhao;
mod yasuo;
mod yone;
mod yorick;
mod yunara;
mod yuumi;
mod zaahen;
mod zac;
mod zed;
mod zeri;
mod ziggs;
mod zilean;
mod zoe;
mod zyra;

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
        "teemo" => teemo::PIECES,
        "thresh" => thresh::PIECES,
        "tristana" => tristana::PIECES,
        "trundle" => trundle::PIECES,
        "tryndamere" => tryndamere::PIECES,
        "twistedfate" => twistedfate::PIECES,
        "twitch" => twitch::PIECES,
        "udyr" => udyr::PIECES,
        "urgot" => urgot::PIECES,
        "varus" => varus::PIECES,
        "vayne" => vayne::PIECES,
        "veigar" => veigar::PIECES,
        "velkoz" => velkoz::PIECES,
        "vex" => vex::PIECES,
        "vi" => vi::PIECES,
        "viego" => viego::PIECES,
        "viktor" => viktor::PIECES,
        "vladimir" => vladimir::PIECES,
        "volibear" => volibear::PIECES,
        "warwick" => warwick::PIECES,
        "xayah" => xayah::PIECES,
        "xerath" => xerath::PIECES,
        "xinzhao" => xinzhao::PIECES,
        "yasuo" => yasuo::PIECES,
        "yone" => yone::PIECES,
        "yorick" => yorick::PIECES,
        "yunara" => yunara::PIECES,
        "yuumi" => yuumi::PIECES,
        "zaahen" => zaahen::PIECES,
        "zac" => zac::PIECES,
        "zed" => zed::PIECES,
        "zeri" => zeri::PIECES,
        "ziggs" => ziggs::PIECES,
        "zilean" => zilean::PIECES,
        "zoe" => zoe::PIECES,
        "zyra" => zyra::PIECES,
        _ => return None,
    })
}
