//! The default text of a key, cut where it turns to another form. A form the game gives no words
//! of its own is told of there and nowhere else, and only the stretch that tells of it may be held
//! against its pieces: the rest must be kept by the default form, or one form would hide another.

/// Words of the default text and whom they are held against.
#[derive(Debug, Default)]
pub(super) struct Stretch<'a> {
    pub words: String,
    /// The form the words speak of; None is the default one.
    pub of: Option<&'a str>,
    /// Forms they may speak of too, the text not telling: what only these keep is left in doubt.
    pub maybe: Vec<&'a str>,
}

// A paragraph as a player reads it, without the markup.
fn bare(paragraph: &str) -> String {
    let parts = paragraph.split('<').enumerate();
    let read = parts.map(|(at, part)| if at == 0 { part } else { part.split_once('>').map_or(part, |(_, text)| text) });
    read.collect::<String>().trim().to_string()
}

// The text cut at its breaks, each paragraph with its markup, which tells sentences apart.
fn paragraphs(words: &str) -> Vec<String> {
    let marked = ["<br", "<hr", "<li"].iter().fold(words.to_string(), |text, at| text.replace(at, &format!("\n{at}")));
    marked.lines().filter(|line| !bare(line).is_empty()).map(str::to_string).collect()
}

// "Spider Form" of "Spider Form: Lunges...". The game heads the parts of one ability with
// "Passive" and "Active", which are no forms.
fn label(paragraph: &str) -> Option<&str> {
    let (head, rest) = paragraph.split_once(':')?;
    let short = head.len() <= 40 && !head.contains(['.', '!', '?', ',']);
    let heads = head.starts_with(char::is_uppercase) && (rest.is_empty() || rest.starts_with(' '));
    let part = head.starts_with("Passive") || head.starts_with("Active");
    (short && heads && !part).then_some(head)
}

// "ShadowAssassin" is "shadow" and "assassin", "QBurrowed" is "burrowed": the key's letter and
// other scraps name nothing.
fn words_of(name: &str) -> Vec<String> {
    let letters: Vec<char> = name.chars().collect();
    let mut words = vec![String::new()];
    for (i, letter) in letters.iter().enumerate() {
        let after_small = i > 0 && letters[i - 1].is_lowercase();
        let before_small = letters.get(i + 1).is_some_and(|next| next.is_lowercase());
        if !letter.is_alphanumeric() || (letter.is_uppercase() && (after_small || before_small)) {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut().filter(|_| letter.is_alphanumeric()) {
            word.extend(letter.to_lowercase());
        }
    }
    words.retain(|word| word.len() > 2);
    words
}

// Whether the label says every word of the form's name.
fn names(label: &str, form: &str) -> bool {
    let said: Vec<String> = label.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect();
    let name = words_of(form);
    !name.is_empty() && name.iter().all(|word| said.contains(word))
}

// A label names its form. One that names none heads the default form where the text opens with
// it; further on it heads the only form left to name, or nobody can tell which of those left.
fn turn<'a>(label: &str, opens: bool, forms: &[&'a str], left: &[&'a str]) -> Stretch<'a> {
    let mut turned = Stretch::default();
    turned.of = forms.iter().copied().find(|form| names(label, form));
    if turned.of.is_none() && !opens {
        match left {
            [only] => turned.of = Some(only),
            _ => turned.maybe = left.to_vec(),
        }
    }
    turned
}

/// The stretches of the default text `words` of a key with the other `forms`, of which `mute` have
/// no words of their own.
pub(super) fn cut<'a>(words: &str, forms: &[&'a str], mute: &[&'a str]) -> Vec<Stretch<'a>> {
    let paragraphs = paragraphs(words);
    let read: Vec<String> = paragraphs.iter().map(|paragraph| bare(paragraph)).collect();
    let labels: Vec<&str> = read.iter().filter_map(|paragraph| label(paragraph)).collect();
    let left: Vec<&str> = mute.iter().copied().filter(|form| !labels.iter().any(|l| names(l, form))).collect();
    // A text with no label at all does not tell the forms apart.
    let unlabelled = if labels.is_empty() { mute.to_vec() } else { Vec::new() };
    let mut current = Stretch { maybe: unlabelled, ..Stretch::default() };
    let mut all: Vec<Stretch> = Vec::new();
    for (index, paragraph) in paragraphs.iter().enumerate() {
        if let Some(label) = label(&read[index]) {
            current = turn(label, index == 0, forms, &left);
        }
        // One stretch for each owner, so that a promise is told of once.
        let known = all.iter().position(|one| one.of == current.of && one.maybe == current.maybe);
        let at = known.unwrap_or_else(|| {
            all.push(Stretch { of: current.of, maybe: current.maybe.clone(), words: String::new() });
            all.len() - 1
        });
        all[at].words.push_str(paragraph);
        all[at].words.push_str("<br><br>");
    }
    all
}
