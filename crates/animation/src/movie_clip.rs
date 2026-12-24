//! Frame-by-frame 2D sprite clips: a sequence of atlas frames with per-frame
//! durations, played once or looped, advanced by elapsed time.
//!
//! Sampling is a pure function of the accumulated time, so the visible frame
//! does not depend on how the time was split into update steps (60 Hz and
//! 30 Hz land on the same frame). [`MoviePlayer`] turns that into state:
//! play / stop / switch, a frame-change event and one completion event for a
//! non-looping clip.

/// Rejected clip data.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum ClipError {
    /// A clip needs at least one frame.
    #[error("clip has no frames")]
    Empty,
    /// Every frame needs a positive, finite duration.
    #[error("frame {index} has duration {duration} (must be positive and finite)")]
    InvalidDuration {
        /// Index of the offending frame.
        index: usize,
        /// Its duration.
        duration: f32,
    },
}

/// One frame of a clip: atlas index and seconds it stays visible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Index in the sprite sheet.
    pub atlas_index: u32,
    /// Seconds the frame is shown.
    pub duration: f32,
}

impl Frame {
    /// Frame `atlas_index` shown for `duration` seconds.
    pub const fn new(atlas_index: u32, duration: f32) -> Self {
        Self {
            atlas_index,
            duration,
        }
    }
}

/// The frame shown at one time, with its position in the clip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameSample {
    /// Position in the clip (0-based).
    pub index: u32,
    /// Atlas index of that frame.
    pub atlas_index: u32,
    /// Seconds into the frame itself.
    pub local_time: f32,
    /// True when a non-looping clip reached its end.
    pub finished: bool,
}

/// A frame sequence with a loop flag and its total duration.
#[derive(Debug, Clone, PartialEq)]
pub struct MovieClip {
    frames: Vec<Frame>,
    looping: bool,
    total: f32,
}

impl MovieClip {
    /// Clip of `frames`, looped or played once.
    ///
    /// # Errors
    ///
    /// [`ClipError::Empty`] for no frames, [`ClipError::InvalidDuration`] for
    /// a non-positive or non-finite frame duration.
    pub fn new(frames: impl IntoIterator<Item = Frame>, looping: bool) -> Result<Self, ClipError> {
        let frames: Vec<Frame> = frames.into_iter().collect();
        if frames.is_empty() {
            return Err(ClipError::Empty);
        }
        if let Some((index, frame)) = frames
            .iter()
            .enumerate()
            .find(|(_, frame)| !frame.duration.is_finite() || frame.duration <= 0.0)
        {
            return Err(ClipError::InvalidDuration {
                index,
                duration: frame.duration,
            });
        }
        let total = frames.iter().map(|frame| frame.duration).sum();
        Ok(Self {
            frames,
            looping,
            total,
        })
    }

    /// Clip showing each of `atlas_indices` for `duration` seconds.
    ///
    /// # Errors
    ///
    /// Same as [`Self::new`] (an empty iterator is [`ClipError::Empty`]).
    pub fn from_indices(
        atlas_indices: impl IntoIterator<Item = u32>,
        duration: f32,
        looping: bool,
    ) -> Result<Self, ClipError> {
        Self::new(
            atlas_indices
                .into_iter()
                .map(|atlas_index| Frame::new(atlas_index, duration)),
            looping,
        )
    }

    /// Total duration in seconds.
    pub fn duration(&self) -> f32 {
        self.total
    }

    /// Frame shown at `time`.
    ///
    /// A looping clip wraps the time; a once clip clamps to its last frame and
    /// reports `finished` from the end on. Negative or non-finite times sample
    /// the first frame.
    // qual:allow(dry, boilerplate) reason: "the sample literal is built once per branch; the fields are all distinct values"
    pub fn sample(&self, time: f32) -> FrameSample {
        let time = if time.is_finite() && time > 0.0 {
            time
        } else {
            0.0
        };
        let wrapped = if self.looping {
            time % self.total
        } else {
            time.min(self.total)
        };
        let finished = !self.looping && time >= self.total;
        let mut start = 0.0;
        for (index, frame) in self.frames.iter().enumerate() {
            let end = start + frame.duration;
            if wrapped < end {
                return FrameSample {
                    index: index as u32,
                    atlas_index: frame.atlas_index,
                    local_time: wrapped - start,
                    finished,
                };
            }
            start = end;
        }
        // Exactly at the end (or a float edge past the last boundary): the
        // last frame.
        let index = self.frames.len() - 1;
        let frame = self.frames[index];
        FrameSample {
            index: index as u32,
            atlas_index: frame.atlas_index,
            local_time: frame.duration,
            finished,
        }
    }
}

/// Playback state of a [`MoviePlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayState {
    /// Time advances and frames change.
    Playing,
    /// Time is held.
    Paused,
    /// A once clip reached its end.
    Finished,
    /// No clip is loaded.
    #[default]
    Stopped,
}

/// What one [`MoviePlayer::advance`] produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClipEvent {
    /// Nothing changed (no clip, paused, or still on the same frame).
    #[default]
    None,
    /// The visible frame changed.
    FrameChanged {
        /// Previous clip position.
        from: u32,
        /// New clip position.
        to: u32,
    },
    /// A non-looping clip reached its end (reported once).
    Completed,
}

/// Plays one [`MovieClip`] at a time.
///
/// `advance` is the only clock: call it with the frame or fixed-step delta and
/// the player accumulates it, so playback speed is independent of the update
/// rate.
#[derive(Debug, Clone, Default)]
pub struct MoviePlayer {
    clip: Option<MovieClip>,
    time: f32,
    state: PlayState,
    current: u32,
}

impl MoviePlayer {
    /// Empty player in [`PlayState::Stopped`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads `clip` and restarts it at time zero.
    pub fn play(&mut self, clip: MovieClip) {
        self.clip = Some(clip);
        self.time = 0.0;
        self.state = PlayState::Playing;
        self.current = 0;
    }

    /// Stops playback and drops the clip.
    // qual:api — host-side control, not called inside this crate.
    pub fn stop(&mut self) {
        self.clip = None;
        self.time = 0.0;
        self.state = PlayState::Stopped;
        self.current = 0;
    }

    /// Holds the current time.
    // qual:api — host-side control, not called inside this crate.
    pub fn pause(&mut self) {
        if self.state == PlayState::Playing {
            self.state = PlayState::Paused;
        }
    }

    /// Resumes a paused clip (a finished one stays finished).
    // qual:api — host-side control, not called inside this crate.
    pub fn resume(&mut self) {
        if self.state == PlayState::Paused {
            self.state = PlayState::Playing;
        }
    }

    /// Current playback state.
    pub fn state(&self) -> PlayState {
        self.state
    }

    /// Seconds played since [`Self::play`].
    ///
    /// A once clip stops at the clip duration. A looping clip keeps this
    /// within one loop (`0..duration`), so long runs do not lose `f32`
    /// precision; it is the position inside the current loop, not the total
    /// time played.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// The loaded clip.
    pub fn clip(&self) -> Option<&MovieClip> {
        self.clip.as_ref()
    }

    /// Atlas index of the visible frame.
    pub fn atlas_index(&self) -> Option<u32> {
        self.clip
            .as_ref()
            .map(|clip| clip.sample(self.time).atlas_index)
    }

    /// Position of the visible frame in the clip.
    // qual:api — host-side query, not called inside this crate.
    pub fn frame_index(&self) -> Option<u32> {
        self.clip.as_ref().map(|clip| clip.sample(self.time).index)
    }

    /// Advances by `dt` seconds and reports what changed.
    ///
    /// Non-positive or non-finite deltas do nothing. A looping clip wraps
    /// (its [`time`](Self::time) stays within one loop); a once clip reports
    /// [`ClipEvent::Completed`] exactly once at its end and then moves to
    /// [`PlayState::Finished`].
    ///
    /// One call reports one event. When a once clip reaches its end in the
    /// same call that changes the frame, the result is [`ClipEvent::Completed`]
    /// and the frame change is not reported separately; the visible frame is
    /// always readable through [`atlas_index`](Self::atlas_index) and
    /// [`frame_index`](Self::frame_index) after the call.
    pub fn advance(&mut self, dt: f32) -> ClipEvent {
        if self.state != PlayState::Playing {
            return ClipEvent::None;
        }
        let Some(clip) = &self.clip else {
            return ClipEvent::None;
        };
        if dt.is_finite() && dt > 0.0 {
            if clip.looping {
                // Fold the step into one loop first, so a huge dt cannot
                // overflow the sum to infinity before the wrap.
                let total = clip.duration();
                self.time = (self.time + dt % total) % total;
            } else {
                self.time += dt;
            }
        }
        if !clip.looping && self.time >= clip.duration() {
            self.time = clip.duration();
            self.state = PlayState::Finished;
            self.current = clip.sample(self.time).index;
            return ClipEvent::Completed;
        }
        let sample = clip.sample(self.time);
        if sample.index == self.current {
            return ClipEvent::None;
        }
        let event = ClipEvent::FrameChanged {
            from: self.current,
            to: sample.index,
        };
        self.current = sample.index;
        event
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Four frames of 0.1 s each.
    fn clip(looping: bool) -> MovieClip {
        MovieClip::from_indices(0..4, 0.1, looping).expect("clip")
    }

    #[test]
    fn rejects_empty_and_bad_durations() {
        assert_eq!(MovieClip::new([], false), Err(ClipError::Empty));
        assert_eq!(
            MovieClip::new([Frame::new(0, 0.0)], false),
            Err(ClipError::InvalidDuration {
                index: 0,
                duration: 0.0
            })
        );
        assert!(matches!(
            MovieClip::new([Frame::new(0, 1.0), Frame::new(1, f32::NAN)], true),
            Err(ClipError::InvalidDuration { index: 1, .. })
        ));
    }

    #[test]
    fn sample_picks_the_frame_covering_the_time() {
        let clip = clip(false);
        assert_eq!(clip.duration(), 0.4);
        let first = clip.sample(0.0);
        assert_eq!((first.index, first.atlas_index), (0, 0));
        assert!(!first.finished);
        // Boundaries belong to the frame that starts there.
        assert_eq!(clip.sample(0.1).index, 1);
        assert_eq!(clip.sample(0.19).index, 1);
        assert_eq!(clip.sample(0.35).index, 3);
        let end = clip.sample(0.4);
        assert_eq!((end.index, end.finished), (3, true));
        assert_eq!(clip.sample(10.0).index, 3, "once clips clamp");
        assert_eq!(clip.sample(-1.0).index, 0);
        assert_eq!(clip.sample(f32::NAN).index, 0);
    }

    #[test]
    fn looping_wraps_and_never_finishes() {
        let clip = clip(true);
        assert_eq!(clip.sample(0.45).index, 0);
        assert!(!clip.sample(0.45).finished);
        assert_eq!(clip.sample(0.4).index, 0);
        assert_eq!(clip.sample(0.85).index, 0);
        assert_eq!(clip.sample(0.95).index, 1);
    }

    #[test]
    fn player_reports_frame_changes_and_one_completion() {
        let mut player = MoviePlayer::new();
        assert_eq!(player.state(), PlayState::Stopped);
        assert_eq!(player.advance(0.1), ClipEvent::None);
        player.play(clip(false));
        assert_eq!(player.state(), PlayState::Playing);
        assert_eq!(player.atlas_index(), Some(0));
        assert_eq!(player.advance(0.05), ClipEvent::None);
        assert_eq!(
            player.advance(0.1),
            ClipEvent::FrameChanged { from: 0, to: 1 }
        );
        assert_eq!(player.advance(0.5), ClipEvent::Completed);
        assert_eq!(player.state(), PlayState::Finished);
        assert_eq!(player.atlas_index(), Some(3));
        assert_eq!(player.advance(0.1), ClipEvent::None, "reported once");
    }

    #[test]
    fn pause_holds_and_resume_continues() {
        let mut player = MoviePlayer::new();
        player.play(clip(true));
        player.advance(0.15);
        let held = player.time();
        player.pause();
        assert_eq!(player.state(), PlayState::Paused);
        assert_eq!(player.advance(0.2), ClipEvent::None);
        assert_eq!(player.time(), held);
        player.resume();
        player.advance(0.1);
        assert!((player.time() - (held + 0.1)).abs() < 1.0e-6);
    }

    #[test]
    fn switching_clips_restarts_and_stop_drops() {
        let mut player = MoviePlayer::new();
        player.play(clip(false));
        player.advance(0.25);
        player.play(clip(true));
        assert_eq!(player.time(), 0.0);
        assert_eq!(player.state(), PlayState::Playing);
        assert!(player.clip().expect("clip").looping);
        player.stop();
        assert_eq!(player.state(), PlayState::Stopped);
        assert_eq!(player.atlas_index(), None);
        assert_eq!(player.frame_index(), None);
    }

    #[test]
    fn frame_is_independent_of_the_update_rate() {
        let mut fast = MoviePlayer::new();
        let mut slow = MoviePlayer::new();
        fast.play(clip(true));
        slow.play(clip(true));
        // Half a second in exact steps: 8 x 1/16 s vs 4 x 1/8 s. (Boundary
        // totals would be decided by float accumulation noise, not by the
        // sampling logic, which is a pure function of time.)
        for _ in 0..8 {
            fast.advance(1.0 / 16.0);
        }
        for _ in 0..4 {
            slow.advance(1.0 / 8.0);
        }
        assert_eq!(fast.frame_index(), slow.frame_index());
        assert_eq!(fast.atlas_index(), slow.atlas_index());
    }

    #[test]
    fn frames_with_different_durations_hold_for_their_own_time() {
        let clip = MovieClip::new(
            [
                Frame::new(10, 0.25),
                Frame::new(11, 0.5),
                Frame::new(12, 0.125),
            ],
            false,
        )
        .expect("clip");
        assert_eq!(clip.duration(), 0.875);
        let cases = [
            (0.0, 0, 10),
            (0.125, 0, 10),
            (0.25, 1, 11),
            (0.625, 1, 11),
            (0.75, 2, 12),
            (0.875, 2, 12),
        ];
        for (time, index, atlas) in cases {
            let sample = clip.sample(time);
            assert_eq!(
                (sample.index, sample.atlas_index),
                (index, atlas),
                "t={time}"
            );
        }
        assert!(clip.sample(0.875).finished);
    }

    #[test]
    fn rejects_negative_and_infinite_durations() {
        for bad in [-0.1, f32::NEG_INFINITY, f32::INFINITY, -0.0] {
            assert!(
                matches!(
                    MovieClip::new([Frame::new(0, 0.1), Frame::new(1, bad)], false),
                    Err(ClipError::InvalidDuration { index: 1, .. })
                ),
                "duration {bad}"
            );
        }
    }

    #[test]
    fn negative_zero_and_non_finite_steps_do_not_advance() {
        for looping in [false, true] {
            let mut player = MoviePlayer::new();
            player.play(clip(looping));
            player.advance(0.15);
            let held = player.time();
            for dt in [-0.1, -0.0, 0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                assert_eq!(player.advance(dt), ClipEvent::None, "dt={dt}");
                assert_eq!(player.time(), held, "dt={dt}");
                assert_eq!(player.frame_index(), Some(1), "dt={dt}");
            }
        }
    }

    #[test]
    fn huge_step_completes_a_once_clip_on_its_last_frame() {
        let mut player = MoviePlayer::new();
        player.play(clip(false));
        assert_eq!(player.advance(f32::MAX), ClipEvent::Completed);
        assert_eq!(player.state(), PlayState::Finished);
        assert_eq!(player.time(), clip(false).duration());
        assert_eq!(
            (player.frame_index(), player.atlas_index()),
            (Some(3), Some(3))
        );
        assert_eq!(player.advance(f32::MAX), ClipEvent::None);
    }

    #[test]
    fn huge_step_keeps_a_looping_clip_finite_and_wrapped() {
        let looping = clip(true);
        let mut player = MoviePlayer::new();
        player.play(looping.clone());
        for dt in [1.0e30, f32::MAX, 0.45] {
            player.advance(dt);
            let time = player.time();
            assert!(
                time.is_finite() && (0.0..looping.duration()).contains(&time),
                "dt={dt} time={time}"
            );
        }
        // 0.45 s past the last position lands where direct sampling does.
        let expected = looping.sample(player.time());
        assert_eq!(player.frame_index(), Some(expected.index));
    }

    #[test]
    fn looping_time_stays_within_one_loop_and_keeps_precision() {
        let looping = clip(true);
        let mut player = MoviePlayer::new();
        player.play(looping.clone());
        // About five hours of 1/64 s steps (exact in f32). Unwrapped, the
        // accumulated f32 time would be ~18000 s, where 1/64 s steps vanish.
        let step = 1.0 / 64.0;
        let steps: u32 = 5 * 3600 * 64 + 7;
        for i in 0..steps {
            player.advance(step);
            let time = player.time();
            assert!(
                (0.0..looping.duration()).contains(&time),
                "step {i}: time={time}"
            );
        }
        // 0.4 s is 25.6 steps, so compare against the exact position in f64.
        let exact = (f64::from(steps) * f64::from(step)) % f64::from(looping.duration());
        assert!(
            (f64::from(player.time()) - exact).abs() < 1.0e-5,
            "time={} exact={exact}",
            player.time()
        );
        assert_eq!(
            player.frame_index(),
            Some(looping.sample(exact as f32).index)
        );
    }

    #[test]
    fn completion_on_a_frame_change_reports_completed_and_shows_the_last_frame() {
        let mut player = MoviePlayer::new();
        player.play(clip(false));
        assert_eq!(player.frame_index(), Some(0));
        assert_eq!(player.advance(0.4), ClipEvent::Completed);
        assert_eq!(player.state(), PlayState::Finished);
        assert_eq!(
            (player.frame_index(), player.atlas_index()),
            (Some(3), Some(3))
        );
    }
}
