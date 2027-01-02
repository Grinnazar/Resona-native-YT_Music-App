//! Keeps a story even on a machine that cannot draw it in time. 60 pictures per second that stumble look
//! worse than an even 45, so the speed goes first. Only when these are too many as well, the pictures get
//! smaller, and only if nobody has asked for a certain size.

/// Pictures per second when 60 are too many.
pub const SLOW: f32 = 45.0;
/// Size of the pictures along one side on every rung of the ladder. All rungs but the first are slow.
const SIZES: [f32; 6] = [1.0, 1.0, 0.86, 0.74, 0.62, 0.5];
/// Seconds of pictures that are judged together.
const LOOK: f32 = 1.5;
/// Seconds a new scene may take until everything is loaded.
const SETTLE: f32 = 2.0;
/// After so many seconds without a frame nobody was looking.
const HIDDEN: f32 = 2.0;
/// Even seconds until the rung above gets another chance, at first and at most.
const WAIT: [f32; 2] = [12.0, 120.0];

#[derive(Debug, Clone)]
pub struct Pace {
    /// Pictures per second somebody wants, and whether their size may change.
    asked: (f32, bool),
    rung: usize,
    /// Seconds and pictures since the last judgement. Below zero while a scene settles.
    secs: f32,
    pictures: f32,
    late: f32,
    /// Seconds without a new picture, now and at worst.
    gap: f32,
    worst: f32,
    /// Seconds without trouble on this rung, and how many it takes to try the one above.
    calm: f32,
    wait: f32,
    trying: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Self { asked: (0.0, false), rung: 0, secs: -SETTLE, pictures: 0.0, late: 0.0, gap: 0.0, worst: 0.0, calm: 0.0, wait: WAIT[0], trying: false }
    }
}

impl Pace {
    /// Somebody wants this many pictures per second. `sizes`: they may become smaller for it.
    pub fn ask(&mut self, rate: f32, sizes: bool) {
        if self.asked != (rate, sizes) {
            *self = Self { asked: (rate, sizes), ..Self::default() };
        }
    }

    /// Pictures per second that this machine can do.
    pub fn rate(&self) -> f32 {
        if self.rung > 0 { self.asked.0.min(SLOW) } else { self.asked.0 }
    }

    pub fn slow(&self) -> bool {
        self.rate() < self.asked.0
    }

    /// Size of the pictures along one side.
    pub fn size(&self) -> f32 {
        SIZES[self.rung]
    }

    /// Looks at the pictures from now on, after `pause` seconds.
    fn look(&mut self, pause: f32) {
        (self.secs, self.pictures, self.late, self.gap, self.worst) = (-pause, 0.0, 0.0, 0.0, 0.0);
    }

    /// A new scene has begun, or the music rests.
    pub fn settle(&mut self) {
        self.look(SETTLE);
    }

    /// Once per frame, `dt` seconds after the one before. `fresh`: it shows a new picture.
    pub fn step(&mut self, dt: f32, fresh: bool) {
        if dt > HIDDEN {
            return self.look(0.0);
        }
        let rate = self.rate();
        self.secs += dt;
        self.gap += dt;
        if self.secs > 0.0 {
            self.worst = self.worst.max(self.gap);
            if fresh {
                self.pictures += 1.0;
                self.late += f32::from(u8::from(self.gap * rate > 1.8));
            }
        }
        if fresh {
            self.gap = 0.0;
        }
        if self.secs < LOOK {
            return;
        }
        // One long gap is no reason: a new country was cut, or a cover came in.
        let even = self.pictures > 0.93 * rate * (self.secs - self.worst) && self.late < 0.1 * self.pictures.max(20.0);
        self.calm = if even { self.calm + self.secs } else { 0.0 };
        let last = if self.asked.1 { SIZES.len() - 1 } else { 1 };
        if !even && self.rung < last {
            self.rung += 1;
            if self.trying {
                // That was too early.
                self.wait = (self.wait * 2.0).min(WAIT[1]);
            }
            self.trying = false;
            tracing::debug!(rate = self.rate(), size = self.size(), "too much for this machine");
        } else if self.rung > 0 && self.calm > self.wait {
            self.rung -= 1;
            self.calm = 0.0;
            self.trying = true;
        }
        self.look(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows pictures for `secs` seconds on a machine that needs `work` seconds for each of them, on a
    /// screen with `hz` pictures per second. Returns how many of them were new, per second.
    fn show(p: &mut Pace, hz: f32, work: f32, secs: f32) -> f32 {
        let (mut now, mut owed, mut count) = (0.0, 0.0, 0.0);
        let mut fresh = false;
        while now < secs {
            // The screen waits for the graphics card.
            let dt = if fresh { (work * hz).ceil().max(1.0) / hz } else { 1.0 / hz };
            now += dt;
            owed = (owed + dt).min(0.1);
            let step = 1.0 / p.rate();
            fresh = owed + 1e-4 >= step;
            if fresh {
                owed -= step;
                count += 1.0;
            }
            p.step(dt, fresh);
        }
        count / secs
    }

    #[test]
    fn a_fast_machine_is_left_alone_on_every_screen() {
        for hz in [59.95, 60.0, 75.0, 90.0, 120.0, 144.0, 165.0, 240.0] {
            for asked in [20.0, 30.0, 60.0] {
                let mut p = Pace::default();
                p.ask(asked, true);
                let got = show(&mut p, hz, 0.004, 40.0);
                assert!((got / asked - 1.0).abs() < 0.03 && p.rung == 0, "{hz} Hz, {asked} asked: {got}");
            }
        }
    }

    #[test]
    fn a_machine_that_stumbles_at_sixty_gets_an_even_forty_five() {
        for (hz, work) in [(60.0, 0.018), (144.0, 0.0195), (120.0, 0.018), (75.0, 0.016)] {
            let mut p = Pace::default();
            p.ask(60.0, true);
            show(&mut p, hz, work, 6.0);
            assert!(p.slow() && p.rate() == SLOW && p.rung >= 1, "{hz} Hz: {p:?}");
        }
    }

    #[test]
    fn a_fixed_size_is_never_touched_and_a_free_one_only_after_the_speed() {
        let mut p = Pace::default();
        p.ask(60.0, false);
        show(&mut p, 60.0, 0.06, 30.0);
        assert!(p.rung == 1 && p.size() == 1.0 && p.rate() == SLOW);
        p.ask(60.0, true);
        assert!(p.rung == 0);
        let mut sizes = vec![];
        for _ in 0..20 {
            show(&mut p, 60.0, 0.06, 1.0);
            sizes.push((p.rate(), p.size()));
        }
        assert!(sizes.contains(&(60.0, 1.0)) && sizes.contains(&(45.0, 1.0)) && sizes.last() == Some(&(45.0, 0.5)), "{sizes:?}");
    }

    #[test]
    fn sixty_come_back_when_there_is_room_and_are_not_tried_all_the_time() {
        let mut p = Pace::default();
        p.ask(60.0, false);
        show(&mut p, 144.0, 0.0195, 6.0);
        assert!(p.slow());
        // The other program is done.
        show(&mut p, 144.0, 0.006, 16.0);
        assert!(!p.slow());
        // It never gets better: ever fewer tries.
        let mut tries = [0, 0];
        for part in &mut tries {
            let mut before = p.slow();
            for _ in 0..600 {
                show(&mut p, 144.0, 0.0195, 0.5);
                *part += u32::from(before && !p.slow());
                before = p.slow();
            }
        }
        assert!(tries[0] > 1 && tries[1] > 0 && tries[1] <= 3 && tries[1] < tries[0], "{tries:?}");
    }

    #[test]
    fn a_hitch_or_a_hidden_window_changes_nothing() {
        let mut p = Pace::default();
        p.ask(60.0, true);
        for _ in 0..30 {
            show(&mut p, 60.0, 0.006, 2.0);
            p.step(0.25, true);
        }
        // Somebody looked at another window for a while.
        p.step(500.0, false);
        show(&mut p, 60.0, 0.006, 5.0);
        assert_eq!(p.rung, 0);
    }
}
