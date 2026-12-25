//! Native audio output backend built on cpal.
//!
//! Spawns a dedicated mixer thread owning the device stream and mixing
//! queued [`MixInput`]s at 48 kHz; control goes through a crossbeam command
//! channel, so `play`/`stop`/`set_volume`/`set_pitch` never block the calling
//! thread. Playback pitch resamples clip samples with linear interpolation on
//! a fractional cursor. Dropping the backend signals shutdown and joins the thread.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_channel::{Receiver, Sender};

use crate::source::{MixInput, VoiceId, normalize_pitch};

const SAMPLE_RATE: u32 = 48000;
const BUFFER_FRAMES: usize = 512;
/// cpal stream callback latency hint.
const STREAM_LATENCY_MS: u64 = 5;
/// Microseconds in one second (mixer sleep scaling).
const MICROS_PER_SEC: u64 = 1_000_000;

enum AudioCommand {
    Play(VoiceId, MixInput),
    Stop(usize),
    SetVolume(usize, f32),
    SetPitch(VoiceId, f32),
    Clear,
    Shutdown,
}

/// One entry in the mixer's active list: stable voice id plus its mix input.
struct ActiveSound {
    voice: VoiceId,
    input: MixInput,
}

impl ActiveSound {
    /// Apply one mixer command to `active_sounds`; returns `false` on
    /// `Shutdown`. `SetPitch` addresses a voice by its stable `VoiceId`.
    fn handle_command(active_sounds: &mut Vec<Self>, cmd: AudioCommand) -> bool {
        match cmd {
            AudioCommand::Play(voice, input) => {
                active_sounds.push(ActiveSound { voice, input });
            }
            AudioCommand::Stop(idx) => {
                if idx < active_sounds.len() {
                    active_sounds.remove(idx);
                }
            }
            AudioCommand::SetVolume(idx, volume) => {
                if let Some(sound) = active_sounds.get_mut(idx) {
                    sound.input.volume = volume;
                }
            }
            AudioCommand::SetPitch(voice, pitch) => {
                if let Some(sound) = active_sounds.iter_mut().find(|s| s.voice == voice) {
                    sound.input.pitch = pitch;
                }
            }
            AudioCommand::Clear => active_sounds.clear(),
            AudioCommand::Shutdown => return false,
        }
        true
    }

    /// Read one stereo frame `(L, R)` at the fractional frame cursor and advance
    /// it by `pitch` audio frames. Each channel is interpolated independently, so
    /// stereo channels never bleed into each other and stereo duration/pitch
    /// match Web Audio (`pitch = 2.0` halves duration and raises pitch an octave).
    /// At integer positions (`frac == 0.0`, including every step at `pitch = 1.0`)
    /// stored channel samples are returned unchanged, keeping mono `pitch = 1.0`
    /// bit-identical. Non-looping playback stops once the cursor reaches the last
    /// frame count; the final partial interval holds the last frame's sample
    /// without reading past the buffer. Looping playback wraps modulo frame count
    /// and interpolates each channel across the loop seam.
    fn next_frame(&mut self) -> Option<(f32, f32)> {
        let input = &mut self.input;
        let channels = usize::from(input.channels.max(1));
        let frames = input.samples.len() / channels;
        if frames == 0 {
            return None;
        }
        let frames_f = frames as f64;
        if input.cursor >= frames_f {
            if !input.looping {
                return None;
            }
            input.cursor %= frames_f;
        }

        let i0 = input.cursor as usize;
        let frac = (input.cursor - i0 as f64) as f32;
        let i1 = if i0 + 1 < frames {
            i0 + 1
        } else if input.looping {
            0
        } else {
            i0
        };
        let left = sample_at(&input.samples, i0, i1, channels, 0, frac);
        let right = if channels == 1 {
            left
        } else {
            sample_at(&input.samples, i0, i1, channels, 1, frac)
        };

        input.cursor += f64::from(input.pitch);
        Some((left, right))
    }
}

/// Sample channel `ch` of frame `i0` interpolated toward frame `i1` by `frac`.
/// Pure logic (no calls), so it stays safe in the IOSP sense.
fn sample_at(samples: &[f32], i0: usize, i1: usize, channels: usize, ch: usize, frac: f32) -> f32 {
    let s0 = samples[i0 * channels + ch];
    if frac == 0.0 {
        s0
    } else {
        let s1 = samples[i1 * channels + ch];
        s0 + (s1 - s0) * frac
    }
}

/// Mono downmix of a stereo pair for spatial panning (`mono` for single-channel).
fn mono_pair(left: f32, right: f32, channels: u16) -> f32 {
    if channels <= 1 {
        left
    } else {
        (left + right) / 2.0
    }
}

/// Native (cpal) output backend.
///
/// Spawns a dedicated `ornis-audio` thread owning the cpal device stream;
/// commands are exchanged via a crossbeam channel so `play`/`stop` are safe
/// from any thread. Dropping the backend signals shutdown and joins the thread.
pub struct AudioBackend {
    command_tx: Sender<AudioCommand>,
    /// Join handle behind a mutex (joined only on drop): this keeps the
    /// backend `Send + Sync` so [`crate::engine::AudioEngine`] can be driven
    /// from the unified [`Engine`](ornis_core::Engine) schedule, while the
    /// mixer thread itself is untouched.
    handle: Mutex<Option<thread::JoinHandle<()>>>,
    running: Arc<AtomicBool>,
    next_voice_id: AtomicU64,
}

impl AudioBackend {
    /// Spawn the mixer thread.
    ///
    /// # Errors
    /// Returns an error when the OS thread cannot be spawned. Device problems
    /// surface asynchronously as stderr messages from the mixer thread.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (command_tx, command_rx) = crossbeam_channel::unbounded();
        let running = Arc::new(AtomicBool::new(true));
        let running_clone = running.clone();

        let handle = thread::Builder::new()
            .name("ornis-audio".into())
            .spawn(move || {
                if let Err(e) = run_audio_thread(command_rx, running_clone) {
                    eprintln!("Audio thread error: {}", e);
                }
            })?;

        Ok(Self {
            command_tx,
            handle: Mutex::new(Some(handle)),
            running,
            next_voice_id: AtomicU64::new(0),
        })
    }

    /// Queue a sound for mixing and return its voice handle; never blocks on
    /// the audio thread.
    pub fn play(&self, mut input: MixInput) -> VoiceId {
        input.pitch = normalize_pitch(input.pitch);
        let voice = VoiceId::from_raw(self.next_voice_id.fetch_add(1, Ordering::Relaxed));
        let _ = self.command_tx.send(AudioCommand::Play(voice, input));
        voice
    }

    /// Remove the queued sound at `index` (index into the mixer's active list).
    pub fn stop(&self, index: usize) {
        let _ = self.command_tx.send(AudioCommand::Stop(index));
    }

    /// Change the volume of the queued sound at `index`; clamped to [0, 1] at mix time.
    pub fn set_volume(&self, index: usize, volume: f32) {
        let _ = self.command_tx.send(AudioCommand::SetVolume(index, volume));
    }

    /// Change pitch/playback rate of the live voice `voice` from its current
    /// position. Pitch is normalized by [`normalize_pitch`]; unknown or finished
    /// voices are ignored on the mixer thread.
    pub fn set_pitch(&self, voice: VoiceId, pitch: f32) {
        let _ = self
            .command_tx
            .send(AudioCommand::SetPitch(voice, normalize_pitch(pitch)));
    }

    /// Drop every queued sound immediately.
    pub fn clear(&self) {
        let _ = self.command_tx.send(AudioCommand::Clear);
    }
}

impl Drop for AudioBackend {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        let _ = self.command_tx.send(AudioCommand::Shutdown);
        if let Some(handle) = self.handle.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = handle.join();
        }
    }
}

fn run_audio_thread(
    command_rx: Receiver<AudioCommand>,
    running: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("no default output device")?;

    let config = device.default_output_config()?;
    let output_channels = config.channels() as u16;

    let mut active_sounds: Vec<ActiveSound> = Vec::new();
    let samples_arc = Arc::new(Mutex::new(Vec::new()));

    let stream_samples = samples_arc.clone();

    let err_fn = move |err| eprintln!("Audio stream error: {}", err);

    let stream = device.build_output_stream(
        config.into(),
        move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
            let mut guard = match stream_samples.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            let frame_count = data.len() / output_channels as usize;
            if guard.len() < frame_count {
                guard.resize(frame_count, 0.0);
            }
            for (i, frame) in guard.iter().enumerate() {
                let ch = i % output_channels as usize;
                let frame_idx = i / output_channels as usize;
                if frame_idx < frame_count {
                    data[frame_idx * output_channels as usize + ch] = *frame;
                }
            }
        },
        err_fn,
        Some(std::time::Duration::from_millis(STREAM_LATENCY_MS)),
    )?;

    stream.play()?;

    let mut temp_mix = vec![0.0f32; BUFFER_FRAMES * output_channels as usize];

    while running.load(Ordering::SeqCst) {
        while let Ok(cmd) = command_rx.try_recv() {
            if !ActiveSound::handle_command(&mut active_sounds, cmd) {
                return Ok(());
            }
        }

        mix(&mut active_sounds, &mut temp_mix, output_channels);

        if let Ok(mut guard) = samples_arc.lock() {
            *guard = temp_mix.clone();
        }

        thread::sleep(std::time::Duration::from_micros(
            (BUFFER_FRAMES as u64 * MICROS_PER_SEC) / SAMPLE_RATE as u64 / 2,
        ));
    }

    Ok(())
}

fn pan_sample(sample: f32, azimuth: f32) -> (f32, f32) {
    // azimuth is a true geometric angle in radians, [-π/2, π/2], where
    // -π/2 = hard left, 0 = center, +π/2 = hard right.
    //
    // Equal-GAIN linear pan (deliberate product choice, see
    // docs/quality/audio-panning-bug-2026-08-25.md): normalize
    // t = az/(π/2) ∈ [-1, 1], then L = clamp(1 - t) * sample,
    // R = clamp(1 + t) * sample. Center gives L = R = sample (0 dB, full
    // loudness); hard left gives (sample, 0); no channel ever inverts.
    // Tradeoff vs equal-power: the channel SUM dips slightly toward the
    // center — accepted in exchange for an exact center level.
    let t = (azimuth / std::f32::consts::FRAC_PI_2).clamp(-1.0, 1.0);
    let l_gain = (1.0 - t).clamp(0.0, 1.0);
    let r_gain = (1.0 + t).clamp(0.0, 1.0);
    let left = (l_gain * sample).clamp(-1.0, 1.0);
    let right = (r_gain * sample).clamp(-1.0, 1.0);
    (left, right)
}

fn distance_attenuation(distance: f32, rolloff: f32, reference: f32) -> f32 {
    if distance <= reference {
        return 1.0;
    }
    let atten = reference / (reference + rolloff * (distance - reference));
    atten.clamp(0.0, 1.0)
}

fn mix(active_sounds: &mut Vec<ActiveSound>, output: &mut [f32], output_channels: u16) {
    for frame in output.chunks_exact_mut(output_channels as usize) {
        let mut left: f32 = 0.0;
        let mut right: f32 = 0.0;

        active_sounds.retain_mut(|sound| {
            let Some((src_l, src_r)) = sound.next_frame() else {
                return false;
            };

            let vol = sound.input.volume.clamp(0.0, 1.0);

            if let Some(sp) = sound.input.spatial {
                let mono = mono_pair(src_l, src_r, sound.input.channels) * vol;
                let atten =
                    distance_attenuation(sp.distance, sp.rolloff_factor, sp.reference_distance);
                let (l, r) = pan_sample(mono * atten, sp.azimuth);
                left += l;
                right += r;
            } else {
                left += src_l * vol;
                right += src_r * vol;
            }

            true
        });

        left = left.clamp(-1.0, 1.0);
        right = right.clamp(-1.0, 1.0);
        frame[0] = left;
        if output_channels > 1 {
            frame[1] = right;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{AudioClip, AudioSource, SpatialParams};

    fn active(input: MixInput) -> ActiveSound {
        ActiveSound {
            voice: VoiceId::from_raw(0),
            input,
        }
    }

    fn ramp_clip(values: &[f32]) -> AudioClip {
        AudioClip {
            sample_rate: 48000,
            channels: 1,
            samples: std::sync::Arc::new(values.to_vec()),
        }
    }

    #[test]
    fn pan_sample_centered() {
        // Equal-gain: center gives FULL gain on both channels (product choice).
        let (l, r) = pan_sample(0.5, 0.0);
        assert!((l - 0.5).abs() < 1e-6, "left = {l}");
        assert!((r - 0.5).abs() < 1e-6, "right = {r}");
        assert!((l - r).abs() < 1e-6, "L != R: {l} vs {r}");
    }

    #[test]
    fn pan_sample_full_left() {
        // azimuth -π/2 -> hard left (L = sample, R = 0).
        let (l, r) = pan_sample(0.5, -std::f32::consts::FRAC_PI_2);
        assert!((l - 0.5).abs() < 1e-6, "left = {l}");
        assert!(r.abs() < 1e-6, "right = {r}");
    }

    #[test]
    fn pan_sample_full_right() {
        // azimuth +π/2 -> hard right (L = 0, R = sample).
        let (l, r) = pan_sample(0.5, std::f32::consts::FRAC_PI_2);
        assert!(l.abs() < 1e-6, "left = {l}");
        assert!((r - 0.5).abs() < 1e-6, "right = {r}");
    }

    #[test]
    fn pan_sample_never_inverts_and_monotonic() {
        // Across the full range: no channel goes negative for a positive
        // sample; L decreases and R increases monotonically with azimuth;
        // max(L, R) == sample everywhere (at least one channel at full gain
        // only at the extremes — otherwise both <= sample).
        let sample = 0.5f32;
        let mut prev_l = f32::INFINITY;
        let mut prev_r = f32::NEG_INFINITY;
        for i in 0..=20 {
            let az = -std::f32::consts::FRAC_PI_2 + (i as f32 / 20.0) * std::f32::consts::PI;
            let (l, r) = pan_sample(sample, az);
            assert!(l >= -1e-6, "L inverted at azimuth={az}: {l}");
            assert!(r >= -1e-6, "R inverted at azimuth={az}: {r}");
            assert!(
                l <= prev_l + 1e-6,
                "L not monotonic at {az}: {prev_l} -> {l}"
            );
            assert!(
                r >= prev_r - 1e-6,
                "R not monotonic at {az}: {prev_r} -> {r}"
            );
            prev_l = l;
            prev_r = r;
        }
    }

    #[test]
    fn distance_attenuation_inside_reference() {
        // At or below reference distance -> full gain (1.0).
        assert_eq!(distance_attenuation(0.0, 1.0, 1.0), 1.0);
        assert_eq!(distance_attenuation(1.0, 1.0, 1.0), 1.0);
    }

    #[test]
    fn distance_attenuation_falls_off() {
        // Beyond reference, gain decreases but stays in [0, 1].
        let near = distance_attenuation(2.0, 1.0, 1.0);
        let far = distance_attenuation(10.0, 1.0, 1.0);
        assert!(near < 1.0 && near > far, "near={near}, far={far}");
        assert!(far > 0.0 && far < 1.0, "far = {far}");
        // Clamped to [0, 1].
        let clamped = distance_attenuation(1e9, 1.0, 1.0);
        assert!((0.0..=1.0).contains(&clamped));
    }

    #[test]
    fn mix_non_spatial_stereo() {
        let clip = AudioClip {
            sample_rate: 48000,
            channels: 1,
            samples: std::sync::Arc::new(vec![0.5f32; 4]),
        };
        let src = AudioSource::new();
        let input = MixInput::new(&clip, &src, None);

        let mut out = vec![0.0f32; 4]; // 2 frames x 2 channels
        mix(&mut vec![active(input)], &mut out, 2);

        // Non-spatial: same sample on both channels, volume 1.0.
        assert_eq!(out[0], 0.5);
        assert_eq!(out[1], 0.5);
        assert_eq!(out[2], 0.5);
        assert_eq!(out[3], 0.5);
    }

    #[test]
    fn mix_volume_applied() {
        let clip = AudioClip {
            sample_rate: 48000,
            channels: 1,
            samples: std::sync::Arc::new(vec![1.0f32; 2]),
        };
        let mut src = AudioSource::new();
        src.volume = 0.5;
        let input = MixInput::new(&clip, &src, None);

        let mut out = vec![0.0f32; 2];
        mix(&mut vec![active(input)], &mut out, 1);
        assert_eq!(out[0], 0.5);
    }

    #[test]
    fn mix_looping_restarts_cursor() {
        let clip = AudioClip {
            sample_rate: 48000,
            channels: 1,
            samples: std::sync::Arc::new(vec![0.25f32; 2]),
        };
        let mut src = AudioSource::new();
        src.looping = true;
        let input = MixInput::new(&clip, &src, None);

        // Output longer than the clip: looping must wrap the cursor and
        // keep producing samples instead of dropping the sound.
        let mut out = vec![0.0f32; 4];
        mix(&mut vec![active(input)], &mut out, 1);
        assert_eq!(out[0], 0.25);
        assert_eq!(out[1], 0.25);
        assert_eq!(out[2], 0.25);
        assert_eq!(out[3], 0.25);
    }

    #[test]
    fn mix_non_looping_stops_at_end() {
        let clip = AudioClip {
            sample_rate: 48000,
            channels: 1,
            samples: std::sync::Arc::new(vec![0.25f32; 2]),
        };
        let src = AudioSource::new(); // looping = false
        let input = MixInput::new(&clip, &src, None);

        // Output longer than clip: sound should be removed after 2 frames.
        let mut out = vec![0.0f32; 4];
        let mut sounds = vec![active(input)];
        mix(&mut sounds, &mut out, 1);
        assert_eq!(out[0], 0.25);
        assert_eq!(out[1], 0.25);
        assert_eq!(out[2], 0.0);
        assert_eq!(out[3], 0.0);
        assert!(sounds.is_empty(), "sound should have been dropped");
    }

    #[test]
    fn mix_pitch_unity_is_bit_exact() {
        let values = [-0.8, -0.3, 0.17, 0.42, -0.55, 0.91, -0.12, 0.33];
        let clip = ramp_clip(&values);
        let src = AudioSource::new(); // pitch = 1.0
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        // Mix in two uneven chunks to exercise cross-call cursor continuity.
        let mut first = vec![0.0f32; 10]; // 5 stereo frames
        mix(&mut sounds, &mut first, 2);
        let mut second = vec![0.0f32; 10]; // 5 stereo frames (3 tail + 2 silent)
        mix(&mut sounds, &mut second, 2);

        for (i, &v) in values[..5].iter().enumerate() {
            assert_eq!(first[2 * i].to_bits(), v.to_bits(), "frame {i} L");
            assert_eq!(first[2 * i + 1].to_bits(), v.to_bits(), "frame {i} R");
        }
        for (i, &v) in values[5..].iter().enumerate() {
            assert_eq!(second[2 * i].to_bits(), v.to_bits());
            assert_eq!(second[2 * i + 1].to_bits(), v.to_bits());
        }
        for &s in &second[6..] {
            assert_eq!(s, 0.0);
        }
        assert!(sounds.is_empty());
    }

    #[test]
    fn mix_pitch_two_halves_duration() {
        let clip = ramp_clip(&[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]);
        let mut src = AudioSource::new();
        src.pitch = 2.0;
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 8];
        mix(&mut sounds, &mut out, 1);
        assert_eq!(out, vec![0.0, 0.25, 0.5, 0.75, 0.0, 0.0, 0.0, 0.0]);
        assert!(sounds.is_empty(), "8-sample clip at 2x ends after 4 frames");
    }

    #[test]
    fn mix_pitch_half_doubles_duration_with_interpolation() {
        let clip = ramp_clip(&[0.0, 0.5, 0.0, -0.5]);
        let mut src = AudioSource::new();
        src.pitch = 0.5;
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 10];
        mix(&mut sounds, &mut out, 1);
        assert_eq!(
            &out[..8],
            &[0.0, 0.25, 0.5, 0.25, 0.0, -0.25, -0.5, -0.5],
            "linear interpolation including held last sample"
        );
        assert_eq!(out[8], 0.0);
        assert_eq!(out[9], 0.0);
        assert!(
            sounds.is_empty(),
            "4-sample clip at 0.5x ends after 8 frames"
        );
    }

    #[test]
    fn mix_pitch_tail_never_reads_past_end() {
        let clip = ramp_clip(&[0.2, 0.4, 0.6]);
        let mut src = AudioSource::new();
        src.pitch = 0.9; // positions 0.0, 0.9, 1.8, 2.7 (< 3.0 with frac > 0)
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 6];
        mix(&mut sounds, &mut out, 1);
        assert_eq!(out[0], 0.2);
        assert!((out[1] - 0.38).abs() < 1e-6);
        assert!((out[2] - 0.56).abs() < 1e-6);
        assert_eq!(out[3], 0.6, "last interval clamps neighbor to last sample");
        assert_eq!(out[4], 0.0);
        assert_eq!(out[5], 0.0);
        assert!(sounds.is_empty());
    }

    #[test]
    fn mix_looping_pitch_wraps_and_interpolates_seam() {
        let clip = ramp_clip(&[1.0, -1.0]);
        let mut src = AudioSource::new();
        src.looping = true;
        src.pitch = 0.5;
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 5];
        mix(&mut sounds, &mut out, 1);
        assert_eq!(out, vec![1.0, 0.0, -1.0, 0.0, 1.0]);
        assert_eq!(sounds.len(), 1, "looping sound never drops");

        // Large pitch skips past more than one loop length: modulo wrap.
        sounds[0].input.cursor = 0.0;
        sounds[0].input.pitch = 5.0;
        let mut out2 = vec![0.0f32; 3];
        mix(&mut sounds, &mut out2, 1);
        assert_eq!(out2, vec![1.0, -1.0, 1.0]);
    }

    #[test]
    fn live_set_pitch_changes_active_voice_rate() {
        let clip = ramp_clip(&[0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]);
        let src = AudioSource::new();
        let voice = VoiceId::from_raw(7);
        let mut sounds = vec![ActiveSound {
            voice,
            input: MixInput::new(&clip, &src, None),
        }];

        let mut first = vec![0.0f32; 2];
        mix(&mut sounds, &mut first, 1);
        assert_eq!(first, vec![0.0, 0.125]);

        // Unknown voice must not disturb other voices.
        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::SetPitch(VoiceId::from_raw(99), 4.0)
        ));
        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::SetPitch(voice, 2.0)
        ));

        let mut after = vec![0.0f32; 4];
        mix(&mut sounds, &mut after, 1);
        assert_eq!(after, vec![0.25, 0.5, 0.75, 0.0]);
        assert!(
            sounds.is_empty(),
            "remaining tail consumed faster at pitch 2"
        );

        // Empty samples never loop modulo zero.
        let empty = ramp_clip(&[]);
        let mut empty_sounds = vec![active(MixInput::new(&empty, &src, None))];
        let mut sink = vec![0.0f32; 2];
        mix(&mut empty_sounds, &mut sink, 1);
        assert_eq!(sink, vec![0.0, 0.0]);
        assert!(empty_sounds.is_empty());
    }

    fn stereo_clip(interleaved: &[f32]) -> AudioClip {
        AudioClip {
            sample_rate: 48000,
            channels: 2,
            samples: std::sync::Arc::new(interleaved.to_vec()),
        }
    }

    #[test]
    fn mix_stereo_unity_pitch_keeps_channels_and_true_duration() {
        // Four stereo frames: L ascends, R descends.
        let clip = stereo_clip(&[0.5, -0.5, 0.25, -0.25, 0.125, -0.125, 0.0625, -0.0625]);
        let src = AudioSource::new(); // pitch = 1.0
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 12]; // 6 stereo output frames
        mix(&mut sounds, &mut out, 2);
        assert_eq!(
            out,
            vec![
                0.5, -0.5, 0.25, -0.25, 0.125, -0.125, 0.0625, -0.0625, 0.0, 0.0, 0.0, 0.0
            ],
            "4 stereo frames end after 4 output frames, not 8"
        );
        assert!(sounds.is_empty());
    }

    #[test]
    fn mix_stereo_pitch_two_halves_duration_and_keeps_both_channels() {
        let clip = stereo_clip(&[
            0.0, 0.0, // frame 0
            0.125, -0.125, // frame 1
            0.25, -0.25, // frame 2
            0.375, -0.375, // frame 3
            0.5, -0.5, // frame 4
            0.625, -0.625, // frame 5
            0.75, -0.75, // frame 6
            0.875, -0.875, // frame 7
        ]);
        let mut src = AudioSource::new();
        src.pitch = 2.0;
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 16]; // 8 stereo output frames
        mix(&mut sounds, &mut out, 2);
        assert_eq!(
            out,
            vec![
                0.0, 0.0, 0.25, -0.25, 0.5, -0.5, 0.75, -0.75, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0
            ],
            "reads frames 0, 2, 4, 6 of both channels and ends after 4 frames"
        );
        assert!(sounds.is_empty());
    }

    #[test]
    fn mix_stereo_fractional_pitch_interpolates_each_channel_separately() {
        let clip = stereo_clip(&[0.0, 0.5, 0.5, 1.0]); // L=[0,0.5], R=[0.5,1.0]
        let mut src = AudioSource::new();
        src.pitch = 0.5;
        let mut sounds = vec![active(MixInput::new(&clip, &src, None))];

        let mut out = vec![0.0f32; 12]; // 6 stereo output frames
        mix(&mut sounds, &mut out, 2);
        assert_eq!(
            &out[..8],
            &[0.0, 0.5, 0.25, 0.75, 0.5, 1.0, 0.5, 1.0],
            "L interpolates only L samples and R only R samples"
        );
        // Cursor after 4 frames at 0.5 reaches frame 2.0 >= frame_count 2: dropped.
        assert_eq!(&out[8..], &[0.0, 0.0, 0.0, 0.0]);
        assert!(sounds.is_empty());
    }

    #[test]
    fn mix_spatial_stereo_downmixes_before_panning() {
        let clip = stereo_clip(&[0.5, -0.1, 0.5, -0.1]); // mono downmix = 0.2 per frame
        let mut src = AudioSource::new();
        src.spatial = true;
        let input = MixInput::new(&clip, &src, Some(SpatialParams::default()));
        let mut sounds = vec![active(input)];

        let mut out = vec![0.0f32; 6]; // 3 stereo frames
        mix(&mut sounds, &mut out, 2);
        for frame in out[..4].chunks_exact(2) {
            assert!(
                (frame[0] - 0.2).abs() < 1e-6,
                "L={} expected ~0.2",
                frame[0]
            );
            assert!(
                (frame[1] - 0.2).abs() < 1e-6,
                "R={} expected ~0.2",
                frame[1]
            );
        }
        assert_eq!(&out[4..], &[0.0, 0.0], "spatial stereo ends after 2 frames");
        assert!(sounds.is_empty());
    }

    #[test]
    fn mix_input_channels_clamps_zero_to_mono() {
        let clip = AudioClip {
            sample_rate: 48000,
            channels: 0,
            samples: std::sync::Arc::new(vec![0.5; 4]),
        };
        let input = MixInput::new(&clip, &AudioSource::new(), None);
        assert_eq!(input.channels, 1);
    }

    #[test]
    fn mixer_command_handler_play_volume_stop_clear_shutdown() {
        let clip = ramp_clip(&[0.25, 0.5]);
        let src = AudioSource::new();
        let mut sounds = Vec::new();

        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::Play(VoiceId::from_raw(1), MixInput::new(&clip, &src, None))
        ));
        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::SetVolume(0, 0.5)
        ));
        assert_eq!(sounds[0].input.volume, 0.5);

        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::Stop(0)
        ));
        assert!(sounds.is_empty());

        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::Play(VoiceId::from_raw(2), MixInput::new(&clip, &src, None))
        ));
        assert!(ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::Clear
        ));
        assert!(sounds.is_empty());

        assert!(!ActiveSound::handle_command(
            &mut sounds,
            AudioCommand::Shutdown
        ));
    }
}
