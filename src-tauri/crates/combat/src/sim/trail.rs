//! How much of something had been spent by when, wherever that changed pace.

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

    /// Whether anything was spent between the last reading and `when`, at the earliest.
    #[inline]
    pub fn reaches(&self, when: f64) -> bool {
        self.read < self.count && when > self.points[self.read].0
    }

    /// How much had been spent by `when`, which only moves on, and when what goes past `had` was,
    /// on average.
    pub fn read(&mut self, mut had: f64, when: f64) -> (f64, f64) {
        let (mut uses, mut moment) = (0.0, 0.0);
        let mut add = |from: f64, to: f64, new: f64| {
            uses += new;
            moment += new * 0.5 * (from + to);
        };
        while let Some(&(to, spent)) = self.known().get(self.read + 1).filter(|p| p.0 <= when) {
            let new = (spent - had).max(0.0);
            add(to - self.took(self.read, new), to, new);
            had = had.max(spent);
            self.read += 1;
        }
        let spent = self.between(self.read, when);
        let new = (spent - had).max(0.0);
        add(when - self.took(self.read, new), when, new);
        (spent, if uses > 0.0 { moment / uses } else { when })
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
            let uses = (more - less.max(had)).max(0.0);
            uses * (0.5 * (from + to) - now).max(0.0)
        });
        ends.sum()
    }

    /// Leaves only this part of what was spent past `had`.
    pub fn keep(&mut self, part: f64, had: f64) {
        for (_, spent) in &mut self.points[self.read..self.count] {
            *spent = had + (*spent - had).max(0.0) * part;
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
