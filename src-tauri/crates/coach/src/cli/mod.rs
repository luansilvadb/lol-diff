mod args;
mod build;
mod cases;
mod facts;
mod fights;
mod load;
mod look;
mod names;
mod often;
mod options;
mod perks;
mod show;
mod skills;
mod tune;
mod typical;
mod why;
mod worth;

const USAGE: &str = "\
coach build <champion> [lane] [--vs lane=champion,...] [--with lane=champion,...]
            [--minute N] [--gold N] [--items id-or-name,...] [--threads N]
            [--explain] [--steady]
coach perks <what `build` takes>   runes, shards and summoner spells before a match
coach skills <what `build` takes> [--level N] [--ranks Q,W,E,R]   which ability to rank up
coach why <what `build` takes>     what each item of the answer is there for
coach cases <file>       one situation a line: name | what `build` takes
coach look <file> <output>   the usual builds counted, and those situations with runes, spells,
                         skills and purchases together, in <output>.txt and <output>.json
coach worth <file or list>   what 1000 gold of each stat gives (list: Kalista bot, Ekko mid)
coach typical <output> [rounds]   makes the table of usual builds
coach facts <file> [--matches 200 | --all] [--seed N] [--tier iron|gold|diamond] [--threads N]
                         real matches against the simulator
coach fights <folder> [--all] [--near] [--where | --channels] [--matches N] [--seed N] [--threads N]
                         real fights one by one: does the simulator know who comes out ahead?
coach often <file> [--tier iron|gold|diamond]
                         how often people fight in real matches, and with how many
coach tune <file or folder> [--matches N] [--seed N] [--threads N]
                         the knobs of the simulator that real matches or fights support
A champion may carry a gold lead: --vs mid=Syndra+2000
LOLDIFF_TYPICAL names another table than target/typical/typical.json,
LOLDIFF_SHEETS another folder of sheets than target,
LOLDIFF_THREADS how many threads the long commands take";

pub fn run(args: &[String]) -> Result<(), String> {
    let Some((command, rest)) = args.split_first() else {
        return Err(USAGE.to_string());
    };
    match (command.as_str(), rest) {
        ("build", rest) if !rest.is_empty() => build::run(rest),
        ("perks", rest) if !rest.is_empty() => perks::run(rest),
        ("skills", rest) if !rest.is_empty() => skills::run(rest),
        ("why", rest) if !rest.is_empty() => why::run(rest),
        ("cases", [file]) => cases::run(file),
        ("look", [file, output]) => look::run(file, output),
        ("worth", [what]) => worth::run(what),
        ("typical", [output]) => typical::run(output, None),
        ("typical", [output, rounds]) => typical::run(output, Some(rounds)),
        ("facts", [file, rest @ ..]) => facts::run(file, rest),
        ("fights", [folder, rest @ ..]) => fights::run(folder, rest),
        ("often", [file, rest @ ..]) => often::run(file, rest),
        ("tune", [from, rest @ ..]) => tune::run(from, rest),
        _ => Err(USAGE.to_string()),
    }
}
