//! Multi-format audio conversion, FFmpeg detection/fallback, and universal metadata
//! tagging for TiyaMusic downloads.
//!
//! Built-in codecs cover all five output formats without requiring any external binary
//! on Windows 10/11:
//! - **M4A:** Preserves YouTube's native AAC-in-MP4 stream (default, zero re-encoding).
//! - **MP3:** `mp3lame-encoder` (LAME C library, statically linked, LGPL-3.0).
//! - **OPUS:** Pure-Rust `rusty_opus::OpusEncoder` wrapped in RFC 7845 Ogg Opus.
//! - **FLAC:** Pure-Rust `flacenc` 16-bit lossless compression.
//! - **WAV:** Pure-Rust 16-bit signed LE PCM RIFF/WAVE.
//!
//! When an optional `ffmpeg` binary is installed (`PATH` or `<data_dir>/ffmpeg`), its
//! version and available encoders are probed cleanly so FFmpeg-based conversion and
//! version checks can also run without crashing when absent.

use std::io::Write;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::model::{Link, Track};

/// Supported output audio formats for TiyaMusic downloads.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum DownloadFormat {
    #[default]
    M4a,
    Mp3,
    Opus,
    Flac,
    Wav,
}

impl DownloadFormat {
    pub const ALL: [Self; 5] = [Self::M4a, Self::Mp3, Self::Opus, Self::Flac, Self::Wav];

    pub const fn key(self) -> &'static str {
        match self {
            Self::M4a => "m4a",
            Self::Mp3 => "mp3",
            Self::Opus => "opus",
            Self::Flac => "flac",
            Self::Wav => "wav",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "mp3" => Self::Mp3,
            "opus" => Self::Opus,
            "flac" => Self::Flac,
            "wav" => Self::Wav,
            _ => Self::M4a,
        }
    }

    pub const fn extension(self) -> &'static str {
        self.key()
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::M4a => "M4A",
            Self::Mp3 => "MP3",
            Self::Opus => "OPUS",
            Self::Flac => "FLAC",
            Self::Wav => "WAV",
        }
    }

    pub const fn codec_summary(self) -> &'static str {
        match self {
            Self::M4a => "AAC (Native stream)",
            Self::Mp3 => "MP3 (LAME)",
            Self::Opus => "Opus (Ogg)",
            Self::Flac => "FLAC (Lossless container)",
            Self::Wav => "WAV (Uncompressed PCM)",
        }
    }

    pub const fn is_lossless_container(self) -> bool {
        matches!(self, Self::Flac | Self::Wav)
    }

    /// Quality options that make sense for this format.
    pub const fn valid_qualities(self) -> &'static [DownloadQuality] {
        match self {
            Self::M4a => &[
                DownloadQuality::BestAvailable,
                DownloadQuality::Kbps256,
                DownloadQuality::Kbps128,
            ],
            Self::Mp3 => &[
                DownloadQuality::BestAvailable,
                DownloadQuality::Kbps320,
                DownloadQuality::Kbps256,
                DownloadQuality::Kbps192,
                DownloadQuality::Kbps128,
            ],
            Self::Opus => &[
                DownloadQuality::BestAvailable,
                DownloadQuality::Kbps256,
                DownloadQuality::Kbps192,
                DownloadQuality::Kbps128,
            ],
            Self::Flac | Self::Wav => &[DownloadQuality::BestAvailable],
        }
    }

    pub fn supports_quality(self, quality: DownloadQuality) -> bool {
        self.valid_qualities().contains(&quality)
    }

    pub fn normalize_quality(self, quality: DownloadQuality) -> DownloadQuality {
        if self.supports_quality(quality) {
            quality
        } else {
            self.valid_qualities()
                .first()
                .copied()
                .unwrap_or(DownloadQuality::BestAvailable)
        }
    }
}

/// Target audio quality setting.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum DownloadQuality {
    #[default]
    BestAvailable,
    Kbps320,
    Kbps256,
    Kbps192,
    Kbps128,
}

impl DownloadQuality {
    pub const fn key(self) -> &'static str {
        match self {
            Self::BestAvailable => "best",
            Self::Kbps320 => "320",
            Self::Kbps256 => "256",
            Self::Kbps192 => "192",
            Self::Kbps128 => "128",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "320" | "320kbps" => Self::Kbps320,
            "256" | "256kbps" => Self::Kbps256,
            "192" | "192kbps" => Self::Kbps192,
            "128" | "128kbps" => Self::Kbps128,
            _ => Self::BestAvailable,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::BestAvailable => "Best available",
            Self::Kbps320 => "320 kbps",
            Self::Kbps256 => "256 kbps",
            Self::Kbps192 => "192 kbps",
            Self::Kbps128 => "128 kbps",
        }
    }

    pub const fn kbps(self, format: DownloadFormat) -> Option<u32> {
        match format {
            DownloadFormat::Flac | DownloadFormat::Wav => None,
            DownloadFormat::M4a => Some(match self {
                Self::BestAvailable | Self::Kbps256 | Self::Kbps320 => 256,
                Self::Kbps192 => 192,
                Self::Kbps128 => 128,
            }),
            DownloadFormat::Mp3 => Some(match self {
                Self::BestAvailable | Self::Kbps320 => 320,
                Self::Kbps256 => 256,
                Self::Kbps192 => 192,
                Self::Kbps128 => 128,
            }),
            DownloadFormat::Opus => Some(match self {
                Self::BestAvailable | Self::Kbps256 | Self::Kbps320 => 256,
                Self::Kbps192 => 192,
                Self::Kbps128 => 128,
            }),
        }
    }
}

/// Complete download output configuration chosen by user or defaults.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct DownloadSpec {
    pub format: DownloadFormat,
    pub quality: DownloadQuality,
}

impl DownloadSpec {
    pub fn new(format: DownloadFormat, quality: DownloadQuality) -> Self {
        Self {
            format,
            quality: format.normalize_quality(quality),
        }
    }

    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.format.supports_quality(self.quality),
            "quality {} is not valid for format {}",
            self.quality.label(),
            self.format.label()
        );
        Ok(())
    }

    pub fn summary(self) -> String {
        if self.format.is_lossless_container() {
            format!("{} • Lossless", self.format.label())
        } else {
            format!("{} • {}", self.format.label(), self.quality.label())
        }
    }
}

/// Encoder execution backend.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ConversionBackend {
    /// Built-in static Rust/LAME encoders (default; works without FFmpeg installed).
    #[default]
    Builtin,
    /// External `ffmpeg` executable (validated for presence and codec support).
    Ffmpeg,
}

/// Detected FFmpeg binary version and encoder support.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FfmpegInfo {
    pub path: PathBuf,
    pub version_line: String,
    pub major: u32,
    pub minor: u32,
    pub compatible: bool,
    pub has_mp3: bool,
    pub has_opus: bool,
    pub has_flac: bool,
    pub has_wav: bool,
}

impl FfmpegInfo {
    pub fn supports(&self, format: DownloadFormat) -> bool {
        self.compatible
            && match format {
                DownloadFormat::M4a => true,
                DownloadFormat::Mp3 => self.has_mp3,
                DownloadFormat::Opus => self.has_opus,
                DownloadFormat::Flac => self.has_flac,
                DownloadFormat::Wav => self.has_wav,
            }
    }
}

/// Parse an `ffmpeg -version` banner into `(major, minor)`.
pub fn parse_ffmpeg_version(banner: &str) -> Option<(u32, u32)> {
    let line = banner.lines().next()?.trim();
    let rest = line.strip_prefix("ffmpeg version ")?;
    let token = rest.split_whitespace().next()?.trim_start_matches('n');
    let mut nums = token.split('.');
    let major = nums.next()?.parse::<u32>().ok()?;
    let minor = nums
        .next()
        .and_then(|s| {
            s.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .ok()
        })
        .unwrap_or(0);
    Some((major, minor))
}

/// Locate `ffmpeg` in `custom_bin`, `<data_dir>/ffmpeg/`, or `PATH`, and check its version
/// and required encoders. Returns `Err` cleanly when unavailable or incompatible.
pub fn probe_ffmpeg(
    custom_bin: Option<&Path>,
    data_dir: Option<&Path>,
) -> anyhow::Result<FfmpegInfo> {
    let exe_name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let candidate = if let Some(p) = custom_bin {
        anyhow::ensure!(p.is_file(), "FFmpeg binary not found at {}", p.display());
        p.to_path_buf()
    } else if let Some(local) = data_dir
        .map(|d| d.join("ffmpeg").join(exe_name))
        .filter(|p| p.is_file())
    {
        local
    } else {
        PathBuf::from(exe_name)
    };

    let mut ver_cmd = std::process::Command::new(&candidate);
    ver_cmd.arg("-version");
    hide_window(&mut ver_cmd);
    let ver_out = ver_cmd
        .output()
        .map_err(|e| anyhow::anyhow!("FFmpeg is not available ({e})"))?;
    anyhow::ensure!(
        ver_out.status.success(),
        "FFmpeg exited with status {}",
        ver_out.status
    );
    let stdout = String::from_utf8_lossy(&ver_out.stdout);
    let version_line = stdout.lines().next().unwrap_or_default().trim().to_owned();
    let (major, minor) = parse_ffmpeg_version(&stdout)
        .ok_or_else(|| anyhow::anyhow!("unrecognized FFmpeg version output: {version_line}"))?;
    let compatible = major > 4 || (major == 4 && minor >= 4);

    let mut enc_cmd = std::process::Command::new(&candidate);
    enc_cmd.args(["-hide_banner", "-encoders"]);
    hide_window(&mut enc_cmd);
    let enc_out = enc_cmd
        .output()
        .map_err(|e| anyhow::anyhow!("couldn't query FFmpeg encoders ({e})"))?;
    let encoders = String::from_utf8_lossy(&enc_out.stdout);

    Ok(FfmpegInfo {
        path: candidate,
        version_line,
        major,
        minor,
        compatible,
        has_mp3: encoders.contains("libmp3lame"),
        has_opus: encoders.contains("libopus"),
        has_flac: encoders.contains(" flac "),
        has_wav: encoders.contains("pcm_s16le"),
    })
}

#[cfg(windows)]
fn hide_window(cmd: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut std::process::Command) {}

/// Reliably estimate output file size in bytes given duration in seconds.
pub fn estimate_bytes(
    duration_secs: Option<u32>,
    spec: DownloadSpec,
    known_source_bytes: Option<u64>,
) -> Option<u64> {
    if spec.format == DownloadFormat::M4a
        && matches!(spec.quality, DownloadQuality::BestAvailable)
        && let Some(sz) = known_source_bytes
        && sz > 0
    {
        return Some(sz);
    }
    let secs = duration_secs? as u64;
    if secs == 0 {
        return None;
    }
    const HEADER_AND_ART_OVERHEAD: u64 = 48 * 1024;
    let est = match spec.format {
        DownloadFormat::Wav => secs.saturating_mul(44_100 * 2 * 2) + 44,
        // Typical pop/rock stereo 16-bit 44.1 kHz FLAC compresses to ~58-65% of PCM.
        DownloadFormat::Flac => {
            secs.saturating_mul(44_100 * 4 * 60 / 100) + HEADER_AND_ART_OVERHEAD
        }
        DownloadFormat::M4a => {
            let kbps = match spec.quality {
                DownloadQuality::Kbps128 => 128,
                // Without Premium, YouTube serves ~128 kbps AAC; conservative midpoint when unknown.
                DownloadQuality::BestAvailable
                | DownloadQuality::Kbps256
                | DownloadQuality::Kbps320 => 192,
                DownloadQuality::Kbps192 => 192,
            };
            secs.saturating_mul(kbps * 1000 / 8) + HEADER_AND_ART_OVERHEAD
        }
        DownloadFormat::Mp3 | DownloadFormat::Opus => {
            let kbps = spec.quality.kbps(spec.format).unwrap_or(256) as u64;
            secs.saturating_mul(kbps * 1000 / 8) + HEADER_AND_ART_OVERHEAD
        }
    };
    Some(est)
}

pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{:.0} KB", (b / KB).max(1.0))
    }
}

/// Guard that cleans up temporary `.part` files on failure, panic, or cancellation unless
/// explicitly disarmed upon final rename.
pub struct TempFileGuard {
    path: Option<PathBuf>,
}

impl TempFileGuard {
    pub fn new(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    pub fn path(&self) -> &Path {
        self.path.as_deref().unwrap_or_else(|| Path::new(""))
    }

    /// Atomically move the temporary file to `dest` and disarm cleanup.
    pub fn commit(mut self, dest: &Path) -> anyhow::Result<()> {
        let Some(src) = self.path.take() else {
            anyhow::bail!("temporary file already consumed");
        };
        if let Err(e) = std::fs::rename(&src, dest) {
            let _ = std::fs::remove_file(&src);
            return Err(e.into());
        }
        Ok(())
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if let Some(p) = self.path.take() {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Phases emitted while converting & saving a downloaded song.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConvertStage {
    Decoding,
    Encoding,
    Tagging,
}

#[derive(Clone, Debug)]
pub struct PcmAudio {
    pub samples: Vec<f32>,
    pub channels: u16,
    pub sample_rate: u32,
}

struct PcmSource {
    samples: Vec<f32>,
    pos: usize,
    channels: u16,
    sample_rate: u32,
}

impl Iterator for PcmSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let s = self.samples.get(self.pos).copied()?;
        self.pos += 1;
        Some(s)
    }
}

impl rodio::Source for PcmSource {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.pos))
    }
    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(self.channels).unwrap_or(NonZero::<u16>::MIN)
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(self.sample_rate).unwrap_or(NonZero::<u32>::MIN)
    }
    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() / self.channels.max(1) as usize;
        Some(Duration::from_secs_f64(
            frames as f64 / self.sample_rate.max(1) as f64,
        ))
    }
}

/// Decode complete stream bytes (AAC/MP4, WebM Opus, Ogg Opus, MP3, FLAC, WAV) into
/// interleaved `f32` PCM, checking `cancel` cooperatively.
pub fn decode_to_pcm(
    audio: &[u8],
    duration_ms: u64,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> anyhow::Result<PcmAudio> {
    if cancel.load(Ordering::Relaxed) {
        anyhow::bail!("cancelled");
    }
    let shared = crate::stream::Shared::from_bytes(audio.to_vec(), duration_ms, None);
    let mut dec = crate::stream::decoder(shared, true)?;
    let channels = rodio::Source::channels(&dec).get();
    let sample_rate = rodio::Source::sample_rate(&dec).get();
    anyhow::ensure!(
        channels > 0 && sample_rate > 0,
        "invalid decoded audio stream"
    );

    let expected_samples = rodio::Source::total_duration(&dec)
        .or_else(|| (duration_ms > 0).then(|| Duration::from_millis(duration_ms)))
        .map(|d| (d.as_secs_f64() * sample_rate as f64 * channels as f64) as usize)
        .unwrap_or(0);
    let mut samples = Vec::with_capacity(expected_samples);
    let mut count = 0usize;
    for s in &mut dec {
        samples.push(s.clamp(-1.0, 1.0));
        count += 1;
        if count.is_multiple_of(8192) {
            if cancel.load(Ordering::Relaxed) {
                anyhow::bail!("cancelled");
            }
            if expected_samples > 0 {
                on_progress((samples.len() as f32 / expected_samples as f32).clamp(0.0, 1.0));
            }
        }
    }
    anyhow::ensure!(
        !samples.is_empty(),
        "decoded audio stream contained no samples"
    );
    on_progress(1.0);
    Ok(PcmAudio {
        samples,
        channels,
        sample_rate,
    })
}

fn resample_pcm(
    pcm: PcmAudio,
    target_channels: u16,
    target_rate: u32,
    cancel: &AtomicBool,
) -> anyhow::Result<PcmAudio> {
    if pcm.channels == target_channels && pcm.sample_rate == target_rate {
        return Ok(pcm);
    }
    let src = PcmSource {
        samples: pcm.samples,
        pos: 0,
        channels: pcm.channels,
        sample_rate: pcm.sample_rate,
    };
    let iter = rodio::source::UniformSourceIterator::new(
        src,
        NonZero::new(target_channels).ok_or_else(|| anyhow::anyhow!("invalid channels"))?,
        NonZero::new(target_rate).ok_or_else(|| anyhow::anyhow!("invalid sample rate"))?,
    );
    let mut out = Vec::new();
    for (i, s) in iter.enumerate() {
        out.push(s.clamp(-1.0, 1.0));
        if i.is_multiple_of(16384) && cancel.load(Ordering::Relaxed) {
            anyhow::bail!("cancelled");
        }
    }
    Ok(PcmAudio {
        samples: out,
        channels: target_channels,
        sample_rate: target_rate,
    })
}

#[inline]
fn f32_to_i16(s: f32) -> i16 {
    (s.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// Convert `source_audio` and write an untagged file to `part_path`, then apply container-safe
/// metadata tags (unless `spec.format == DownloadFormat::M4a` and using the native AAC bytes).
#[allow(clippy::too_many_arguments)]
pub fn convert_and_tag(
    source_audio: &[u8],
    duration_ms: u64,
    spec: DownloadSpec,
    backend: ConversionBackend,
    custom_ffmpeg: Option<&Path>,
    data_dir: Option<&Path>,
    part_path: &Path,
    track: &Track,
    cover: Option<&[u8]>,
    lyrics: Option<&str>,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(ConvertStage, f32),
) -> anyhow::Result<()> {
    spec.validate()?;
    if cancel.load(Ordering::Relaxed) {
        anyhow::bail!("cancelled");
    }

    // Native M4A shortcut preserves the existing YouTube AAC-in-MP4 pipeline without lossy transcoding
    // when MP4 bytes are supplied and BestAvailable / default native stream was fetched.
    if spec.format == DownloadFormat::M4a
        && matches!(spec.quality, DownloadQuality::BestAvailable)
        && source_audio.get(4..8) == Some(b"ftyp")
        && backend == ConversionBackend::Builtin
    {
        let mut bytes = source_audio.to_vec();
        if bytes.get(8..12) == Some(b"dash") {
            bytes[8..12].copy_from_slice(b"M4A ");
        }
        std::fs::write(part_path, &bytes)?;
        on_progress(ConvertStage::Tagging, 0.5);
        tag_file(part_path, spec.format, track, cover, lyrics)?;
        on_progress(ConvertStage::Tagging, 1.0);
        return Ok(());
    }

    if backend == ConversionBackend::Ffmpeg {
        run_ffmpeg_convert(
            source_audio,
            spec,
            custom_ffmpeg,
            data_dir,
            part_path,
            cancel,
            on_progress,
        )?;
        on_progress(ConvertStage::Tagging, 0.5);
        tag_file(part_path, spec.format, track, cover, lyrics)?;
        on_progress(ConvertStage::Tagging, 1.0);
        return Ok(());
    }

    // Native built-in conversion pipeline (all 5 formats, works completely offline without ffmpeg).
    on_progress(ConvertStage::Decoding, 0.0);
    let pcm = decode_to_pcm(source_audio, duration_ms, cancel, &mut |p| {
        on_progress(ConvertStage::Decoding, p);
    })?;
    if cancel.load(Ordering::Relaxed) {
        anyhow::bail!("cancelled");
    }

    on_progress(ConvertStage::Encoding, 0.0);
    match spec.format {
        DownloadFormat::M4a => {
            // Reached only when M4A was explicitly requested with a non-MP4 source (e.g. WebM Opus
            // fallback) or when FFmpeg wasn't used; preserve MP4 if input was already MP4, otherwise
            // error honestly rather than silently writing another format with an `.m4a` extension.
            anyhow::ensure!(
                source_audio.get(4..8) == Some(b"ftyp"),
                "M4A download requires an MP4/AAC stream or FFmpeg AAC encoder"
            );
            let mut bytes = source_audio.to_vec();
            if bytes.get(8..12) == Some(b"dash") {
                bytes[8..12].copy_from_slice(b"M4A ");
            }
            std::fs::write(part_path, &bytes)?;
        }
        DownloadFormat::Mp3 => {
            let kbps = spec.quality.kbps(DownloadFormat::Mp3).unwrap_or(320);
            encode_mp3(&pcm, kbps, part_path, cancel, &mut |p| {
                on_progress(ConvertStage::Encoding, p);
            })?;
        }
        DownloadFormat::Opus => {
            let kbps = spec.quality.kbps(DownloadFormat::Opus).unwrap_or(256);
            encode_ogg_opus(pcm, kbps, part_path, cancel, &mut |p| {
                on_progress(ConvertStage::Encoding, p);
            })?;
        }
        DownloadFormat::Flac => {
            encode_flac(&pcm, part_path, cancel, &mut |p| {
                on_progress(ConvertStage::Encoding, p);
            })?;
        }
        DownloadFormat::Wav => {
            encode_wav(&pcm, part_path, cancel, &mut |p| {
                on_progress(ConvertStage::Encoding, p);
            })?;
        }
    }

    if cancel.load(Ordering::Relaxed) {
        anyhow::bail!("cancelled");
    }
    on_progress(ConvertStage::Tagging, 0.5);
    tag_file(part_path, spec.format, track, cover, lyrics)?;
    on_progress(ConvertStage::Tagging, 1.0);
    Ok(())
}

fn run_ffmpeg_convert(
    source_audio: &[u8],
    spec: DownloadSpec,
    custom_bin: Option<&Path>,
    data_dir: Option<&Path>,
    part_path: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(ConvertStage, f32),
) -> anyhow::Result<()> {
    let info = probe_ffmpeg(custom_bin, data_dir)?;
    anyhow::ensure!(
        info.compatible,
        "installed FFmpeg ({}) is older than required 4.4+",
        info.version_line
    );
    anyhow::ensure!(
        info.supports(spec.format),
        "installed FFmpeg does not have required encoder for {}",
        spec.format.label()
    );
    let in_ext = if source_audio.get(4..8) == Some(b"ftyp") {
        "m4a"
    } else if source_audio.starts_with(b"OggS") {
        "opus"
    } else if source_audio.starts_with(b"fLaC") {
        "flac"
    } else if source_audio.starts_with(b"RIFF") {
        "wav"
    } else {
        "webm"
    };
    let in_tmp = part_path.with_extension(format!("in.{in_ext}.part"));
    let _in_guard = TempFileGuard::new(in_tmp.clone());
    std::fs::write(&in_tmp, source_audio)?;

    let mut cmd = std::process::Command::new(&info.path);
    hide_window(&mut cmd);
    cmd.args(["-y", "-v", "error", "-i"])
        .arg(&in_tmp)
        .arg("-vn");
    match spec.format {
        DownloadFormat::M4a => {
            let br = format!("{}k", spec.quality.kbps(DownloadFormat::M4a).unwrap_or(256));
            cmd.args(["-f", "mp4", "-c:a", "aac", "-b:a", &br]);
        }
        DownloadFormat::Mp3 => {
            let br = format!("{}k", spec.quality.kbps(DownloadFormat::Mp3).unwrap_or(320));
            cmd.args(["-f", "mp3", "-c:a", "libmp3lame", "-b:a", &br]);
        }
        DownloadFormat::Opus => {
            let br = format!(
                "{}k",
                spec.quality.kbps(DownloadFormat::Opus).unwrap_or(256)
            );
            cmd.args(["-f", "opus", "-c:a", "libopus", "-b:a", &br]);
        }
        DownloadFormat::Flac => {
            cmd.args(["-f", "flac", "-c:a", "flac"]);
        }
        DownloadFormat::Wav => {
            cmd.args(["-f", "wav", "-c:a", "pcm_s16le"]);
        }
    }
    cmd.arg(part_path);
    on_progress(ConvertStage::Encoding, 0.25);
    let mut child = cmd.spawn()?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!("cancelled");
        }
        if let Some(status) = child.try_wait()? {
            anyhow::ensure!(status.success(), "FFmpeg conversion failed ({status})");
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    on_progress(ConvertStage::Encoding, 1.0);
    Ok(())
}

fn encode_mp3(
    pcm: &PcmAudio,
    kbps: u32,
    out_path: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> anyhow::Result<()> {
    use mp3lame_encoder::{Bitrate, Builder, FlushNoGap, InterleavedPcm, Quality};

    let ch = pcm.channels.min(2);
    let pcm_fixed;
    let src = if pcm.channels != ch || pcm.sample_rate < 8000 {
        pcm_fixed = resample_pcm(pcm.clone(), ch, 44_100, cancel)?;
        &pcm_fixed
    } else {
        pcm
    };

    let brate = match kbps {
        320 => Bitrate::Kbps320,
        256 => Bitrate::Kbps256,
        192 => Bitrate::Kbps192,
        128 => Bitrate::Kbps128,
        _ => anyhow::bail!("unsupported MP3 bitrate: {kbps} kbps"),
    };

    let mut builder =
        Builder::new().ok_or_else(|| anyhow::anyhow!("couldn't create MP3 encoder"))?;
    builder
        .set_num_channels(ch as u8)
        .map_err(|e| anyhow::anyhow!("mp3 channels: {e:?}"))?;
    builder
        .set_sample_rate(src.sample_rate)
        .map_err(|e| anyhow::anyhow!("mp3 sample rate: {e:?}"))?;
    builder
        .set_brate(brate)
        .map_err(|e| anyhow::anyhow!("mp3 bitrate: {e:?}"))?;
    builder
        .set_quality(Quality::Best)
        .map_err(|e| anyhow::anyhow!("mp3 quality: {e:?}"))?;
    let mut encoder = builder
        .build()
        .map_err(|e| anyhow::anyhow!("mp3 init: {e:?}"))?;

    let i16_samples: Vec<i16> = src.samples.iter().copied().map(f32_to_i16).collect();
    let chunk_len = (1152 * 16 * ch as usize).max(ch as usize);
    let total = i16_samples.len().max(1);
    let mut out = Vec::with_capacity(total / 4);
    let mut written_samples = 0usize;

    for chunk in i16_samples.chunks(chunk_len) {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("cancelled");
        }
        out.reserve(mp3lame_encoder::max_required_buffer_size(chunk.len()));
        encoder
            .encode_to_vec(InterleavedPcm(chunk), &mut out)
            .map_err(|e| anyhow::anyhow!("mp3 encode: {e:?}"))?;
        written_samples += chunk.len();
        on_progress((written_samples as f32 / total as f32).clamp(0.0, 0.95));
    }

    out.reserve(7200);
    encoder
        .flush_to_vec::<FlushNoGap>(&mut out)
        .map_err(|e| anyhow::anyhow!("mp3 flush: {e:?}"))?;

    let mut file = std::fs::File::create(out_path)?;
    file.write_all(&out)?;
    file.flush()?;
    on_progress(1.0);
    Ok(())
}

const OGG_CRC_POLY: u32 = 0x04c1_1db7;

fn ogg_crc32(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for &b in data {
        crc ^= (b as u32) << 24;
        for _ in 0..8 {
            crc = if crc & 0x8000_0000 != 0 {
                (crc << 1) ^ OGG_CRC_POLY
            } else {
                crc << 1
            };
        }
    }
    crc
}

fn write_ogg_page(
    out: &mut impl Write,
    body: &[u8],
    granule: u64,
    serial: u32,
    seq: u32,
    header_type: u8,
) -> std::io::Result<()> {
    let mut segs = Vec::new();
    let mut rem = body.len();
    loop {
        if rem >= 255 {
            segs.push(255u8);
            rem -= 255;
        } else {
            segs.push(rem as u8);
            break;
        }
    }
    let mut page = Vec::with_capacity(27 + segs.len() + body.len());
    page.extend_from_slice(b"OggS");
    page.push(0);
    page.push(header_type);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&serial.to_le_bytes());
    page.extend_from_slice(&seq.to_le_bytes());
    page.extend_from_slice(&0u32.to_le_bytes());
    page.push(segs.len() as u8);
    page.extend_from_slice(&segs);
    page.extend_from_slice(body);
    let crc = ogg_crc32(&page);
    page[22..26].copy_from_slice(&crc.to_le_bytes());
    out.write_all(&page)
}

fn encode_ogg_opus(
    pcm: PcmAudio,
    kbps: u32,
    out_path: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> anyhow::Result<()> {
    use rusty_opus::{Application, OpusEncoder};

    const OPUS_RATE: u32 = 48_000;
    const FRAME_SAMPLES: usize = 960; // 20 ms at 48 kHz
    const PRE_SKIP: u16 = 312;

    let ch = pcm.channels.min(2).max(1);
    let orig_rate = pcm.sample_rate;
    let resampled = resample_pcm(pcm, ch, OPUS_RATE, cancel)?;
    let ch_usize = ch as usize;
    let original_frames = resampled.samples.len() / ch_usize;

    let mut enc = OpusEncoder::new(OPUS_RATE as i32, ch_usize, Application::Audio)
        .map_err(|e| anyhow::anyhow!("opus init: {e:?}"))?;
    enc.bitrate_bps = (kbps * 1000) as i32;

    let mut file = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let serial: u32 = 0x5449_5941; // "TIYA"
    let mut seq = 0u32;

    // 1. OpusHead BOF page (RFC 7845 §5.1)
    let mut head = Vec::with_capacity(19);
    head.extend_from_slice(b"OpusHead");
    head.push(1);
    head.push(ch as u8);
    head.extend_from_slice(&PRE_SKIP.to_le_bytes());
    head.extend_from_slice(&orig_rate.to_le_bytes());
    head.extend_from_slice(&0i16.to_le_bytes());
    head.push(0);
    write_ogg_page(&mut file, &head, 0, serial, seq, 0x02)?;
    seq += 1;

    // 2. OpusTags page (RFC 7845 §5.2)
    let mut tags = Vec::new();
    tags.extend_from_slice(b"OpusTags");
    let vendor = b"TiyaMusic (rusty-opus)";
    tags.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    tags.extend_from_slice(vendor);
    tags.extend_from_slice(&0u32.to_le_bytes());
    write_ogg_page(&mut file, &tags, 0, serial, seq, 0x00)?;
    seq += 1;

    // 3. Encode 20 ms frames (padding tail cleanly with silence, trimmed by final granule position)
    let step = FRAME_SAMPLES * ch_usize;
    let total_chunks = original_frames.div_ceil(FRAME_SAMPLES).max(1);
    let mut frame_buf = vec![0.0f32; step];
    let mut pkt_buf = [0u8; 4000];
    let mut granule: u64 = PRE_SKIP as u64;

    for idx in 0..total_chunks {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("cancelled");
        }
        let start = idx * step;
        let end = (start + step).min(resampled.samples.len());
        let avail = end - start;
        frame_buf[..avail].copy_from_slice(&resampled.samples[start..end]);
        if avail < step {
            frame_buf[avail..].fill(0.0);
        }
        let n = enc
            .encode(&frame_buf, FRAME_SAMPLES, &mut pkt_buf)
            .map_err(|e| anyhow::anyhow!("opus encode: {e:?}"))?;
        let is_last = idx + 1 == total_chunks;
        if is_last {
            granule = PRE_SKIP as u64 + original_frames as u64;
        } else {
            granule += FRAME_SAMPLES as u64;
        }
        write_ogg_page(
            &mut file,
            &pkt_buf[..n],
            granule,
            serial,
            seq,
            if is_last { 0x04 } else { 0x00 },
        )?;
        seq += 1;
        if idx.is_multiple_of(16) || is_last {
            on_progress(((idx + 1) as f32 / total_chunks as f32).clamp(0.0, 1.0));
        }
    }
    file.flush()?;
    Ok(())
}

struct CancelFlacSource<'a> {
    samples: Vec<i32>,
    channels: usize,
    sample_rate: usize,
    read_head: usize,
    cancel: &'a AtomicBool,
    on_progress: &'a mut dyn FnMut(f32),
}

impl<'a> flacenc::source::Source for CancelFlacSource<'a> {
    fn channels(&self) -> usize {
        self.channels
    }
    fn bits_per_sample(&self) -> usize {
        16
    }
    fn sample_rate(&self) -> usize {
        self.sample_rate
    }
    fn read_samples<F: flacenc::source::Fill>(
        &mut self,
        block_size: usize,
        dest: &mut F,
    ) -> Result<usize, flacenc::error::SourceError> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(flacenc::error::SourceError::from_unknown());
        }
        let total_frames = self.samples.len() / self.channels;
        let remain = total_frames.saturating_sub(self.read_head);
        let take_frames = remain.min(block_size);
        let start = self.read_head * self.channels;
        let end = start + take_frames * self.channels;
        dest.fill_interleaved(&self.samples[start..end])?;
        self.read_head += take_frames;
        (self.on_progress)((self.read_head as f32 / total_frames.max(1) as f32).clamp(0.0, 1.0));
        Ok(take_frames)
    }
    fn len_hint(&self) -> Option<usize> {
        Some(self.samples.len() / self.channels)
    }
}

fn encode_flac(
    pcm: &PcmAudio,
    out_path: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> anyhow::Result<()> {
    use flacenc::bitsink::ByteSink;
    use flacenc::component::BitRepr;
    use flacenc::error::Verify;

    let ch = pcm.channels.min(8).max(1) as usize;
    let samples: Vec<i32> = pcm.samples.iter().map(|&s| f32_to_i16(s) as i32).collect();
    let config = flacenc::config::Encoder::default()
        .into_verified()
        .map_err(|(_, e)| anyhow::anyhow!("flac config: {e:?}"))?;
    let source = CancelFlacSource {
        samples,
        channels: ch,
        sample_rate: pcm.sample_rate as usize,
        read_head: 0,
        cancel,
        on_progress,
    };
    let mut stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
        .map_err(|e| {
            if cancel.load(Ordering::Relaxed) {
                anyhow::anyhow!("cancelled")
            } else {
                anyhow::anyhow!("flac encode: {e:?}")
            }
        })?;
    // Restore fixed-blocksize STREAMINFO invariant (add_frame shrinks min_block_size on a short
    // trailing frame, which causes Symphonia to treat ByFrame headers as invalid variable-blocksize).
    stream
        .stream_info_mut()
        .set_block_sizes(config.block_size, config.block_size)
        .map_err(|e| anyhow::anyhow!("flac stream info: {e:?}"))?;
    let mut sink = ByteSink::new();
    stream
        .write(&mut sink)
        .map_err(|e| anyhow::anyhow!("flac write: {e:?}"))?;
    std::fs::write(out_path, sink.as_slice())?;
    Ok(())
}

fn encode_wav(
    pcm: &PcmAudio,
    out_path: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> anyhow::Result<()> {
    let ch = pcm.channels.max(1);
    let rate = pcm.sample_rate.max(1);
    let bits: u16 = 16;
    let byte_rate = rate * ch as u32 * (bits as u32 / 8);
    let block_align = ch * (bits / 8);
    let data_bytes = u32::try_from(pcm.samples.len() * 2)
        .map_err(|_| anyhow::anyhow!("audio too large for standard 4 GB WAV"))?;
    let riff_size = 36u32.saturating_add(data_bytes);

    let mut file = std::fs::File::create(out_path)?;
    let mut hdr = Vec::with_capacity(44);
    hdr.extend_from_slice(b"RIFF");
    hdr.extend_from_slice(&riff_size.to_le_bytes());
    hdr.extend_from_slice(b"WAVE");
    hdr.extend_from_slice(b"fmt ");
    hdr.extend_from_slice(&16u32.to_le_bytes());
    hdr.extend_from_slice(&1u16.to_le_bytes()); // PCM
    hdr.extend_from_slice(&ch.to_le_bytes());
    hdr.extend_from_slice(&rate.to_le_bytes());
    hdr.extend_from_slice(&byte_rate.to_le_bytes());
    hdr.extend_from_slice(&block_align.to_le_bytes());
    hdr.extend_from_slice(&bits.to_le_bytes());
    hdr.extend_from_slice(b"data");
    hdr.extend_from_slice(&data_bytes.to_le_bytes());
    file.write_all(&hdr)?;

    let total = pcm.samples.len().max(1);
    let mut buf = Vec::with_capacity(16384 * 2);
    for (idx, chunk) in pcm.samples.chunks(16384).enumerate() {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("cancelled");
        }
        buf.clear();
        for &s in chunk {
            buf.extend_from_slice(&f32_to_i16(s).to_le_bytes());
        }
        file.write_all(&buf)?;
        on_progress(((idx + 1) * 16384).min(total) as f32 / total as f32);
    }
    file.flush()?;
    Ok(())
}

/// Normalize cover bytes into JPEG or PNG so every audio tagger accepts it.
fn normalize_cover(raw: &[u8]) -> Option<(Vec<u8>, bool /* is_png */)> {
    if raw.starts_with(b"\xff\xd8") {
        return Some((raw.to_vec(), false));
    }
    if raw.starts_with(b"\x89PNG") {
        return Some((raw.to_vec(), true));
    }
    // WebP or other image decoded and encoded as JPEG.
    let img = image::load_from_memory(raw).ok()?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Jpeg).ok()?;
    Some((out.into_inner(), false))
}

/// Apply full metadata tags (including cover art and lyrics) to any supported audio file.
pub fn tag_file(
    path: &Path,
    format: DownloadFormat,
    track: &Track,
    cover: Option<&[u8]>,
    lyrics: Option<&str>,
) -> anyhow::Result<()> {
    if format == DownloadFormat::M4a {
        return tag_m4a(path, track, cover, lyrics);
    }
    tag_with_lofty(path, format, track, cover, lyrics)
}

fn lofty_file_type(format: DownloadFormat) -> lofty::file::FileType {
    match format {
        DownloadFormat::M4a => lofty::file::FileType::Mp4,
        DownloadFormat::Mp3 => lofty::file::FileType::Mpeg,
        DownloadFormat::Opus => lofty::file::FileType::Opus,
        DownloadFormat::Flac => lofty::file::FileType::Flac,
        DownloadFormat::Wav => lofty::file::FileType::Wav,
    }
}

fn format_from_path(path: &Path) -> Option<DownloadFormat> {
    let ext = path.extension()?.to_str()?;
    let real_ext = if ext.eq_ignore_ascii_case("part") {
        Path::new(path.file_stem()?).extension()?.to_str()?
    } else {
        ext
    };
    match real_ext.to_ascii_lowercase().as_str() {
        "m4a" => Some(DownloadFormat::M4a),
        "mp3" => Some(DownloadFormat::Mp3),
        "opus" => Some(DownloadFormat::Opus),
        "flac" => Some(DownloadFormat::Flac),
        "wav" => Some(DownloadFormat::Wav),
        _ => None,
    }
}

fn tag_m4a(
    path: &Path,
    t: &Track,
    cover: Option<&[u8]>,
    lyrics: Option<&str>,
) -> anyhow::Result<()> {
    let mut tag = mp4ameta::Tag::read_from_path(path)?;
    tag.set_title(&t.title);
    for (i, a) in t.artists.iter().enumerate() {
        if i == 0 {
            tag.set_artist(&a.name);
        } else {
            tag.add_artist(&a.name);
        }
    }
    if let Some(a) = t.artists.first() {
        tag.set_album_artist(&a.name);
    }
    if let Some(album) = &t.album {
        tag.set_album(&album.name);
    }
    if let Some(n) = t.track_nr {
        tag.set_track_number(n);
    }
    if let Some(year) = &t.year
        && !year.trim().is_empty()
    {
        tag.set_year(year.trim());
    }
    if let Some(genre) = &t.genre
        && !genre.trim().is_empty()
    {
        tag.set_genre(genre.trim());
    }
    if t.explicit {
        tag.set_advisory_rating(mp4ameta::AdvisoryRating::Explicit);
    }
    if let Some(text) = lyrics.filter(|l| !l.trim().is_empty()) {
        tag.set_lyrics(text);
    }
    if let Some((bytes, is_png)) = cover.and_then(normalize_cover) {
        let img = if is_png {
            mp4ameta::Img::png(bytes)
        } else {
            mp4ameta::Img::jpeg(bytes)
        };
        tag.set_artwork(img);
    }
    tag.write_to_path(path)?;
    Ok(())
}

/// Parsed embedded lyrics returned by [`read_embedded_lyrics`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmbeddedLyrics {
    pub unsync: Option<String>,
    pub sync: Vec<(u32, String)>,
}

/// Parse standard LRC timestamp tags (`[mm:ss.xx]`, `[mm:ss.xxx]`, or `[hh:mm:ss.xx]`)
/// into sorted `(timestamp_ms, line_text)` entries suitable for ID3v2 `SYLT` frames.
pub fn parse_lrc_timestamps(lrc: &str) -> Vec<(u32, String)> {
    let mut entries = Vec::new();
    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        let mut line_times = Vec::new();
        while let Some(after_open) = rest.strip_prefix('[') {
            let Some((tag, rem)) = after_open.split_once(']') else {
                break;
            };
            if let Some(ms) = parse_lrc_tag_ms(tag) {
                line_times.push(ms);
                rest = rem;
            } else {
                break;
            }
        }
        if !line_times.is_empty() {
            let text = rest.trim().to_owned();
            for ms in line_times {
                entries.push((ms, text.clone()));
            }
        }
    }
    entries.sort_by_key(|(ms, _)| *ms);
    entries
}

fn parse_lrc_tag_ms(tag: &str) -> Option<u32> {
    let parts: Vec<&str> = tag.trim().split(':').collect();
    let (mins, sec_part) = match parts.as_slice() {
        [m, s] => (m.parse::<u64>().ok()?, *s),
        [h, m, s] => (
            h.parse::<u64>().ok()?.saturating_mul(60) + m.parse::<u64>().ok()?,
            *s,
        ),
        _ => return None,
    };
    let (secs_str, frac_str) = match sec_part.split_once('.') {
        Some((s, f)) => (s, f),
        None => (sec_part, "0"),
    };
    let secs = secs_str.parse::<u64>().ok()?;
    let frac = frac_str.trim();
    let frac_ms = if frac.is_empty() {
        0
    } else if frac.len() == 1 {
        frac.parse::<u64>().ok()? * 100
    } else if frac.len() == 2 {
        frac.parse::<u64>().ok()? * 10
    } else {
        frac[..3].parse::<u64>().ok()?
    };
    u32::try_from(mins * 60_000 + secs * 1000 + frac_ms).ok()
}

fn populate_lofty_tag(
    tag: &mut lofty::tag::Tag,
    tag_type: lofty::tag::TagType,
    t: &Track,
    cover: Option<&[u8]>,
    lyrics: Option<&str>,
) {
    use lofty::picture::{MimeType, Picture, PictureType};
    use lofty::tag::{Accessor, ItemKey};

    tag.set_title(t.title.clone());
    let artists_joined = t.artist_line();
    if !artists_joined.is_empty() {
        tag.set_artist(artists_joined);
    }
    if tag_type != lofty::tag::TagType::RiffInfo
        && let Some(a) = t.artists.first()
    {
        tag.insert_text(ItemKey::AlbumArtist, a.name.clone());
    }
    if let Some(album) = &t.album {
        tag.set_album(album.name.clone());
    }
    if let Some(n) = t.track_nr {
        tag.set_track(n as u32);
    }
    if let Some(year) = &t.year {
        let y = year.trim();
        if !y.is_empty() {
            tag.insert_text(ItemKey::Year, y.to_owned());
            if tag_type != lofty::tag::TagType::RiffInfo {
                tag.insert_text(ItemKey::RecordingDate, y.to_owned());
            }
        }
    }
    if let Some(genre) = &t.genre
        && !genre.trim().is_empty()
    {
        tag.set_genre(genre.trim().to_owned());
    }
    if tag_type != lofty::tag::TagType::RiffInfo
        && let Some(text) = lyrics.filter(|l| !l.trim().is_empty())
    {
        tag.insert_text(ItemKey::UnsyncLyrics, text.to_owned());
        if tag_type == lofty::tag::TagType::VorbisComments {
            tag.insert_text(ItemKey::Lyrics, text.to_owned());
        }
    }
    if tag_type != lofty::tag::TagType::RiffInfo
        && let Some((bytes, is_png)) = cover.and_then(normalize_cover)
    {
        let pic = Picture::unchecked(bytes)
            .pic_type(PictureType::CoverFront)
            .mime_type(if is_png {
                MimeType::Png
            } else {
                MimeType::Jpeg
            })
            .build();
        tag.set_picture(0, pic);
    }
}

fn read_id3v2_for(
    path: &Path,
    format: DownloadFormat,
) -> anyhow::Result<Option<lofty::id3::v2::Id3v2Tag>> {
    use lofty::config::ParseOptions;
    use lofty::file::AudioFile;
    let mut file = std::fs::File::open(path)?;
    Ok(match format {
        DownloadFormat::Mp3 => lofty::mpeg::MpegFile::read_from(&mut file, ParseOptions::new())?
            .id3v2()
            .cloned(),
        DownloadFormat::Wav => lofty::iff::wav::WavFile::read_from(&mut file, ParseOptions::new())?
            .id3v2()
            .cloned(),
        _ => None,
    })
}

fn apply_id3v2_lyrics(
    id3: &mut lofty::id3::v2::Id3v2Tag,
    want: Option<&str>,
    opts: lofty::config::WriteOptions,
) -> anyhow::Result<()> {
    use lofty::TextEncoding;
    use lofty::id3::v2::{
        BinaryFrame, Frame, FrameId, SyncTextContentType, SynchronizedTextFrame, TimestampFormat,
        UnsynchronizedTextFrame,
    };
    use std::borrow::Cow;

    let uslt_id = FrameId::Valid(Cow::Borrowed("USLT"));
    let sylt_id = FrameId::Valid(Cow::Borrowed("SYLT"));
    let _ = id3.remove(&uslt_id);
    let _ = id3.remove(&sylt_id);

    if let Some(text) = want.filter(|l| !l.trim().is_empty()) {
        id3.insert(Frame::UnsynchronizedText(UnsynchronizedTextFrame::new(
            TextEncoding::UTF8,
            *b"eng",
            String::new(),
            text.to_owned(),
        )));
        let sync_pairs = parse_lrc_timestamps(text);
        if !sync_pairs.is_empty() {
            let sylt = SynchronizedTextFrame::new(
                TextEncoding::UTF8,
                *b"eng",
                TimestampFormat::MS,
                SyncTextContentType::Lyrics,
                None,
                sync_pairs,
            );
            let bytes = sylt.as_bytes(opts)?;
            id3.insert(Frame::Binary(BinaryFrame::new(sylt_id, bytes)));
        }
    }
    Ok(())
}

fn write_id3v2_lyrics_for(
    path: &Path,
    format: DownloadFormat,
    want: Option<&str>,
) -> anyhow::Result<()> {
    use lofty::config::WriteOptions;
    use lofty::tag::TagExt;

    let Some(mut id3) = read_id3v2_for(path, format)? else {
        if want.is_none() {
            return Ok(());
        }
        let mut id3 = lofty::id3::v2::Id3v2Tag::default();
        let opts = WriteOptions::default();
        apply_id3v2_lyrics(&mut id3, want, opts)?;
        id3.save_to_path(path, opts)?;
        return Ok(());
    };
    let opts = WriteOptions::default();
    apply_id3v2_lyrics(&mut id3, want, opts)?;
    id3.save_to_path(path, opts)?;
    Ok(())
}

fn tag_with_lofty(
    path: &Path,
    format: DownloadFormat,
    t: &Track,
    cover: Option<&[u8]>,
    lyrics: Option<&str>,
) -> anyhow::Result<()> {
    use lofty::config::WriteOptions;
    use lofty::file::{AudioFile, TaggedFileExt};
    use lofty::tag::{Tag, TagType};

    let mut tagged = lofty::probe::Probe::open(path)?
        .set_file_type(lofty_file_type(format))
        .read()?;

    if format == DownloadFormat::Wav {
        // WAV carries both standard RIFF INFO text chunks and an `id3 ` chunk for full UTF-8,
        // album cover art, USLT unsynchronized lyrics, and SYLT synchronized lyrics.
        if tagged.tag(TagType::RiffInfo).is_none() {
            tagged.insert_tag(Tag::new(TagType::RiffInfo));
        }
        if let Some(riff) = tagged.tag_mut(TagType::RiffInfo) {
            populate_lofty_tag(riff, TagType::RiffInfo, t, None, None);
        }
        if tagged.tag(TagType::Id3v2).is_none() {
            tagged.insert_tag(Tag::new(TagType::Id3v2));
        }
        if let Some(id3) = tagged.tag_mut(TagType::Id3v2) {
            populate_lofty_tag(id3, TagType::Id3v2, t, cover, lyrics);
        }
    } else {
        let tag_type = tagged.primary_tag_type();
        if tagged.tag(tag_type).is_none() {
            tagged.insert_tag(Tag::new(tag_type));
        }
        if let Some(tag) = tagged.tag_mut(tag_type) {
            populate_lofty_tag(tag, tag_type, t, cover, lyrics);
        }
    }

    tagged.save_to_path(path, WriteOptions::default())?;

    if matches!(format, DownloadFormat::Mp3 | DownloadFormat::Wav)
        && let Some(text) = lyrics.filter(|l| !l.trim().is_empty())
    {
        write_id3v2_lyrics_for(path, format, Some(text))?;
    }
    Ok(())
}

/// Read or update only the lyrics tag of an existing downloaded file across any supported format.
pub fn update_lyrics_tag(path: &Path, want: Option<&str>) -> anyhow::Result<bool> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("m4a"))
    {
        let mut tag = mp4ameta::Tag::read_from_path(path)?;
        if tag.lyrics() == want {
            return Ok(false);
        }
        match want {
            Some(w) => tag.set_lyrics(w),
            None => tag.remove_lyrics(),
        }
        let part = path.with_extension("m4a.lyrics.part");
        let _guard = TempFileGuard::new(part.clone());
        std::fs::copy(path, &part)?;
        tag.write_to_path(&part)?;
        _guard.commit(path)?;
        return Ok(true);
    }

    use lofty::config::WriteOptions;
    use lofty::file::{AudioFile, TaggedFileExt};
    use lofty::tag::{ItemKey, Tag, TagType};

    let fmt = format_from_path(path);
    if matches!(fmt, Some(DownloadFormat::Mp3 | DownloadFormat::Wav))
        && let Some(fmt) = fmt
    {
        let current = read_embedded_lyrics(path).unwrap_or_default();
        let want_sync = want.map(parse_lrc_timestamps).unwrap_or_default();
        let want_norm = want.filter(|s| !s.trim().is_empty()).map(str::to_owned);
        if current.unsync == want_norm && current.sync == want_sync {
            return Ok(false);
        }
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("tmp");
        let part = path.with_extension(format!("{ext}.lyrics.part"));
        let _guard = TempFileGuard::new(part.clone());
        std::fs::copy(path, &part)?;
        write_id3v2_lyrics_for(&part, fmt, want_norm.as_deref())?;
        _guard.commit(path)?;
        return Ok(true);
    }

    let tagged = match fmt {
        Some(f) => lofty::probe::Probe::open(path)?
            .set_file_type(lofty_file_type(f))
            .read()?,
        None => lofty::probe::Probe::open(path)?.guess_file_type()?.read()?,
    };
    let tag_type = if fmt == Some(DownloadFormat::Wav) {
        TagType::Id3v2
    } else {
        tagged.primary_tag_type()
    };
    let current = tagged.tag(tag_type).and_then(|t| {
        t.get_string(ItemKey::Lyrics)
            .or_else(|| t.get_string(ItemKey::UnsyncLyrics))
    });
    let want_norm = want.filter(|s| !s.trim().is_empty());
    if current == want_norm {
        return Ok(false);
    }
    if tagged.tag(tag_type).is_none() && want_norm.is_none() {
        return Ok(false);
    }
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("tmp");
    let part = path.with_extension(format!("{ext}.lyrics.part"));
    let _guard = TempFileGuard::new(part.clone());
    std::fs::copy(path, &part)?;
    let mut part_tagged = match fmt {
        Some(f) => lofty::probe::Probe::open(&part)?
            .set_file_type(lofty_file_type(f))
            .read()?,
        None => lofty::probe::Probe::open(&part)?
            .guess_file_type()?
            .read()?,
    };
    if part_tagged.tag(tag_type).is_none() {
        part_tagged.insert_tag(Tag::new(tag_type));
    }
    if let Some(pt) = part_tagged.tag_mut(tag_type) {
        match want_norm {
            Some(w) => {
                pt.insert_text(ItemKey::UnsyncLyrics, w.to_owned());
                if tag_type == TagType::VorbisComments {
                    pt.insert_text(ItemKey::Lyrics, w.to_owned());
                }
            }
            None => {
                pt.remove_key(ItemKey::UnsyncLyrics);
                pt.remove_key(ItemKey::Lyrics);
            }
        }
    }
    part_tagged.save_to_path(&part, WriteOptions::default())?;
    _guard.commit(path)?;
    Ok(true)
}

/// Read embedded unsynchronized and synchronized lyrics back from any downloaded audio file.
pub fn read_embedded_lyrics(path: &Path) -> Option<EmbeddedLyrics> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("m4a"))
    {
        let tag = mp4ameta::Tag::read_from_path(path).ok()?;
        let unsync = tag.lyrics().map(str::to_owned);
        let sync = unsync
            .as_deref()
            .map(parse_lrc_timestamps)
            .unwrap_or_default();
        return (unsync.is_some() || !sync.is_empty()).then_some(EmbeddedLyrics { unsync, sync });
    }

    let fmt = format_from_path(path);
    if let Some(f @ (DownloadFormat::Mp3 | DownloadFormat::Wav)) = fmt
        && let Ok(Some(id3)) = read_id3v2_for(path, f)
    {
        use lofty::id3::v2::{Frame, SynchronizedTextFrame};
        let unsync = id3
            .unsync_text()
            .map(|u| u.content.to_string())
            .find(|s| !s.trim().is_empty());
        let mut sync = Vec::new();
        for frame in &id3 {
            if frame.id().as_str() == "SYLT"
                && let Frame::Binary(bin) = frame
                && let Ok(parsed) = SynchronizedTextFrame::parse(&bin.data, bin.flags())
            {
                sync = parsed.content;
                break;
            }
        }
        return (unsync.is_some() || !sync.is_empty()).then_some(EmbeddedLyrics { unsync, sync });
    }

    use lofty::file::TaggedFileExt;
    use lofty::tag::ItemKey;
    let tagged = lofty::probe::Probe::open(path)
        .ok()?
        .guess_file_type()
        .ok()?
        .read()
        .ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let unsync = tag
        .get_string(ItemKey::Lyrics)
        .or_else(|| tag.get_string(ItemKey::UnsyncLyrics))
        .map(str::to_owned);
    let sync = unsync
        .as_deref()
        .map(parse_lrc_timestamps)
        .unwrap_or_default();
    (unsync.is_some() || !sync.is_empty()).then_some(EmbeddedLyrics { unsync, sync })
}

/// Read cover bytes from any downloaded audio file (M4A, MP3, OPUS, FLAC, WAV).
pub fn read_cover(path: &Path) -> Option<Vec<u8>> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("m4a"))
    {
        return mp4ameta::Tag::read_from_path(path)
            .ok()
            .and_then(|t| t.artwork().map(|i| i.data.to_vec()));
    }
    use lofty::file::TaggedFileExt;
    let tagged = lofty::probe::Probe::open(path)
        .ok()?
        .guess_file_type()
        .ok()?
        .read()
        .ok()?;
    tagged
        .primary_tag()
        .and_then(|t| t.pictures().first())
        .or_else(|| tagged.tags().iter().flat_map(|t| t.pictures()).next())
        .map(|p| p.data().to_vec())
}

/// Read basic `Track` tags back from any downloaded audio file format.
pub fn read_track_tags(id: &str, path: &Path) -> Track {
    let fallback_name = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| id.to_owned());
    let link = |name: &str| Link {
        name: name.to_owned(),
        id: None,
    };

    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("m4a"))
    {
        let tag = mp4ameta::Tag::read_from_path(path).ok();
        return Track {
            id: id.to_owned(),
            title: tag
                .as_ref()
                .and_then(|t| t.title())
                .map(str::to_owned)
                .unwrap_or(fallback_name),
            artists: tag
                .as_ref()
                .map(|t| t.artists().map(link).collect())
                .unwrap_or_default(),
            album: tag.as_ref().and_then(|t| t.album()).map(link),
            track_nr: tag.as_ref().and_then(|t| t.track_number()),
            explicit: tag
                .as_ref()
                .is_some_and(|t| t.advisory_rating() == Some(mp4ameta::AdvisoryRating::Explicit)),
            year: tag.as_ref().and_then(|t| t.year()).map(str::to_owned),
            genre: tag.as_ref().and_then(|t| t.genre()).map(str::to_owned),
            ..Default::default()
        };
    }

    use lofty::file::TaggedFileExt;
    use lofty::tag::{Accessor, ItemKey, TagType};
    let Some(tagged) = lofty::probe::Probe::open(path)
        .ok()
        .and_then(|p| p.guess_file_type().ok())
        .and_then(|p| p.read().ok())
    else {
        return Track {
            id: id.to_owned(),
            title: fallback_name,
            ..Default::default()
        };
    };
    let tag = tagged
        .tag(TagType::Id3v2)
        .or_else(|| tagged.primary_tag())
        .or_else(|| tagged.first_tag());
    let title = tag
        .and_then(|t| t.title().as_deref().map(str::to_owned))
        .unwrap_or(fallback_name);
    let artists = tag
        .and_then(|t| t.artist().as_deref().map(|a| vec![link(a)]))
        .unwrap_or_default();
    let album = tag.and_then(|t| t.album().as_deref().map(link));
    let track_nr = tag.and_then(|t| t.track().and_then(|n| u16::try_from(n).ok()));
    let year = tag.and_then(|t| {
        t.get_string(ItemKey::Year)
            .or_else(|| t.get_string(ItemKey::RecordingDate))
            .map(str::to_owned)
            .or_else(|| t.date().map(|d| d.year.to_string()))
    });
    let genre = tag.and_then(|t| t.genre().as_deref().map(str::to_owned));

    Track {
        id: id.to_owned(),
        title,
        artists,
        album,
        track_nr,
        year,
        genre,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::Source;

    fn sample_pcm(secs: f32) -> PcmAudio {
        let rate = 44_100u32;
        let frames = (rate as f32 * secs) as usize;
        let mut samples = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let t = i as f32 / rate as f32;
            let val = (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.35;
            samples.push(val);
            samples.push(val * 0.8);
        }
        PcmAudio {
            samples,
            channels: 2,
            sample_rate: rate,
        }
    }

    fn wav_bytes(secs: f32) -> Vec<u8> {
        let pcm = sample_pcm(secs);
        let dir = tempfile_dir("wav-src");
        let p = dir.join("src.wav");
        let cancel = AtomicBool::new(false);
        encode_wav(&pcm, &p, &cancel, &mut |_| {}).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        bytes
    }

    fn tiny_png() -> Vec<u8> {
        let img = image::RgbImage::from_pixel(4, 4, image::Rgb([255, 92, 124]));
        let mut cur = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut cur, image::ImageFormat::Png)
            .unwrap();
        cur.into_inner()
    }

    fn sample_track() -> Track {
        Track {
            id: "test_track_1".into(),
            title: "Midnight Resonance".into(),
            artists: vec![Link {
                name: "Tiya Artist".into(),
                id: None,
            }],
            album: Some(Link {
                name: "Neon Nights".into(),
                id: None,
            }),
            duration: Some(180),
            track_nr: Some(3),
            year: Some("2026".into()),
            genre: Some("Synthwave".into()),
            ..Default::default()
        }
    }

    fn tempfile_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "tiyamusic-convert-test-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn valid_extensions_and_quality_validation() {
        assert_eq!(DownloadFormat::M4a.extension(), "m4a");
        assert_eq!(DownloadFormat::Mp3.extension(), "mp3");
        assert_eq!(DownloadFormat::Opus.extension(), "opus");
        assert_eq!(DownloadFormat::Flac.extension(), "flac");
        assert_eq!(DownloadFormat::Wav.extension(), "wav");

        assert!(DownloadFormat::Mp3.supports_quality(DownloadQuality::Kbps320));
        assert!(!DownloadFormat::Opus.supports_quality(DownloadQuality::Kbps320));
        assert!(!DownloadFormat::Flac.supports_quality(DownloadQuality::Kbps128));
        assert!(!DownloadFormat::Wav.supports_quality(DownloadQuality::Kbps192));

        let bad = DownloadSpec {
            format: DownloadFormat::Flac,
            quality: DownloadQuality::Kbps128,
        };
        assert!(bad.validate().is_err());

        let normalized = DownloadSpec::new(DownloadFormat::Flac, DownloadQuality::Kbps128);
        assert_eq!(normalized.quality, DownloadQuality::BestAvailable);
        assert!(normalized.validate().is_ok());
    }

    #[test]
    fn converts_tags_and_plays_all_encoded_formats() {
        let dir = tempfile_dir("all-formats");
        let src_wav = wav_bytes(0.4);
        let track = sample_track();
        let cover = tiny_png();
        let lyrics = "[00:00.50]Hello TiyaMusic\n";
        let cancel = AtomicBool::new(false);

        for (spec, magic) in [
            (
                DownloadSpec::new(DownloadFormat::Mp3, DownloadQuality::Kbps192),
                &b"ID3"[..],
            ),
            (
                DownloadSpec::new(DownloadFormat::Opus, DownloadQuality::Kbps128),
                &b"OggS"[..],
            ),
            (
                DownloadSpec::new(DownloadFormat::Flac, DownloadQuality::BestAvailable),
                &b"fLaC"[..],
            ),
            (
                DownloadSpec::new(DownloadFormat::Wav, DownloadQuality::BestAvailable),
                &b"RIFF"[..],
            ),
        ] {
            let out = dir.join(format!("out.{}", spec.format.extension()));
            let part = out.with_extension(format!("{}.part", spec.format.extension()));
            let guard = TempFileGuard::new(part.clone());
            convert_and_tag(
                &src_wav,
                400,
                spec,
                ConversionBackend::Builtin,
                None,
                None,
                &part,
                &track,
                Some(&cover),
                Some(lyrics),
                &cancel,
                &mut |_, _| {},
            )
            .unwrap();
            guard.commit(&out).unwrap();
            assert!(
                !part.exists(),
                "temporary file should be removed after commit"
            );

            let bytes = std::fs::read(&out).unwrap();
            assert!(
                bytes.starts_with(magic),
                "{} file did not start with expected magic",
                spec.format.label()
            );

            // Playback verification through Shared::from_bytes + stream::decoder
            let shared = crate::stream::Shared::from_bytes(bytes, 400, None);
            let mut dec = crate::stream::decoder(shared, true)
                .unwrap_or_else(|e| panic!("decoder {} failed: {e:#}", spec.format.label()));
            assert!(dec.sample_rate().get() > 0);
            assert!(dec.channels().get() >= 1);
            let decoded_samples: usize = (&mut dec).take(2048).count();
            assert!(
                decoded_samples > 0,
                "{} produced zero playback samples",
                spec.format.label()
            );

            // Metadata & cover art round-trip verification
            let parsed = read_track_tags(&track.id, &out);
            assert_eq!(parsed.title, "Midnight Resonance");
            assert_eq!(parsed.artist_line(), "Tiya Artist");
            assert_eq!(
                parsed.album.as_ref().map(|a| a.name.as_str()),
                Some("Neon Nights")
            );
            assert_eq!(parsed.track_nr, Some(3));
            assert_eq!(parsed.year.as_deref(), Some("2026"));
            assert_eq!(parsed.genre.as_deref(), Some("Synthwave"));
            assert!(
                read_cover(&out).is_some(),
                "{} should preserve cover art",
                spec.format.label()
            );

            // Embedded lyrics & synchronized timestamp verification
            let embedded = read_embedded_lyrics(&out)
                .unwrap_or_else(|| panic!("{} should have embedded lyrics", spec.format.label()));
            assert!(
                embedded
                    .unsync
                    .as_deref()
                    .is_some_and(|s| s.contains("Hello TiyaMusic")),
                "{} unsync lyrics missing",
                spec.format.label()
            );
            assert_eq!(
                embedded.sync,
                vec![(500, "Hello TiyaMusic".to_owned())],
                "{} synchronized lyrics timestamps mismatch",
                spec.format.label()
            );
            assert!(update_lyrics_tag(&out, None).unwrap());
            assert_eq!(read_embedded_lyrics(&out), None);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellation_cleans_up_temp_files() {
        let dir = tempfile_dir("cancel");
        let src_wav = wav_bytes(0.4);
        let track = sample_track();
        let part = dir.join("song.mp3.part");
        let final_out = dir.join("song.mp3");
        let cancel = AtomicBool::new(true);

        {
            let _guard = TempFileGuard::new(part.clone());
            let res = convert_and_tag(
                &src_wav,
                400,
                DownloadSpec::new(DownloadFormat::Mp3, DownloadQuality::Kbps320),
                ConversionBackend::Builtin,
                None,
                None,
                &part,
                &track,
                None,
                None,
                &cancel,
                &mut |_, _| {},
            );
            assert!(res.is_err());
        }
        assert!(
            !part.exists(),
            "part file must be cleaned up on cancellation"
        );
        assert!(
            !final_out.exists(),
            "final file must not exist on cancellation"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_ffmpeg_and_bad_input_fail_explicitly() {
        let bogus_ffmpeg = Path::new("Z:\\definitely-does-not-exist-tiyamusic\\ffmpeg.exe");
        assert!(probe_ffmpeg(Some(bogus_ffmpeg), None).is_err());

        let dir = tempfile_dir("errors");
        let part = dir.join("bad.mp3.part");
        let _guard = TempFileGuard::new(part.clone());
        let cancel = AtomicBool::new(false);
        let res = convert_and_tag(
            b"not-valid-audio-data",
            1000,
            DownloadSpec::new(DownloadFormat::Mp3, DownloadQuality::Kbps128),
            ConversionBackend::Builtin,
            None,
            None,
            &part,
            &sample_track(),
            None,
            None,
            &cancel,
            &mut |_, _| {},
        );
        assert!(res.is_err());
        drop(_guard);
        assert!(!part.exists());

        assert_eq!(
            parse_ffmpeg_version("ffmpeg version 6.1.1-essentials_build"),
            Some((6, 1))
        );
        assert_eq!(
            parse_ffmpeg_version("ffmpeg version n4.4.4 Copyright"),
            Some((4, 4))
        );
        assert_eq!(parse_ffmpeg_version("unexpected banner"), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn m4a_passthrough_tags_and_size_estimates() {
        let dir = tempfile_dir("m4a-pass");
        let mut mvhd = [&b"\0\0\0\x6cmvhd"[..], &[0; 100]].concat();
        mvhd[20..24].copy_from_slice(&1000u32.to_be_bytes());
        let dash_m4a = [
            &b"\0\0\0\x14ftypdash\0\0\0\0dash"[..],
            b"\0\0\0\x74moov",
            &mvhd,
            b"\0\0\0\x08mdat",
        ]
        .concat();

        let track = sample_track();
        let cover = tiny_png();
        let part = dir.join("song.m4a.part");
        let out = dir.join("song.m4a");
        let cancel = AtomicBool::new(false);
        let guard = TempFileGuard::new(part.clone());
        convert_and_tag(
            &dash_m4a,
            180_000,
            DownloadSpec::default(),
            ConversionBackend::Builtin,
            None,
            None,
            &part,
            &track,
            Some(&cover),
            Some("Test lyrics line"),
            &cancel,
            &mut |_, _| {},
        )
        .unwrap();
        guard.commit(&out).unwrap();

        let written = std::fs::read(&out).unwrap();
        assert_eq!(&written[4..12], b"ftypM4A ");
        let parsed = read_track_tags(&track.id, &out);
        assert_eq!(parsed.title, "Midnight Resonance");
        assert_eq!(parsed.artist_line(), "Tiya Artist");
        assert_eq!(parsed.year.as_deref(), Some("2026"));
        assert!(read_cover(&out).is_some());
        let emb = read_embedded_lyrics(&out).unwrap();
        assert_eq!(emb.unsync.as_deref(), Some("Test lyrics line"));

        // Size estimation sanity across formats (3 min track)
        let m4a_est = estimate_bytes(Some(180), DownloadSpec::default(), Some(3_000_000)).unwrap();
        let mp3_est = estimate_bytes(
            Some(180),
            DownloadSpec::new(DownloadFormat::Mp3, DownloadQuality::Kbps320),
            None,
        )
        .unwrap();
        let wav_est = estimate_bytes(
            Some(180),
            DownloadSpec::new(DownloadFormat::Wav, DownloadQuality::BestAvailable),
            None,
        )
        .unwrap();
        assert_eq!(m4a_est, 3_000_000);
        assert!(mp3_est > m4a_est && wav_est > mp3_est);
        assert!(DownloadFormat::Flac.is_lossless_container());
        assert!(DownloadFormat::Wav.is_lossless_container());
        assert!(!DownloadFormat::Mp3.is_lossless_container());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
