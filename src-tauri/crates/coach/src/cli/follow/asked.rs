//! The options of `coach follow`.

#[derive(Clone, Debug)]
pub struct Asked {
    pub champion: Option<String>,
    /// Decisions looked at of each champion.
    pub each: usize,
    /// The most matches of each champion looked at for runes and spells.
    pub games: usize,
    pub seed: u64,
    pub threads: usize,
    /// What was answered before counts as it is, and only what is missing is asked.
    pub kept: bool,
    /// Instead of anything else, decisions asked in full too, to see how often both agree.
    pub whole: Option<usize>,
}

pub fn read(args: &[String]) -> Result<Asked, String> {
    let mut out = Asked {
        champion: None,
        each: 1500,
        // All there are: a verdict of the runes asks for them.
        games: usize::MAX,
        seed: 1,
        threads: 4,
        kept: false,
        whole: None,
    };
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        if arg == "--kept" {
            out.kept = true;
            continue;
        }
        let value = left.next().ok_or(format!("{arg} needs a value"))?;
        let number = || -> Result<u64, String> {
            let told = value.parse();
            told.map_err(|_| format!("{value}: not a number"))
        };
        match arg.as_str() {
            "--champion" => out.champion = Some(value.clone()),
            "--each" => out.each = number()? as usize,
            "--games" => out.games = number()? as usize,
            "--seed" => out.seed = number()?,
            "--threads" => out.threads = number()?.max(1) as usize,
            "--whole" => out.whole = Some(number()? as usize),
            other => return Err(format!("{other}: not an option of this command")),
        }
    }
    Ok(out)
}
