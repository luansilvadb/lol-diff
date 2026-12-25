//! Which champion is made of which pieces. The only place with champion names.

mod casts;
mod choices;
mod fighters;
mod gunners;
mod marksmen;
mod others;
mod procs;

use super::piece::Piece;

pub fn pieces(champion: &str) -> &'static [Piece] {
    use casts::*;
    use choices::*;
    use fighters::*;
    use gunners::*;
    use marksmen::*;
    use others::*;
    use procs::*;
    match champion {
        "aatrox" => AATROX,
        "ahri" => AHRI,
        "amumu" => AMUMU,
        "aphelios" => APHELIOS,
        "ashe" => ASHE,
        "aurelionsol" => AURELIONSOL,
        "aurora" => AURORA,
        "azir" => AZIR,
        "bard" => BARD,
        "blitzcrank" => BLITZCRANK,
        "braum" => BRAUM,
        "briar" => BRIAR,
        "caitlyn" => CAITLYN,
        "camille" => CAMILLE,
        "corki" => CORKI,
        "darius" => DARIUS,
        "diana" => DIANA,
        "draven" => DRAVEN,
        "ekko" => EKKO,
        "evelynn" => EVELYNN,
        "ezreal" => EZREAL,
        "fiora" => FIORA,
        "galio" => GALIO,
        "gangplank" => GANGPLANK,
        "gnar" => GNAR,
        "graves" => GRAVES,
        "gwen" => GWEN,
        "heimerdinger" => HEIMERDINGER,
        "hwei" => HWEI,
        "irelia" => IRELIA,
        "janna" => JANNA,
        "jax" => JAX,
        "jayce" => JAYCE,
        "jhin" => JHIN,
        "jinx" => JINX,
        "kaisa" => KAISA,
        "kalista" => KALISTA,
        "karma" => KARMA,
        "katarina" => KATARINA,
        "kennen" => KENNEN,
        "kogmaw" => KOGMAW,
        "ksante" => KSANTE,
        "leblanc" => LEBLANC,
        "lillia" => LILLIA,
        "lucian" => LUCIAN,
        "lulu" => LULU,
        "lux" => LUX,
        "masteryi" => MASTERYI,
        "mel" => MEL,
        "monkeyking" => MONKEYKING,
        "neeko" => NEEKO,
        "nidalee" => NIDALEE,
        "pantheon" => PANTHEON,
        "pyke" => PYKE,
        "riven" => RIVEN,
        "rumble" => RUMBLE,
        "samira" => SAMIRA,
        "senna" => SENNA,
        "sett" => SETT,
        "shyvana" => SHYVANA,
        "sion" => SION,
        "skarner" => SKARNER,
        "smolder" => SMOLDER,
        "sona" => SONA,
        "swain" => SWAIN,
        "sylas" => SYLAS,
        "syndra" => SYNDRA,
        "tahmkench" => TAHMKENCH,
        "taliyah" => TALIYAH,
        "talon" => TALON,
        "taric" => TARIC,
        "tristana" => TRISTANA,
        "trundle" => TRUNDLE,
        "twistedfate" => TWISTEDFATE,
        "twitch" => TWITCH,
        "udyr" => UDYR,
        "urgot" => URGOT,
        "varus" => VARUS,
        "vayne" => VAYNE,
        "velkoz" => VELKOZ,
        "vi" => VI,
        "viktor" => VIKTOR,
        "vladimir" => VLADIMIR,
        "volibear" => VOLIBEAR,
        "xerath" => XERATH,
        "xinzhao" => XINZHAO,
        "yasuo" => YASUO,
        "yone" => YONE,
        "yunara" => YUNARA,
        "yuumi" => YUUMI,
        "zaahen" => ZAAHEN,
        "zed" => ZED,
        "zeri" => ZERI,
        _ => &[],
    }
}
