//! Notices where the player struggles, and repeats these parts slowly until they are easy

/// Seconds of thinking that count as a mistake
const HESITATION: f32 = 1.5;
/// Seconds to get ready before the part, the same as before a song
pub const RUN_UP: f32 = 3.0;
/// Notes at the very edge of a part belong to the bar that they start
pub const EDGE: f32 = 0.02;
const SPEEDS: [f32; 4] = [0.5, 0.7, 0.85, 1.0];
/// Nobody should get stuck in one place
const MAX_PASSES: u32 = 10;

/// Part of the song, in seconds
pub type Span = (f32, f32);

/// Collects places with mistakes
#[derive(Default)]
pub struct Tracker {
    marks: Vec<f32>,
    waited: f32,
    /// Getting ready to play does not count
    has_started: bool,
}

impl Tracker {
    pub fn hit(&mut self) {
        self.has_started = true;
    }

    pub fn miss(&mut self, at: f32) {
        self.marks.push(at);
    }

    /// Call on every frame, `is_waiting` for the player
    pub fn update(&mut self, at: f32, is_waiting: bool, delta: f32) {
        if !is_waiting || !self.has_started {
            self.waited = 0.0;
            return;
        }
        let before = self.waited;
        self.waited += delta;
        if before < HESITATION && self.waited >= HESITATION {
            self.marks.push(at);
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn mistakes(&self) -> usize {
        self.marks.len()
    }

    /// At most three of the worst parts, in the order of the song
    pub fn trouble(&self, measures: &[f32], end: f32) -> Vec<Span> {
        const MOST: usize = 3;
        const LEAST_MARKS: usize = 2;

        let mut parts = parts(measures, end);
        let marks = |(from, to): &Span| {
            let inside = |at: &&f32| (*from..*to).contains(*at);
            self.marks.iter().filter(inside).count()
        };
        parts.retain(|part| marks(part) >= LEAST_MARKS);
        parts.sort_by_key(|part| std::cmp::Reverse(marks(part)));

        let mut worst: Vec<Span> = Vec::new();
        for part in parts {
            if worst.len() < MOST && worst.iter().all(|w| part.1 <= w.0 || part.0 >= w.1) {
                worst.push(part);
            }
        }
        worst.sort_by(|a, b| a.0.total_cmp(&b.0));
        worst
    }
}

/// Whole bars, long enough to make sense on their own. They overlap
fn parts(measures: &[f32], end: f32) -> Vec<Span> {
    const LENGTH: f32 = 4.0;

    let starts: Vec<f32> = measures.iter().copied().filter(|m| *m < end).collect();
    let starts = if starts.is_empty() { vec![0.0] } else { starts };
    starts
        .iter()
        .enumerate()
        .map(|(i, &from)| {
            let to = starts[i + 1..].iter().find(|to| **to - from >= LENGTH);
            (from, to.copied().unwrap_or(end))
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Again,
    Faster,
    Slower,
    /// It goes well at full speed, the next one please
    Learned,
    /// Enough for today
    Skipped,
}

pub struct Practice {
    parts: Vec<Span>,
    current: usize,
    speed: usize,
    passes: u32,
}

impl Practice {
    /// `None` if there is nothing to practice
    pub fn new(parts: Vec<Span>) -> Option<Self> {
        (!parts.is_empty()).then_some(Self {
            parts,
            current: 0,
            speed: 0,
            passes: 0,
        })
    }

    pub fn part(&self) -> Option<Span> {
        self.parts.get(self.current).copied()
    }

    /// Number of the part, and how many are there
    pub fn progress(&self) -> (usize, usize) {
        (self.current + 1, self.parts.len())
    }

    pub fn speed(&self) -> f32 {
        SPEEDS[self.speed]
    }

    /// 0..=1
    pub fn steps_done(&self) -> f32 {
        self.speed as f32 / SPEEDS.len() as f32
    }

    /// Call at the end of the part
    pub fn pass(&mut self, mistakes: usize, notes: usize) -> Outcome {
        self.passes += 1;
        // One slip in a longer part is fine
        let is_good = mistakes <= notes / 8;
        let is_bad = mistakes * 3 > notes.max(3);

        let outcome = if is_good && self.speed + 1 == SPEEDS.len() {
            Outcome::Learned
        } else if self.passes >= MAX_PASSES {
            Outcome::Skipped
        } else if is_good {
            Outcome::Faster
        } else if is_bad && self.speed > 0 {
            Outcome::Slower
        } else {
            Outcome::Again
        };

        match outcome {
            Outcome::Faster => self.speed += 1,
            Outcome::Slower => self.speed -= 1,
            Outcome::Learned | Outcome::Skipped => {
                self.current += 1;
                self.speed = 0;
                self.passes = 0;
            }
            Outcome::Again => {}
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measures() -> Vec<f32> {
        (0..20).map(|i| i as f32 * 2.0).collect()
    }

    #[test]
    fn finds_the_worst_parts() {
        let mut tracker = Tracker::default();
        for at in [1.0, 10.1, 10.5, 11.0, 13.9, 30.5, 30.6, 39.0] {
            tracker.miss(at);
        }
        let trouble = tracker.trouble(&measures(), 40.0);
        assert_eq!(trouble.len(), 2);
        assert_eq!(trouble[0], (10.0, 14.0));
        assert!(trouble[1].0 <= 30.5 && trouble[1].1 >= 30.6);

        tracker.clear();
        assert!(tracker.trouble(&measures(), 40.0).is_empty());
    }

    #[test]
    fn long_thinking_is_marked_once() {
        let mut tracker = Tracker::default();
        let mut think = |time: f32| {
            for _ in 0..(time * 10.0) as usize {
                tracker.update(5.0, true, 0.1);
            }
            tracker.update(5.0, false, 0.1);
            tracker.hit();
            tracker.mistakes()
        };
        // Nothing before the first note
        assert_eq!(think(10.0), 0);
        assert_eq!(think(1.0), 0);
        assert_eq!(think(10.0), 1);
        assert_eq!(think(2.0), 2);
    }

    #[test]
    fn speeds_up_and_slows_down() {
        let mut practice = Practice::new(vec![(0.0, 4.0), (8.0, 12.0)]).unwrap();
        assert_eq!(practice.pass(5, 8), Outcome::Again);
        assert_eq!(practice.pass(1, 8), Outcome::Faster);
        assert_eq!(practice.pass(2, 8), Outcome::Again);
        assert_eq!(practice.pass(5, 8), Outcome::Slower);
        for _ in 0..3 {
            assert_eq!(practice.pass(0, 8), Outcome::Faster);
        }
        assert_eq!(practice.speed(), 1.0);
        assert_eq!(practice.pass(0, 8), Outcome::Learned);
        assert_eq!((practice.speed(), practice.progress()), (0.5, (2, 2)));
        for _ in 0..9 {
            assert_eq!(practice.pass(8, 8), Outcome::Again);
        }
        assert_eq!(practice.pass(8, 8), Outcome::Skipped);
        assert_eq!(practice.part(), None);
        assert!(Practice::new(Vec::new()).is_none());
    }
}
