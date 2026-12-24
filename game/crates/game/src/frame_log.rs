//! How long the frames of a windowed run took, summed up when it ends
//! (docs/spec/debug-tools.md#the-frame-log). It reads no clock: `App` does.

#[cfg(test)]
mod tests;

use std::time::Duration;

/// Left out: opening the window, and the first pictures.
const SKIPPED: Duration = Duration::from_secs(1);

/// What is measured of each frame: the rows of the summary.
const ROWS: [&str; 7] = ["frame", "work", "ticks", "scene", "screen", "rest", "wait"];

/// How long `draw_frame` took for each part of a frame.
#[derive(Debug, Default, Clone, Copy)]
pub struct Parts {
    /// Reading the input and running the ticks that are due.
    pub ticks: Duration,
    /// Drawing the scene, the player and the debug overlay.
    pub scene: Duration,
    /// A menu, or in play the prompt and the open screen.
    pub screen: Duration,
}

#[derive(Default)]
pub struct FrameLog {
    frames: Vec<Frame>,
    /// How many weren't shown, after `SKIPPED`.
    not_shown: u32,
    /// When the last frame was shown. `None` if it wasn't.
    last_shown: Option<Duration>,
}

struct Frame {
    /// When it was shown, in seconds from the start of the first frame.
    at: f32,
    /// In milliseconds, in the order of `ROWS`.
    times: [f32; ROWS.len()],
}

/// Of one row, in milliseconds.
#[derive(Debug, PartialEq)]
struct Stats {
    mean: f32,
    /// The 99th percentile, by nearest rank: always a time that was measured.
    p99: f32,
    slowest: f32,
    /// When the slowest was shown, in seconds.
    slowest_at: f32,
}

impl FrameLog {
    /// `start` and `end` are measured from the start of the first frame.
    /// `waited` is what `WindowSurface::show` returned: how long it waited for
    /// the display, or `None` if the frame wasn't shown.
    pub fn add(&mut self, start: Duration, end: Duration, parts: Parts, waited: Option<Duration>) {
        let Some(wait) = waited else {
            if end >= SKIPPED {
                self.not_shown += 1;
            }
            self.last_shown = None;
            return;
        };
        let Some(last) = self.last_shown.replace(end) else {
            return;
        };
        if last < SKIPPED {
            return;
        }
        let frame = end.saturating_sub(last);
        let work = end.saturating_sub(start).saturating_sub(wait);
        let Parts {
            ticks,
            scene,
            screen,
        } = parts;
        let rest = work.saturating_sub(ticks + scene + screen);
        let times = [frame, work, ticks, scene, screen, rest, wait];
        self.frames.push(Frame {
            at: end.as_secs_f32(),
            times: times.map(|time| time.as_secs_f32() * 1000.0),
        });
    }

    /// What is printed when the run ends. `size` is the window's, in the
    /// display's pixels.
    pub fn summary(&self, vsync: bool, (width, height): (u32, u32)) -> String {
        let build = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        };
        let vsync = if vsync { "on" } else { "off" };
        let mut summary = format!(
            "Frame times in ms: {} frames, {} not shown, the first second left out\n\
             {build} build, vsync {vsync}, window {width}x{height}\n",
            self.frames.len(),
            self.not_shown,
        );
        if self.frames.is_empty() {
            return summary;
        }
        summary += &format!("{:<8}{:>10}{:>10}{:>10}\n", "", "mean", "99%", "slowest");
        for (row, name) in ROWS.into_iter().enumerate() {
            let times = self.frames.iter().map(|frame| (frame.times[row], frame.at));
            if let Some(stats) = stats(times) {
                summary += &format!(
                    "{name:<8}{:>10.3}{:>10.3}{:>10.3}  (at {:.1} s)\n",
                    stats.mean, stats.p99, stats.slowest, stats.slowest_at
                );
            }
        }
        summary
    }
}

/// Each time is with when it was measured. `None` if there are no times.
fn stats(times: impl Iterator<Item = (f32, f32)>) -> Option<Stats> {
    let mut times: Vec<(f32, f32)> = times.collect();
    times.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    let &(slowest, slowest_at) = times.last()?;
    let sum: f64 = times.iter().map(|&(time, _)| f64::from(time)).sum();
    let (p99, _) = times[(times.len() * 99).div_ceil(100) - 1];
    Some(Stats {
        mean: (sum / times.len() as f64) as f32,
        p99,
        slowest,
        slowest_at,
    })
}
