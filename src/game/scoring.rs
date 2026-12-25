#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Score {
    current: u64,
    best: u64,
}

impl Score {
    pub fn with_best(best: u64) -> Self {
        Self { current: 0, best }
    }

    pub fn current(&self) -> u64 {
        self.current
    }

    pub fn best(&self) -> u64 {
        self.best
    }

    pub fn add(&mut self, points: u32) {
        self.current += u64::from(points);
        if self.current > self.best {
            self.best = self.current;
        }
    }

    pub fn reset(&mut self) {
        self.current = 0;
    }

    pub fn set_current(&mut self, current: u64) {
        self.current = current;
        if current > self.best {
            self.best = current;
        }
    }

    pub fn set_best(&mut self, best: u64) {
        self.best = best;
    }
}
