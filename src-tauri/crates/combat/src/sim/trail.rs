//! How much of something had been spent by when, wherever that changed pace.

use super::smooth::Bounds;

/// Points kept: what an ability needs in nearly every fight. They are held in place, because a
/// fight has forty of these and asking for memory for each took a twentieth of its time.
const POINTS: usize = 32;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Trail {
    points: [(f64, f64); POINTS],
    count: usize,
    /// The last point gone by.
    read: usize,
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            points: [(0.0, 0.0); POINTS],
            count: 0,
            read: 0,
        }
    }
}

impl Trail {
    /// `after` in all by `until`, evenly since `from`, when it was `before`.
    #[inline]
    pub fn add(&mut self, (from, before): (f64, f64), (until, after): (f64, f64)) {
        if self.count == 0 || self.points[self.count - 1].0 < from {
            self.push((from, before));
        }
        self.push((until, after));
    }

    fn push(&mut self, point: (f64, f64)) {
        if self.count == POINTS {
            self.drop_one();
        }
        self.points[self.count] = point;
        self.count += 1;
    }

    /// Makes room by the point whose loss changes the least: the one nearest to the line between
    /// those beside it, for the shortest time.
    #[cold]
    fn drop_one(&mut self) {
        let mut least = (f64::INFINITY, 1);
        for n in (1..self.count - 1).filter(|&n| n != self.read) {
            let [(from, less), (at, spent), (to, more)] = [n - 1, n, n + 1].map(|n| self.points[n]);
            let off = (spent - less) * (to - from) - (more - less) * (at - from);
            if off.abs() < least.0 {
                least = (off.abs(), n);
            }
        }
        self.points.copy_within(least.1 + 1.., least.1);
        self.count -= 1;
        if least.1 < self.read {
            self.read -= 1;
        }
    }

    /// Lets go of what came before the last reading, a few points at a time: once full, each new
    /// point would have to go through all of them to make room.
    #[inline]
    pub fn forget(&mut self) {
        if self.read >= POINTS / 4 {
            self.points.copy_within(self.read..self.count, 0);
            self.count -= self.read;
            self.read = 0;
        }
    }

    /// Whether anything was spent between the last reading and `when`, at the earliest.
    #[inline]
    pub fn reaches(&self, when: f64) -> bool {
        self.read < self.count && when > self.points[self.read].0
    }

    /// How much had been spent by `when`, which only moves on, and when what goes past `had` was: on
    /// average, and for how long before and after that. The last comes from how spread it was: a
    /// crumb left from much earlier must not count as when it all began.
    pub fn read(&mut self, mut had: f64, when: f64) -> (f64, f64, f64) {
        let (mut uses, mut moment, mut square) = (0.0, 0.0, 0.0);
        let mut add = |from: f64, to: f64, new: f64| {
            let (from, to) = (when - from, when - to);
            uses += new;
            moment += new * 0.5 * (from + to);
            square += new * (from * from + from * to + to * to) / 3.0;
        };
        while let Some(&(to, spent)) = self.known().get(self.read + 1).filter(|p| p.0 <= when) {
            let new = (spent - had).at_least(0.0);
            add(to - self.took(self.read, new), to, new);
            had = had.at_least(spent);
            self.read += 1;
        }
        let spent = self.between(self.read, when);
        let new = (spent - had).at_least(0.0);
        add(when - self.took(self.read, new), when, new);
        if uses < f64::MIN_POSITIVE {
            return (spent, when, 0.0);
        }
        let ago = moment / uses;
        // Half the length of an even stretch as spread as it was.
        let half = (3.0 * (square / uses - ago * ago).at_least(0.0)).sqrt();
        (spent, when - ago, half)
    }

    /// How much had been spent by a moment before the last one read.
    pub fn by_then(&self, when: f64) -> f64 {
        let past = &self.known()[..(self.read + 1).min(self.count)];
        let after = past.partition_point(|point| point.0 <= when);
        self.between(after.saturating_sub(1), when)
    }

    /// Everything spent past `had`, each part times how long after `now` it was.
    pub fn ahead(&self, had: f64, now: f64) -> f64 {
        let ends = self.known().windows(2).skip(self.read).map(|ends| {
            let [(from, less), (to, more)] = [ends[0], ends[1]];
            let uses = (more - less.at_least(had)).at_least(0.0);
            uses * (0.5 * (from + to) - now).at_least(0.0)
        });
        ends.sum()
    }

    /// Takes `uses` off the last that were spent.
    pub fn undo(&mut self, uses: f64) {
        if let Some((_, spent)) = self.points[..self.count].last_mut() {
            *spent -= uses;
        }
    }

    /// Leaves only this part of what was spent past `had`.
    pub fn keep(&mut self, part: f64, had: f64) {
        for (_, spent) in &mut self.points[self.read..self.count] {
            *spent = had + (*spent - had).at_least(0.0) * part;
        }
    }

    fn known(&self) -> &[(f64, f64)] {
        &self.points[..self.count]
    }

    /// How long the pace after a point takes to spend `uses`.
    fn took(&self, at: usize, uses: f64) -> f64 {
        match (self.known().get(at), self.known().get(at + 1)) {
            (Some(&(from, less)), Some(&(to, more))) if uses > 0.0 && more > less => {
                (to - from) * uses / (more - less)
            }
            _ => 0.0,
        }
    }

    fn between(&self, at: usize, when: f64) -> f64 {
        let Some(&(from, less)) = self.known().get(at) else {
            return 0.0;
        };
        match self.known().get(at + 1) {
            Some(&(to, more)) if when > from => less + (more - less) * (when - from) / (to - from),
            _ => less,
        }
    }
}
