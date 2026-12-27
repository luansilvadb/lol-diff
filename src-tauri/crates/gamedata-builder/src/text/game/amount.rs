//! A number of an item effect: what it is by itself, which may grow with the champion's level,
//! plus what it adds for each stat of the owner; and how it differs for melee and ranged owners.

/// The value at the first level and at the last; equal when the level does not matter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub from: f64,
    pub to: f64,
}

impl Span {
    pub fn fixed(n: f64) -> Self {
        Self { from: n, to: n }
    }

    pub fn zip(self, other: Self, combine: impl Fn(f64, f64) -> f64) -> Self {
        Self { from: combine(self.from, other.from), to: combine(self.to, other.to) }
    }

    pub fn is_zero(self) -> bool {
        self.from == 0.0 && self.to == 0.0
    }

    pub fn grows(self) -> bool {
        self.from != self.to
    }

    pub fn mean(self) -> f64 {
        (self.from + self.to) / 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    AbilityPower,
    Armor,
    AttackDamage,
    MagicResist,
    CritChance,
    Health,
    Mana,
    Lethality,
}

/// The part of a stat that counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Total,
    Base,
    Bonus,
}

/// `ratio` times the stat: 0.5 is half of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    pub stat: Stat,
    pub scope: Scope,
    pub ratio: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Amount {
    pub flat: Span,
    pub terms: Vec<Term>,
    /// Shown as a percentage; the numbers are already in percent.
    pub percent: bool,
}

impl Amount {
    pub fn flat(flat: Span) -> Self {
        Self { flat, terms: Vec::new(), percent: false }
    }

    pub fn number(n: f64) -> Self {
        Self::flat(Span::fixed(n))
    }

    pub fn term(stat: Stat, scope: Scope, ratio: Span) -> Self {
        Self { flat: Span::fixed(0.0), terms: vec![Term { stat, scope, ratio }], percent: false }
    }

    pub fn plus(mut self, other: Self) -> Self {
        self.flat = self.flat.zip(other.flat, |a, b| a + b);
        for term in other.terms {
            match self.terms.iter_mut().find(|own| own.stat == term.stat && own.scope == term.scope) {
                Some(own) => own.ratio = own.ratio.zip(term.ratio, |a, b| a + b),
                None => self.terms.push(term),
            }
        }
        self.percent |= other.percent;
        self
    }

    pub fn scaled(mut self, by: Span) -> Self {
        self.flat = self.flat.zip(by, |a, b| a * b);
        for term in &mut self.terms {
            term.ratio = term.ratio.zip(by, |a, b| a * b);
        }
        self
    }

    /// Neither a number of its own nor a share of any stat.
    pub fn is_nothing(&self) -> bool {
        self.flat.is_zero() && self.terms.iter().all(|term| term.ratio.is_zero())
    }

    /// None when a stat changes it.
    pub fn constant(&self) -> Option<Span> {
        self.terms.is_empty().then_some(self.flat)
    }

    /// None when both sides depend on a stat.
    pub fn times(self, other: Self) -> Option<Self> {
        match (self.constant(), other.constant()) {
            (_, Some(by)) => Some(self.scaled(by)),
            (Some(by), None) => Some(other.scaled(by)),
            (None, None) => None,
        }
    }
}

/// `ranged` is None when it is the same as `melee`.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub melee: Amount,
    pub ranged: Option<Amount>,
}

impl Value {
    pub fn one(amount: Amount) -> Self {
        Self { melee: amount, ranged: None }
    }

    pub fn split(melee: Amount, ranged: Amount) -> Self {
        Self { ranged: (ranged != melee).then_some(ranged), melee }
    }

    pub fn ranged(&self) -> &Amount {
        self.ranged.as_ref().unwrap_or(&self.melee)
    }

    /// Nothing for melee and ranged owners alike.
    pub fn is_nothing(&self) -> bool {
        self.melee.is_nothing() && self.ranged().is_nothing()
    }

    pub fn map(self, change: impl Fn(Amount) -> Amount) -> Self {
        Self { melee: change(self.melee), ranged: self.ranged.map(change) }
    }

    /// The mean of what `read` says of the melee and of the ranged amount.
    pub fn mean(&self, read: impl Fn(&Amount) -> f64) -> f64 {
        (read(&self.melee) + read(self.ranged())) / 2.0
    }
}
