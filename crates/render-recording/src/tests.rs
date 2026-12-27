//! Unit and GPU gates of the recording path.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(not(target_family = "wasm"))]
use super::VideoRecorder;
use super::frame::{RgbaFrame, TexelOrder};
use super::pacer::{CaptureGate, FramePacer};
use super::{FrameRate, FrameSize, RecordingError, RecordingSettings, VideoSink};

/// 10 fps, the rate of the deterministic pacing tests.
fn ten_fps() -> FrameRate {
    FrameRate::new(10).expect("10 is non-zero")
}

/// Uniform RGBA frame.
fn solid(width: u32, height: u32, color: [u8; 4]) -> RgbaFrame {
    let pixels = color
        .iter()
        .copied()
        .cycle()
        .take((width * height * 4) as usize)
        .collect();
    RgbaFrame::new(width, height, pixels).expect("matching buffer")
}

fn assert_send_sync<T: Send + Sync>() {}

#[cfg(not(target_family = "wasm"))]
#[test]
fn recording_slot_is_a_world_resource() {
    assert_send_sync::<super::VideoRecorderSlot>();
}

#[test]
fn frame_rate_and_size_reject_zero() {
    assert!(FrameRate::new(0).is_none());
    assert_eq!(FrameRate::default().get(), 30);
    assert!(matches!(
        FrameSize::new(0, 4),
        Err(RecordingError::InvalidSize { .. })
    ));
    let size = FrameSize::new(3, 4).expect("non-zero");
    assert_eq!(size.area(), 12);
    assert_eq!(size.to_string(), "3x4");
}

#[test]
fn capture_gate_admits_one_frame_per_tick() {
    let start = Instant::now();
    let mut gate = CaptureGate::new(ten_fps(), start);
    let at = |millis| start + Duration::from_millis(millis);
    assert_eq!(gate.next_tick(at(0)), Some(0));
    assert_eq!(gate.next_tick(at(50)), None, "same tick is dropped");
    assert_eq!(gate.next_tick(at(100)), Some(1));
    assert_eq!(gate.next_tick(at(199)), None);
    assert_eq!(gate.next_tick(at(250)), Some(2), "ticks round down");
}

#[test]
fn pacer_repeats_the_held_frame_across_gaps() {
    let mut pacer = FramePacer::new();
    let (a, b, c) = (
        solid(1, 1, [1, 1, 1, 1]),
        solid(1, 1, [2, 2, 2, 2]),
        solid(1, 1, [3, 3, 3, 3]),
    );
    assert!(pacer.push(0, a.clone()).is_none());
    let (held, repeats) = pacer.push(1, b.clone()).expect("first gap closes");
    assert_eq!((held.pixel(0, 0), repeats), (a.pixel(0, 0), 1));
    let (held, repeats) = pacer.push(3, c.clone()).expect("three-tick gap");
    assert_eq!((held.pixel(0, 0), repeats), (b.pixel(0, 0), 2));
    assert_eq!(
        pacer.finish().map(|last| last.pixel(0, 0)),
        Some(c.pixel(0, 0))
    );
}

#[test]
fn pacer_keeps_the_newest_frame_of_a_tick() {
    let mut pacer = FramePacer::new();
    let stale = solid(1, 1, [9, 9, 9, 9]);
    let fresh = solid(1, 1, [7, 7, 7, 7]);
    assert!(pacer.push(5, stale).is_none());
    assert!(pacer.push(5, fresh.clone()).is_none());
    assert_eq!(
        pacer.finish().map(|last| last.pixel(0, 0)),
        Some(fresh.pixel(0, 0))
    );
}

#[test]
fn pacer_ignores_backward_ticks_without_rolling_back_clock() {
    let mut pacer = FramePacer::new();
    let a = solid(1, 1, [1, 1, 1, 1]);
    let backward = solid(1, 1, [9, 9, 9, 9]);
    let b = solid(1, 1, [2, 2, 2, 2]);
    assert!(pacer.push(5, a.clone()).is_none());
    assert!(
        pacer.push(3, backward).is_none(),
        "out-of-order tick must be ignored"
    );
    let (held, repeats) = pacer.push(7, b.clone()).expect("advances from tick 5");
    assert_eq!((held.pixel(0, 0), repeats), (a.pixel(0, 0), 2));
    assert_eq!(
        pacer.finish().map(|last| last.pixel(0, 0)),
        Some(b.pixel(0, 0))
    );
}

#[test]
fn pacer_caps_huge_repeat_gaps() {
    let mut pacer = FramePacer::new();
    let a = solid(1, 1, [1, 1, 1, 1]);
    let b = solid(1, 1, [2, 2, 2, 2]);
    assert!(pacer.push(0, a).is_none());
    let (_, repeats) = pacer
        .push(u64::from(super::pacer::MAX_REPEATS_PER_GAP) + 500, b)
        .expect("huge gap emits capped repeats");
    assert_eq!(repeats, super::pacer::MAX_REPEATS_PER_GAP);
}

#[test]
fn padded_bgra_rows_unpack_to_tight_rgba() {
    // 2x2 BGRA frame with a 12-byte row stride (8 used, 4 padding).
    #[rustfmt::skip]
    let rows: [u8; 24] = [
        30, 20, 10, 255,   60, 50, 40, 128,   0, 0, 0, 0,
        90, 80, 70, 255,  120, 110, 100, 64,  0, 0, 0, 0,
    ];
    let frame =
        RgbaFrame::from_padded_rows(&rows, 2, 2, 12, TexelOrder::Bgra).expect("padded rows fit");
    assert_eq!(frame.pixel(0, 0), [10, 20, 30, 255]);
    assert_eq!(frame.pixel(1, 0), [40, 50, 60, 128]);
    assert_eq!(frame.pixel(1, 1), [100, 110, 120, 64]);
}

#[test]
fn resize_downscales_by_averaging_and_upscales_nearest() {
    let mut pixels = Vec::new();
    for color in [
        [0, 0, 0, 255],
        [100, 100, 100, 255],
        [200, 200, 200, 255],
        [40, 40, 40, 255],
    ] {
        pixels.extend_from_slice(&color);
    }
    let frame = RgbaFrame::new(2, 2, pixels).expect("2x2");
    let half = frame.resized(FrameSize::new(1, 1).expect("non-zero"));
    assert_eq!(half.pixel(0, 0), [85, 85, 85, 255], "(0+100+200+40)/4");
    let doubled = half.resized(FrameSize::new(2, 2).expect("non-zero"));
    assert_eq!(doubled.pixel(1, 1), half.pixel(0, 0));
}

#[test]
fn resize_keeps_the_frame_at_its_own_size() {
    let frame = solid(3, 2, [5, 6, 7, 255]);
    assert_eq!(
        frame.resized(FrameSize::new(3, 2).expect("non-zero")),
        frame
    );
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn worker_pads_a_variable_rate_sequence_to_a_constant_rate() {
    // Three captured frames at ticks 0, 1 and 3 (the cadence of a playback
    // whose render rate wanders) become four output frames and are scaled
    // to the configured output size.
    let settings = RecordingSettings::new(
        "pacing-test.mp4",
        FrameSize::new(1, 1).expect("non-zero"),
        ten_fps(),
    );
    let collected = Arc::new(Mutex::new(Vec::new()));
    let sink = CollectSink {
        frames: Arc::clone(&collected),
    };
    let (tx, rx) = std::sync::mpsc::sync_channel(8);
    let shade = |tick, value| super::recorder::WorkerMsg::Frame {
        tick,
        frame: solid(2, 2, [value, value, value, 255]),
    };
    for message in [
        shade(0, 1),
        shade(1, 2),
        shade(3, 3),
        super::recorder::WorkerMsg::Finish,
    ] {
        tx.send(message).expect("channel has room");
    }
    let summary =
        super::recorder::run_worker(rx, Box::new(sink), settings).expect("worker finishes");
    assert_eq!(summary.frames, 4, "ticks 0..=3");
    assert!((summary.duration_secs() - 0.4).abs() < 1e-9);
    let frames = collected
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let shades: Vec<u8> = frames.iter().map(|frame| frame.pixel(0, 0)[0]).collect();
    assert_eq!(shades, [1, 2, 2, 3], "tick 2 repeats the tick-1 frame");
    assert!(
        frames
            .iter()
            .all(|frame| (frame.width(), frame.height()) == (1, 1))
    );
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn cpu_frames_record_a_playback_at_a_constant_rate() {
    // The path a demo playback (#492) or a browser host uses: frames arrive
    // with their own timestamps, the recorder paces them to the constant
    // output rate without any GPU readback.
    let collected = Arc::new(Mutex::new(Vec::new()));
    let sink = CollectSink {
        frames: Arc::clone(&collected),
    };
    let settings = RecordingSettings::new(
        "cpu-pacing-test.mp4",
        FrameSize::new(1, 1).expect("non-zero"),
        ten_fps(),
    );
    let mut recorder = VideoRecorder::start_with_sink(settings, Box::new(sink)).expect("recorder");
    for (millis, value) in [(0, 1), (150, 2), (400, 3)] {
        recorder.push_cpu_frame(
            Duration::from_millis(millis),
            solid(2, 2, [value, value, value, 255]),
        );
    }
    let summary = recorder.stop().expect("clean stop");
    assert_eq!(summary.frames, 5, "ticks 0..=4");
    let frames = collected
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let shades: Vec<u8> = frames.iter().map(|frame| frame.pixel(0, 0)[0]).collect();
    assert_eq!(shades, [1, 2, 2, 2, 3], "gaps repeat the last frame");
}

/// Sink collecting every frame the encoder thread produces.
#[cfg(not(target_family = "wasm"))]
struct CollectSink {
    frames: Arc<Mutex<Vec<RgbaFrame>>>,
}

#[cfg(not(target_family = "wasm"))]
impl VideoSink for CollectSink {
    fn write_frame(&mut self, frame: &RgbaFrame) -> Result<(), RecordingError> {
        self.frames
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(frame.clone());
        Ok(())
    }

    fn finish(&mut self) -> Result<(), RecordingError> {
        Ok(())
    }
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn stop_surfaces_fatal_capture_error_instead_of_empty_summary() {
    let collected = Arc::new(Mutex::new(Vec::new()));
    let sink = CollectSink {
        frames: Arc::clone(&collected),
    };
    let settings = RecordingSettings::new(
        "fatal-error-test.mp4",
        FrameSize::new(2, 2).expect("non-zero"),
        ten_fps(),
    );
    let mut recorder = VideoRecorder::start_with_sink(settings, Box::new(sink)).expect("recorder");
    recorder.inject_fatal_error(RecordingError::MissingCopySrc);
    assert!(!recorder.is_active());
    assert!(matches!(
        recorder.stop(),
        Err(RecordingError::MissingCopySrc)
    ));
    assert!(matches!(recorder.stop(), Err(RecordingError::Stopped)));
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn readback_wait_stops_on_queue_empty_without_progress() {
    use super::readback::should_stop_waiting;

    assert!(should_stop_waiting(Ok(wgpu::PollStatus::QueueEmpty), 2, 2));
    assert!(!should_stop_waiting(Ok(wgpu::PollStatus::QueueEmpty), 2, 1));
    assert!(!should_stop_waiting(
        Ok(wgpu::PollStatus::WaitSucceeded),
        2,
        2
    ));
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn capture_reads_the_final_texture_without_stalling_the_render_loop() {
    let Some((device, queue)) = ornis_render_core::gpu_test::try_headless_device() else {
        return;
    };
    let (width, height) = (32, 16);
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("recording capture test"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let color = [0x20, 0x80, 0xC0, 0xFF];
    let texels: Vec<u8> = color
        .iter()
        .copied()
        .cycle()
        .take((width * height * 4) as usize)
        .collect();
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        extent,
    );

    let collected = Arc::new(Mutex::new(Vec::new()));
    let sink = CollectSink {
        frames: Arc::clone(&collected),
    };
    let settings = RecordingSettings::new(
        "capture-test.mp4",
        FrameSize::new(width, height).expect("non-zero"),
        FrameRate::new(30).expect("30 is non-zero"),
    );
    let mut recorder = VideoRecorder::start_with_sink(settings, Box::new(sink)).expect("recorder");
    assert!(recorder.is_active());
    let buffers = ornis_render_core::FrameCommandBuffers::default();
    for _ in 0..3 {
        recorder.record_frame(&device, &buffers, &texture);
        buffers.flush(&queue);
        recorder.poll();
        std::thread::sleep(Duration::from_millis(40));
    }
    let summary = recorder.stop().expect("clean stop");
    assert!(recorder.fatal_error().is_none());
    assert!(
        summary.frames >= 3,
        "at least one output frame per capture, got {}",
        summary.frames
    );
    assert_eq!(recorder.dropped_frames(), 0);
    assert_eq!(recorder.failed_frames(), 0);

    let frames = collected
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    assert_eq!(frames.len() as u64, summary.frames);
    for frame in frames.iter() {
        assert_eq!((frame.width(), frame.height()), (width, height));
        assert_eq!(
            frame.pixel(3, 2),
            color,
            "the readback holds the drawn image"
        );
    }
}

#[cfg(not(target_family = "wasm"))]
mod h264 {
    use std::fs::File;
    use std::path::PathBuf;

    use mp4::{Mp4Reader, TrackType};
    use openh264::decoder::Decoder;
    use openh264::formats::YUVSource;

    use super::*;
    use crate::h264::H264Mp4Sink;

    /// Recording file removed when the test ends.
    struct TempVideo(PathBuf);

    impl Drop for TempVideo {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn temp_video(name: &str) -> TempVideo {
        TempVideo(
            std::env::temp_dir().join(format!("ornis-recording-{name}-{}.mp4", std::process::id())),
        )
    }

    /// Annex B packet for one AVCC sample, parameter sets first.
    fn annex_b_packet(sample: &[u8], sps: &[u8], pps: &[u8]) -> Vec<u8> {
        let mut packet = Vec::new();
        for unit in [sps, pps] {
            packet.extend_from_slice(&[0, 0, 0, 1]);
            packet.extend_from_slice(unit);
        }
        let mut rest = sample;
        while rest.len() >= 4 {
            let length = u32::from_be_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
            rest = &rest[4..];
            let take = length.min(rest.len());
            packet.extend_from_slice(&[0, 0, 0, 1]);
            packet.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
        }
        packet
    }

    #[test]
    fn h264_mp4_roundtrip_keeps_size_rate_and_pixels() {
        let video = temp_video("roundtrip");
        let size = FrameSize::new(64, 48).expect("even size");
        let fps = ten_fps();
        let settings = RecordingSettings::new(&video.0, size, fps);
        let mut sink = H264Mp4Sink::create(&settings).expect("sink");
        let red = [255, 0, 0, 255];
        for _ in 0..5 {
            sink.write_frame(&solid(size.width(), size.height(), red))
                .expect("encode");
        }
        sink.finish().expect("finalize");

        let file = File::open(&video.0).expect("recording exists");
        let file_size = file.metadata().expect("metadata").len();
        assert!(file_size > 0);
        let mut reader = Mp4Reader::read_header(file, file_size).expect("valid mp4");
        assert_eq!(reader.timescale(), fps.get());
        assert_eq!(reader.tracks().len(), 1);
        let track = reader.tracks().values().next().expect("one track");
        assert_eq!(track.track_type().expect("video"), TrackType::Video);
        assert_eq!((track.width(), track.height()), (64, 48));
        assert_eq!(track.timescale(), fps.get());
        assert_eq!(track.sample_count(), 5);
        assert_eq!(track.duration(), Duration::from_millis(500));

        // The avcC parameter sets plus the first sample decode to the
        // encoded color: the file says what the renderer drew. The track
        // borrow ends here (the reader is needed mutably for the sample).
        let track_id = track.track_id();
        let avc1 = track
            .trak
            .mdia
            .minf
            .stbl
            .stsd
            .avc1
            .as_ref()
            .expect("avc1 sample entry");
        let sps = avc1.avcc.sequence_parameter_sets[0].bytes.clone();
        let pps = avc1.avcc.picture_parameter_sets[0].bytes.clone();
        let sample = reader
            .read_sample(track_id, 1)
            .expect("sample read")
            .expect("first sample");
        let mut decoder = Decoder::new().expect("decoder");
        let decoded = decoder
            .decode(&annex_b_packet(&sample.bytes, &sps, &pps))
            .expect("decode")
            .expect("one picture");
        let (width, height) = decoded.dimensions();
        assert_eq!((width, height), (64, 48));
        let mut rgba = vec![0u8; width * height * 4];
        decoded.write_rgba8(&mut rgba);
        let mean = |channel: usize| {
            let sum: u64 = rgba[channel..]
                .iter()
                .step_by(4)
                .map(|&v| u64::from(v))
                .sum();
            sum / (width * height) as u64
        };
        assert!(mean(0) > 200, "red channel {}", mean(0));
        assert!(mean(1) < 60, "green channel {}", mean(1));
        assert!(mean(2) < 60, "blue channel {}", mean(2));
    }

    #[test]
    fn h264_rejects_odd_dimensions() {
        let video = temp_video("odd");
        let size = FrameSize::new(63, 48).expect("non-zero");
        let settings = RecordingSettings::new(&video.0, size, ten_fps());
        assert!(matches!(
            H264Mp4Sink::create(&settings),
            Err(RecordingError::InvalidSize { width: 63, .. })
        ));
    }

    #[test]
    fn h264_rejects_dimensions_exceeding_u16() {
        let video = temp_video("oversize");
        let size = FrameSize::new(u32::from(u16::MAX) + 1, 48).expect("non-zero");
        let settings = RecordingSettings::new(&video.0, size, ten_fps());
        assert!(matches!(
            H264Mp4Sink::create(&settings),
            Err(RecordingError::InvalidSize { .. })
        ));
    }

    #[test]
    fn h264_rejects_mismatched_frame_size() {
        let video = temp_video("mismatch");
        let size = FrameSize::new(64, 48).expect("non-zero");
        let settings = RecordingSettings::new(&video.0, size, ten_fps());
        let mut sink = H264Mp4Sink::create(&settings).expect("sink");
        assert!(matches!(
            sink.write_frame(&solid(32, 32, [10, 20, 30, 255])),
            Err(RecordingError::InvalidSize {
                width: 32,
                height: 32,
                ..
            })
        ));
    }
}
