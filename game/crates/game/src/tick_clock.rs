//! Turns the time that frames take into ticks. It is only arithmetic: it reads
//! no clock, so tests give it any frame times they like.

#[cfg(test)]
mod tests;

use sim::step::TICK_TIME;

/// The most ticks in one frame. The rest are dropped, so play slows down after
/// a stall and doesn't fall further behind (docs/spec/main-loop.md#the-tick).
const MAX_TICKS: u32 = 6;

#[derive(Debug, Default)]
pub struct TickClock {
    /// The time since the last tick, in seconds: less than one tick.
    behind: f32,
}

impl TickClock {
    /// How many ticks to run in a frame of this many seconds.
    pub fn ticks(&mut self, frame_time: f32) -> u32 {
        self.behind += frame_time;
        let due = (self.behind / TICK_TIME).floor();
        // Rounding can leave a little less than nothing.
        self.behind = (self.behind - due * TICK_TIME).max(0.0);
        (due as u32).min(MAX_TICKS)
    }

    /// How far it is from the last tick to the next, from 0 to 1.
    pub fn part(&self) -> f32 {
        (self.behind / TICK_TIME).min(1.0)
    }
}
