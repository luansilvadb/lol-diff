mod args;
mod build;
mod cases;
mod draft;
mod drafts;
mod facts;
mod fights;
mod follow;
mod force;
mod load;
mod look;
mod matches;
mod names;
mod often;
mod options;
mod perks;
mod progress;
mod show;
mod skills;
mod strength;
mod tested;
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
coach strength <file> <output> [--seed N] [--threads N]
                         counts how strong each champion is in real matches, and proves it on the
                         half of them it was not counted from
coach force <output> [--matches 200] [--seed N] [--threads N]
                         how strong each champion is by the engine alone, in the same drawn matches
coach force --check <file> [--seed N] [--open]
                         whether real matches bear that list out, written in it; --open shows only
                         the half of them what is counted may be chosen by, and leaves the list alone
coach tested <file> <together> <skills> <outset> <output>
                         what real players have tried with each champion, which items, keystones and
                         first abilities they do not mix, how they rank up abilities and what they
                         begin with, which is all that is recommended: from how many matches had each
                         thing, each two of them, each order, and each starting item and three shards
coach draft <lane> [--vs ...] [--with ...] [--ban champion,...] [champion ...]
                         the best picks of a draft, and what it says of others
coach drafts <file>      the table of strength against matches it was not made from
coach facts <file> [--matches 200 | --all] [--seed N] [--tier iron|gold|diamond] [--threads N]
                         real matches against the simulator
coach fights <folder> [--all] [--near] [--where | --channels] [--matches N] [--seed N] [--threads N]
                         real fights one by one: does the simulator know who comes out ahead?
coach matches <folder> [<folder> ...] [--matches N] [--seed N] [--threads N]
                         public matches: does the bag the engine likes best win more of them?
coach follow <folder> [--champion X] [--each N] [--games N] [--seed N] [--threads N]
                         [--kept] [--whole N]
                         real purchases: did whoever bought what the engine tells win more?
coach often <file> [--tier iron|gold|diamond]
                         how often people fight in real matches, and with how many
coach progress <found> <output>
                         adds what `coach follow` found to the readings the app shows, and takes
                         none of them out
coach tune <file or folder> [--matches N] [--seed N] [--threads N]
                         the knobs of the simulator that real matches or fights support
A champion may carry a gold lead: --vs mid=Syndra+2000
LOLDIFF_TYPICAL names another table than resources/data/typical.json,
LOLDIFF_SHEETS another folder of sheets than target,
LOLDIFF_STRENGTH another table of strength than crates/coach/data/strength.json,
LOLDIFF_TESTED another table for `typical` than crates/coach/data/tested.json,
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
        ("strength", [file, output, rest @ ..]) => strength::run(file, output, rest),
        ("force", [first, rest @ ..]) => force::run(first, rest),
        ("tested", [file, together, skills, outset, output]) => {
            tested::run([file, together, skills, outset], output)
        }
        ("draft", [lane, rest @ ..]) => draft::run(lane, rest),
        ("drafts", [file]) => drafts::run(file),
        ("facts", [file, rest @ ..]) => facts::run(file, rest),
        ("fights", [folder, rest @ ..]) => fights::run(folder, rest),
        ("matches", [folder, ..]) if !folder.starts_with("--") => matches::run(rest),
        ("follow", [folder, rest @ ..]) => follow::run(folder, rest),
        ("often", [file, rest @ ..]) => often::run(file, rest),
        ("progress", [found, output]) => progress::run(found, output),
        ("tune", [from, rest @ ..]) => tune::run(from, rest),
        _ => Err(USAGE.to_string()),
    }
}
