use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::tts::path::tts_assets_dir;

pub mod path;

/// Available Piper voice models.
/// Download from: https://rhasspy.github.io/piper-samples/
#[derive(Debug, Clone)]
pub enum Voice {
    /// High quality male voice (recommended) — en_US-ryan-high
    RyanHigh
}

impl Voice {
    /// Returns the expected model filename for this voice.
    pub fn model_filename(&self) -> &str {
        match self {
            Voice::RyanHigh => "ryan-high.onnx",
        }
    }

    fn model_path(&self, voices_dir: &Path) -> PathBuf {
        match self {
            _ => voices_dir.join(self.model_filename()),
        }
    }
}

/// Output destination for the generated audio.
#[derive(Debug, Clone)]
pub enum AudioOutput {
    /// Save to a .wav file at the given path.
    File(PathBuf),
    /// Stream audio to stdout (pipe to a player).
    Stdout,
}

/// Controls how speech is synthesized.
#[derive(Debug, Clone)]
pub struct SpeakOptions {
    /// Voice model to use.
    pub voice: Voice,

    /// Speaking rate multiplier. 1.0 is normal, 0.5 is half speed, 2.0 is double speed.
    /// Piper's `--length_scale` is the inverse of speed: length_scale = 1.0 / speed.
    pub speed: f32,

    /// Pitch scale. 1.0 is normal. Higher = higher pitch.
    pub pitch: f32,

    /// Volume scale (amplitude). 1.0 is normal.
    pub volume: f32,

    /// Where to write the output audio.
    pub output: AudioOutput,

    /// Directory containing voice model (.onnx) files.
    /// Defaults to "./voices" relative to the current directory.
    pub voices_dir: PathBuf,

    /// Path to the piper binary.
    /// Defaults to "./piper" (or "./piper.exe" on Windows).
    pub piper_binary: PathBuf,
}

impl Default for SpeakOptions {
    fn default() -> Self {
        let assets = tts_assets_dir();
        Self {
            voice: Voice::RyanHigh,
            speed: 1.0,
            pitch: 1.0,
            volume: 1.0,
            output: AudioOutput::File(PathBuf::from("./audios/output.wav")),
            voices_dir: assets,
            piper_binary: if cfg!(windows) {
                PathBuf::from("./piper.exe")
            } else {
                PathBuf::from("./piper")
            },
        }
    }
}

/// Error type for TTS operations.
#[derive(Debug)]
pub enum TtsError {
    /// The piper binary could not be found or executed.
    PiperNotFound(std::io::Error),
    /// The voice model file does not exist.
    ModelNotFound(PathBuf),
    /// Piper exited with a non-zero status code.
    PiperFailed { code: Option<i32>, stderr: String },
    /// Failed to write text to piper's stdin.
    StdinError(std::io::Error),
}

impl std::fmt::Display for TtsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TtsError::PiperNotFound(e) => write!(f, "Piper binary not found: {e}"),
            TtsError::ModelNotFound(p) => write!(f, "Voice model not found: {}", p.display()),
            TtsError::PiperFailed { code, stderr } => {
                write!(f, "Piper exited with code {code:?}: {stderr}")
            }
            TtsError::StdinError(e) => write!(f, "Failed to write to piper stdin: {e}"),
        }
    }
}

impl std::error::Error for TtsError {}

/// Convert text to speech using a local Piper binary.
///
/// # Example
/// ```rust
/// let options = SpeakOptions {
///     voice: Voice::RyanHigh,
///     speed: 1.1,
///     output: AudioOutput::File("speech.wav".into()),
///     ..Default::default()
/// };
/// speak("Hello, world!", &options)?;
/// ```
pub fn speak(text: &str, options: &SpeakOptions) -> Result<(), TtsError> {
    let model_path = options.voice.model_path(&options.voices_dir);

    // Validate model exists
    if !model_path.exists() {
        return Err(TtsError::ModelNotFound(model_path));
    }

    // Auto-fix permissions on Unix
    #[cfg(unix)]
    let _ = ensure_executable(&options.piper_binary);

    // Piper uses length_scale (inverse of speed): higher = slower
    let length_scale = 1.0 / options.speed.max(0.1);

    let mut args = vec![
        "--model".to_string(),
        model_path.to_string_lossy().to_string(),
        "--length_scale".to_string(),
        format!("{:.2}", length_scale),
        "--noise_scale".to_string(),
        "0.667".to_string(), // default noise (affects naturalness)
        "--noise_w".to_string(),
        "0.8".to_string(), // default noise width
        "--sentence_silence".to_string(),
        "0.2".to_string(), // pause between sentences in seconds
    ];

    // Pitch scale (piper calls this --pitch_scale in some builds)
    if (options.pitch - 1.0).abs() > f32::EPSILON {
        args.push("--pitch_scale".to_string());
        args.push(format!("{:.2}", options.pitch));
    }

    // Volume (piper calls this --volume_scale in some builds)
    if (options.volume - 1.0).abs() > f32::EPSILON {
        args.push("--volume_scale".to_string());
        args.push(format!("{:.2}", options.volume));
    }

    match &options.output {
        AudioOutput::File(path) => {
            args.push("--output_file".to_string());
            args.push(path.to_string_lossy().to_string());
        }
        AudioOutput::Stdout => {
            args.push("--output_raw".to_string());
        }
    }

    let mut child = Command::new(&options.piper_binary)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(TtsError::PiperNotFound)?;

    // Write text to stdin
    if let Some(stdin) = child.stdin.as_mut() {
        stdin
            .write_all(text.as_bytes())
            .map_err(TtsError::StdinError)?;
    }

    let output = child.wait_with_output().map_err(TtsError::PiperNotFound)?;

    if !output.status.success() {
        return Err(TtsError::PiperFailed {
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }

    Ok(())
}

/// Convenience function — speak with all defaults (ryan-high voice, normal speed, saves to output.wav).
pub fn speak_default(text: &str) -> Result<(), TtsError> {
    speak(text, &SpeakOptions::default())
}

#[cfg(unix)]
fn ensure_executable(path: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(path)?.permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms)
}

/// Builder for constructing SpeakOptions more ergonomically.
///
/// # Example
/// ```rust
/// let options = SpeakOptionsBuilder::new()
///     .voice(Voice::LessacHigh)
///     .speed(1.2)
///     .output_file("my_audio.wav")
///     .build();
///
/// speak("Text to convert", &options)?;
/// ```
pub struct SpeakOptionsBuilder {
    inner: SpeakOptions,
}

impl SpeakOptionsBuilder {
    pub fn new() -> Self {
        Self {
            inner: SpeakOptions::default(),
        }
    }

    pub fn voice(mut self, voice: Voice) -> Self {
        self.inner.voice = voice;
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.inner.speed = speed;
        self
    }

    pub fn pitch(mut self, pitch: f32) -> Self {
        self.inner.pitch = pitch;
        self
    }

    pub fn volume(mut self, volume: f32) -> Self {
        self.inner.volume = volume;
        self
    }

    pub fn output_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.inner.output = AudioOutput::File(path.into());
        self
    }

    pub fn output_stdout(mut self) -> Self {
        self.inner.output = AudioOutput::Stdout;
        self
    }

    pub fn voices_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.inner.voices_dir = dir.into();
        self
    }

    pub fn piper_binary(mut self, path: impl Into<PathBuf>) -> Self {
        self.inner.piper_binary = path.into();
        self
    }

    pub fn build(self) -> SpeakOptions {
        self.inner
    }
}

impl Default for SpeakOptionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
