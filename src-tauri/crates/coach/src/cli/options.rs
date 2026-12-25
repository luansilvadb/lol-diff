//! What the commands over real matches take besides their file.

use coach::facts::Tier;

#[derive(Clone, Debug)]
pub struct Options {
    /// `None` for all there are.
    pub matches: Option<usize>,
    pub seed: u64,
    pub threads: usize,
    pub tier: Option<Tier>,
    /// Options that are only there or not, as they were written.
    pub flags: Vec<String>,
}

/// Reads the options; `flags` are the ones without a value that this command knows.
pub fn options(args: &[String], usual: Options, flags: &[&str]) -> Result<Options, String> {
    let mut out = usual;
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        let mut value = || left.next().ok_or(format!("{arg} needs a value"));
        let number = |text: &String| -> Result<u64, String> {
            text.parse().map_err(|_| format!("{text}: not a number"))
        };
        match arg.as_str() {
            "--all" => out.matches = None,
            "--matches" => out.matches = Some(number(value()?)? as usize),
            "--seed" => out.seed = number(value()?)?,
            "--threads" => out.threads = number(value()?)?.max(1) as usize,
            "--tier" => {
                let name = value()?;
                let found = Tier::ALL
                    .into_iter()
                    .find(|t| t.name().starts_with(name.as_str()));
                out.tier = Some(found.ok_or(format!("{name}: iron, gold or diamond"))?);
            }
            flag if flags.contains(&flag) => out.flags.push(flag.to_string()),
            other => return Err(format!("{other}: not an option of this command")),
        }
    }
    Ok(out)
}

impl Options {
    pub fn of(matches: Option<usize>) -> Options {
        Options {
            matches,
            seed: 1,
            threads: 10,
            tier: None,
            flags: Vec::new(),
        }
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|one| one == flag)
    }
}
