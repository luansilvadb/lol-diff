mod args;
mod build;
mod cases;
mod facts;
mod load;
mod names;
mod often;
mod show;
mod tune;
mod typical;
mod worth;

const USAGE: &str = "\
coach build <champion> [lane] [--vs lane=champion,...] [--with lane=champion,...]
            [--minute N] [--gold N] [--items id-or-name,...] [--threads N]
            [--explain] [--steady]
coach cases <file>       one situation a line: name | what `build` takes
coach worth <file or list>   what 1000 gold of each stat gives (list: Kalista bot, Ekko mid)
coach typical <output> [rounds]   makes the table of usual builds
coach facts <file>       real matches against the simulator
coach often <file>       how often people fight in real matches, and with how many
coach tune <file> [seed] the knobs of the simulator that real matches support
A champion may carry a gold lead: --vs mid=Syndra+2000
LOLDIFF_TYPICAL names another table than target/typical/typical.json";

pub fn run(args: &[String]) -> Result<(), String> {
    let Some((command, rest)) = args.split_first() else {
        return Err(USAGE.to_string());
    };
    match (command.as_str(), rest) {
        ("build", rest) if !rest.is_empty() => build::run(rest),
        ("cases", [file]) => cases::run(file),
        ("worth", [what]) => worth::run(what),
        ("typical", [output]) => typical::run(output, None),
        ("typical", [output, rounds]) => typical::run(output, Some(rounds)),
        ("facts", [file]) => facts::run(file),
        ("often", [file]) => often::run(file),
        ("tune", [file]) => tune::run(file, None),
        ("tune", [file, seed]) => tune::run(file, Some(seed)),
        _ => Err(USAGE.to_string()),
    }
}
