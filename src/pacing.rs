//! Even frame times. The display shows a new picture at fixed moments (60 a second), but the time the game measures
//! between its frames wobbles about that, as the threads and the GPU happen to line up. A hero moved by that wobbling
//! time takes uneven steps, and the world seems to shiver about them as they run, though nothing is slow.
//!
//! So the game's clock is advanced in whole display intervals: a frame that is shown for one interval moves the world
//! by one interval's time, one shown for two (a frame that missed its moment) by two. What was measured and not yet
//! spent is carried over to the next frame, so the clock keeps with the wall clock. (Taking the mean of the last few
//! frame times instead, as before, spread a missed frame's time over the frames after it: the world fell behind and
//! then hurried to catch up, a small jolt with every missed frame.)
//!
//! Where no steady display interval can be made out (a window on a desktop without vsync), the mean is taken still.

use bevy::prelude::*;
use bevy::time::{TimeSystems, TimeUpdateStrategy};
use std::time::{Duration, Instant};

/// How many frames the mean is taken over (where no display interval is made out).
const N: usize = 6;
/// How many frame times the display interval is judged from.
const H: usize = 120;
/// The display rates a frame interval is matched to.
const RATES: [f32; 9] = [30.0, 45.0, 48.0, 50.0, 60.0, 72.0, 90.0, 120.0, 144.0];

/// The paced time of the last frame, in real seconds: what the camera and everything else that runs on while the game
/// is paused (or slowed for a heavy blow) steps by; and how evenly the frames come, for the FPS display.
#[derive(Resource, Clone, Copy, Debug)]
pub struct FrameClock {
    /// paced seconds this frame (not slowed, not paused)
    pub dt: f32,
    /// as measured
    pub raw: f32,
    /// the display interval made out, if any
    pub period: Option<f32>,
    /// frames that missed their moment (shown for two intervals or more), in the last ten seconds
    pub missed: u32,
    /// the longest frame in the last ten seconds, in seconds
    pub worst: f32,
}

impl Default for FrameClock {
    fn default() -> Self {
        Self { dt: 1.0 / 60.0, raw: 1.0 / 60.0, period: None, missed: 0, worst: 0.0 }
    }
}

#[derive(Resource)]
struct Pacer {
    last: Option<Instant>,
    mean: [f32; N],
    n: usize,
    i: usize,
    /// recent frame times, to make out the display interval from
    hist: [f32; H],
    hn: usize,
    hi: usize,
    period: Option<f32>,
    /// a new interval made out, waiting to be seen twice before it is taken
    candidate: Option<f32>,
    /// measured time not yet given to the clock (may be a little below zero)
    owed: f32,
    /// (seconds into the window, missed frames, longest frame) for the last ten seconds and the ten before
    window: (f32, u32, f32),
    shown: (u32, f32),
}

impl Default for Pacer {
    fn default() -> Self {
        Self {
            last: None,
            mean: [0.0; N],
            n: 0,
            i: 0,
            hist: [0.0; H],
            hn: 0,
            hi: 0,
            period: None,
            candidate: None,
            owed: 0.0,
            window: (0.0, 0, 0.0),
            shown: (0, 0.0),
        }
    }
}

/// The display interval the recent frame times show: the shorter frames (a third of them are shorter still) lie
/// close to one of the usual rates.
fn make_out(times: &[f32]) -> Option<f32> {
    if times.len() < 30 {
        return None;
    }
    let mut s: Vec<f32> = times.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let low = s[s.len() / 3];
    // (and they must be steady: the frame at a third and the one at a sixth close together)
    let lower = s[s.len() / 6];
    if (low - lower) / low > 0.15 {
        return None;
    }
    RATES
        .iter()
        .map(|r| 1.0 / r)
        .filter(|p| ((low - p) / p).abs() < 0.1)
        .min_by(|a, b| ((low - a).abs()).partial_cmp(&(low - b).abs()).unwrap())
}

/// The step the clock takes for a frame of `raw` seconds, given the interval and what is owed.
fn quantise(raw: f32, period: f32, owed: &mut f32) -> (f32, u32) {
    *owed += raw;
    let n = ((*owed / period).round() as i64).clamp(1, 8) as u32;
    let dt = n as f32 * period;
    // (a frame is shown for one interval at the least: a short one is taken as a whole interval, and what it took
    // too much is not owed back further than half an interval, lest one long frame later be cut short)
    *owed = (*owed - dt).max(-0.5 * period);
    (dt, n)
}

fn pace(mut p: ResMut<Pacer>, mut strategy: ResMut<TimeUpdateStrategy>, mut clock: ResMut<FrameClock>) {
    let now = Instant::now();
    let Some(last) = p.last.replace(now) else { return };
    let raw = (now - last).as_secs_f32();
    // (after a long stall, such as the app sent to the background and brought back, start afresh, as one plain frame)
    if raw > 0.5 {
        p.n = 0;
        p.i = 0;
        p.owed = 0.0;
        let dt = p.period.unwrap_or(1.0 / 60.0);
        *strategy = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(dt));
        *clock = FrameClock { dt, raw, ..*clock };
        return;
    }
    // the display interval, judged every half second from the last two seconds
    let hi = p.hi;
    p.hist[hi] = raw;
    p.hi = (hi + 1) % H;
    p.hn = (p.hn + 1).min(H);
    if p.hi.is_multiple_of(30) {
        let found = make_out(&p.hist[..p.hn]);
        if found == p.period {
            p.candidate = None;
        } else if found == p.candidate {
            p.period = found;
            p.owed = 0.0;
            p.candidate = None;
        } else {
            p.candidate = found;
        }
    }
    // the mean, for when there is none
    let i = p.i;
    p.mean[i] = raw;
    p.i = (i + 1) % N;
    p.n = (p.n + 1).min(N);
    let mean = p.mean[..p.n].iter().sum::<f32>() / p.n as f32;
    let (dt, missed) = match p.period {
        Some(period) => {
            let mut owed = p.owed;
            let (dt, n) = quantise(raw, period, &mut owed);
            p.owed = owed;
            (dt, n >= 2)
        }
        None => (mean, raw > mean * 1.6),
    };
    *strategy = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(dt));
    // how evenly they came, over ten seconds
    p.window.0 += raw;
    p.window.1 += missed as u32;
    p.window.2 = p.window.2.max(raw);
    if p.window.0 >= 10.0 {
        p.shown = (p.window.1, p.window.2);
        p.window = (0.0, 0, 0.0);
    }
    let (wm, ww) = (p.window.1.max(p.shown.0), p.window.2.max(p.shown.1));
    *clock = FrameClock { dt, raw, period: p.period, missed: wm, worst: ww };
}

pub struct PacingPlugin;

impl Plugin for PacingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FrameClock>();
        // (EMBERVILLAGE_RAW_TIME=1: the measured times as they come, to compare)
        if std::env::var("EMBERVILLAGE_RAW_TIME").is_ok() {
            app.add_systems(First, raw_clock.after(TimeSystems));
            return;
        }
        app.init_resource::<Pacer>().add_systems(First, pace.before(TimeSystems));
    }
}

fn raw_clock(time: Res<Time<Real>>, mut clock: ResMut<FrameClock>) {
    let dt = time.delta_secs();
    *clock = FrameClock { dt, raw: dt, ..*clock };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_out_sixty() {
        let t: Vec<f32> = (0..120).map(|i| if i % 7 == 0 { 0.0333 } else { 0.0158 + (i % 5) as f32 * 0.0004 }).collect();
        assert_eq!(make_out(&t), Some(1.0 / 60.0));
        let t: Vec<f32> = (0..120).map(|i| 0.011 + (i % 3) as f32 * 0.0002).collect();
        assert_eq!(make_out(&t), Some(1.0 / 90.0));
        // (no vsync: all over the place)
        let t: Vec<f32> = (0..120).map(|i| 0.004 + (i * 37 % 23) as f32 * 0.001).collect();
        assert_eq!(make_out(&t), None);
    }

    #[test]
    fn whole_intervals_and_keeps_time() {
        let p = 1.0 / 60.0;
        let mut owed = 0.0;
        // wobbling about one interval: one interval each
        for raw in [0.015, 0.018, 0.0162, 0.0171, 0.0158] {
            assert_eq!(quantise(raw, p, &mut owed).1, 1);
        }
        // a missed frame: two
        assert_eq!(quantise(0.0335, p, &mut owed).1, 2);
        // in sum the clock keeps with the measured time
        let mut owed = 0.0;
        let mut sum = 0.0;
        let mut real = 0.0;
        for i in 0..600 {
            let raw = if i % 11 == 0 { 0.034 } else { 0.0155 + (i % 4) as f32 * 0.0008 };
            real += raw;
            sum += quantise(raw, p, &mut owed).0;
        }
        assert!((sum - real).abs() < p, "{sum} vs {real}");
    }
}
