use anyhow::{Context, Result};
use std::fs::File;
use std::path::Path;
use symphonia::core::audio::sample::Sample;
use symphonia::core::audio::{Audio, GenericAudioBufferRef};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// Downsampled amplitude peaks extracted in a single streaming pass without buffering full PCM.
#[derive(Debug, Clone)]
pub struct AudioWaveform {
    pub peaks: Vec<f32>,
    pub duration_secs: f64,
    pub sample_rate: u32,
    pub channels: usize,
    pub codec_label: String,
}

/// Stream-decode an audio or media container in fixed packets via `symphonia 0.6`,
/// computing `num_bars` normalized amplitude peaks with O(num_bars) heap memory.
pub fn extract_audio_waveform(path: &Path, num_bars: usize) -> Result<AudioWaveform> {
    let bars = num_bars.clamp(16, 256);
    let file = File::open(path).with_context(|| format!("failed to open media {}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mut format = symphonia::default::get_probe()
        .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
        .with_context(|| format!("symphonia failed to probe {}", path.display()))?;

    let track = format
        .default_track(TrackType::Audio)
        .context("media file contains no audio track")?;

    let track_id = track.id;
    let audio_params = track
        .codec_params
        .as_ref()
        .and_then(|cp| cp.audio())
        .context("audio track missing audio codec parameters")?
        .clone();

    let sample_rate = audio_params.sample_rate.unwrap_or(44_100);
    let channels = audio_params
        .channels
        .as_ref()
        .map(|c| c.count())
        .unwrap_or(2);
    let total_frames_est = track.num_frames.unwrap_or(0);
    let duration_secs = if total_frames_est > 0 && sample_rate > 0 {
        total_frames_est as f64 / sample_rate as f64
    } else {
        0.0
    };
    let codec_label = format!("{:?}", audio_params.codec);

    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&audio_params, &AudioDecoderOptions::default())
        .context("unsupported audio codec for waveform extraction")?;

    // Collect streaming bucket peaks in fixed chunks (max 2048 coarse buckets -> ~8 KB RAM).
    const MAX_COARSE_BUCKETS: usize = 2048;
    let frames_per_bucket = if total_frames_est > 0 {
        (total_frames_est as usize / bars).max(256)
    } else {
        4096
    };

    let mut buckets: Vec<f32> = Vec::with_capacity(bars.max(64));
    let mut current_peak: f32 = 0.0;
    let mut frames_in_bucket: usize = 0;
    let mut total_decoded_frames: u64 = 0;

    // Hard cap decoded frames (~20 minutes at 48kHz) so huge multi-hour files stay snappy.
    const MAX_STREAM_FRAMES: u64 = 48_000 * 60 * 20;

    while let Some(packet) = match format.next_packet() {
        Ok(pkt) => pkt,
        Err(SymphoniaError::IoError(_)) => None,
        Err(err) => return Err(err.into()),
    } {
        if packet.track_id != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(buf) => buf,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(err) => return Err(err.into()),
        };

        let (pkt_peak, pkt_frames) = measure_buffer_peak(decoded);
        current_peak = current_peak.max(pkt_peak);
        frames_in_bucket += pkt_frames;
        total_decoded_frames += pkt_frames as u64;

        if frames_in_bucket >= frames_per_bucket {
            if buckets.len() < MAX_COARSE_BUCKETS {
                buckets.push(current_peak);
            } else {
                // Fold buckets in half in-place to keep peak memory strictly O(MAX_COARSE_BUCKETS).
                let half = buckets.len() / 2;
                for i in 0..half {
                    buckets[i] = buckets[2 * i].max(buckets[2 * i + 1]);
                }
                buckets.truncate(half);
                buckets.push(current_peak);
            }
            current_peak = 0.0;
            frames_in_bucket = 0;
        }

        if total_decoded_frames >= MAX_STREAM_FRAMES {
            break;
        }
    }

    if frames_in_bucket > 0 {
        buckets.push(current_peak);
    }

    let peaks = resample_peaks(&buckets, bars);
    let final_duration = if duration_secs > 0.0 {
        duration_secs
    } else if sample_rate > 0 {
        total_decoded_frames as f64 / sample_rate as f64
    } else {
        0.0
    };

    Ok(AudioWaveform {
        peaks,
        duration_secs: final_duration,
        sample_rate,
        channels,
        codec_label,
    })
}

fn measure_buffer_peak(buf: GenericAudioBufferRef<'_>) -> (f32, usize) {
    let frames = buf.frames();
    let peak = match buf {
        GenericAudioBufferRef::F32(b) => fold_planes(b, |s| s.abs()),
        GenericAudioBufferRef::F64(b) => fold_planes(b, |s| s.abs() as f32),
        GenericAudioBufferRef::S16(b) => fold_planes(b, |s| (s as f32 / 32768.0).abs()),
        GenericAudioBufferRef::S32(b) => fold_planes(b, |s| (s as f32 / 2_147_483_648.0).abs()),
        GenericAudioBufferRef::S24(b) => fold_planes(b, |s| (s.inner() as f32 / 8_388_608.0).abs()),
        GenericAudioBufferRef::S8(b) => fold_planes(b, |s| (s as f32 / 128.0).abs()),
        GenericAudioBufferRef::U8(b) => fold_planes(b, |s| ((s as f32 - 128.0) / 128.0).abs()),
        GenericAudioBufferRef::U16(b) => fold_planes(b, |s| ((s as f32 - 32768.0) / 32768.0).abs()),
        GenericAudioBufferRef::U24(b) => {
            fold_planes(b, |s| ((s.inner() as f32 - 8_388_608.0) / 8_388_608.0).abs())
        }
        GenericAudioBufferRef::U32(b) => {
            fold_planes(b, |s| ((s as f32 - 2_147_483_648.0) / 2_147_483_648.0).abs())
        }
    };
    (peak.clamp(0.0, 1.0), frames)
}

fn fold_planes<S: Sample + Copy, A: Audio<S>>(buf: &A, to_norm: impl Fn(S) -> f32) -> f32 {
    let mut peak = 0.0f32;
    let mut plane_idx = 0usize;
    while let Some(plane) = buf.plane(plane_idx) {
        for &sample in plane {
            peak = peak.max(to_norm(sample));
        }
        plane_idx += 1;
    }
    peak
}

fn resample_peaks(buckets: &[f32], bars: usize) -> Vec<f32> {
    if buckets.is_empty() {
        return vec![0.08; bars];
    }
    let mut out = vec![0.0f32; bars];
    let n = buckets.len();
    for (i, slot) in out.iter_mut().enumerate() {
        let start = (i * n) / bars;
        let end = (((i + 1) * n) / bars).max(start + 1).min(n);
        let mut peak = 0.0f32;
        for &v in &buckets[start..end] {
            peak = peak.max(v);
        }
        *slot = peak;
    }
    let max_val = out.iter().copied().fold(0.0f32, f32::max);
    if max_val > 0.001 {
        for v in &mut out {
            *v = (*v / max_val).clamp(0.06, 1.0);
        }
    } else {
        out.fill(0.08);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    /// Synthesize a valid 1-second 16-bit PCM mono WAV sine sweep without external fixtures.
    fn write_test_wav(path: &Path) {
        let sample_rate: u32 = 16_000;
        let num_samples: u32 = sample_rate;
        let data_bytes: u32 = num_samples * 2;
        let mut f = File::create(path).unwrap();
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_bytes).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap(); // PCM
        f.write_all(&1u16.to_le_bytes()).unwrap(); // mono
        f.write_all(&sample_rate.to_le_bytes()).unwrap();
        f.write_all(&(sample_rate * 2).to_le_bytes()).unwrap();
        f.write_all(&2u16.to_le_bytes()).unwrap();
        f.write_all(&16u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_bytes.to_le_bytes()).unwrap();
        for i in 0..num_samples {
            let t = i as f32 / sample_rate as f32;
            let amp = (t * 0.8 + 0.2) * (2.0 * std::f32::consts::PI * 440.0 * t).sin();
            let s = (amp * 30_000.0) as i16;
            f.write_all(&s.to_le_bytes()).unwrap();
        }
    }

    #[test]
    fn streams_wav_peaks_without_full_pcm_buffer() {
        let tmp = NamedTempFile::with_suffix(".wav").expect("temp wav");
        write_test_wav(tmp.path());

        let wf = extract_audio_waveform(tmp.path(), 64).expect("extract peaks");
        assert_eq!(wf.peaks.len(), 64);
        assert_eq!(wf.sample_rate, 16_000);
        assert_eq!(wf.channels, 1);
        assert!((wf.duration_secs - 1.0).abs() < 0.05);
        assert!(wf.peaks[60] > wf.peaks[2]);
    }
}
