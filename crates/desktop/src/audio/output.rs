//! Hands the mixer to the sound card. Everything here runs on a thread of its own, so a slow,
//! missing or unplugged device costs the game nothing but its sound.
use super::{
    cue::Cue,
    mixer::{Bank, Command, Mixer},
};
use cpal::{
    ErrorKind, FromSample, SampleFormat, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::{Duration, Instant},
};

/// Seconds between attempts to find a device. After the last one the game stays silent until the
/// player changes a sound setting.
const RETRY: [u64; 4] = [2, 10, 30, 120];

/// The way to the sound thread. Dropping it ends the thread.
pub struct Output(Sender<Command>);
impl Output {
    pub fn start() -> Option<Self> {
        let (sender, receiver) = channel();
        std::thread::Builder::new()
            .name("sound".into())
            .spawn(move || run(&receiver))
            .ok()?;
        Some(Self(sender))
    }
    pub fn send(&self, command: Command) {
        // The thread may be gone; then the game is simply silent.
        let _ = self.0.send(command);
    }
}
type Shared = Arc<Mutex<Mixer>>;
fn hold(mixer: &Mutex<Mixer>) -> MutexGuard<'_, Mixer> {
    mixer.lock().unwrap_or_else(PoisonError::into_inner)
}
struct Open {
    /// Sound stops when this is dropped.
    _stream: cpal::Stream,
    mixer: Shared,
    lost: Arc<AtomicBool>,
}
fn run(orders: &Receiver<Command>) {
    let bank = Arc::new(Bank::load(&Cue::ALL));
    let (mut levels, mut bed) = (None, None);
    let mut open: Option<Open> = None;
    let mut failures = 0;
    let mut next = Some(Instant::now());
    loop {
        if open
            .as_ref()
            .is_some_and(|o| o.lost.load(Ordering::Relaxed))
        {
            open = None;
            next = Some(Instant::now() + Duration::from_secs(RETRY[0]));
        }
        if open.is_none() && next.is_some_and(|t| t <= Instant::now()) {
            open = connect(&bank);
            if let Some(o) = &open {
                failures = 0;
                let mut mixer = hold(&o.mixer);
                [levels, bed]
                    .into_iter()
                    .flatten()
                    .for_each(|c| mixer.apply(c));
            } else {
                next = RETRY
                    .get(failures)
                    .map(|wait| Instant::now() + Duration::from_secs(*wait));
                failures += 1;
            }
        }
        match orders.recv_timeout(Duration::from_secs(1)) {
            Ok(command) => {
                match command {
                    Command::Levels(_) => {
                        levels = Some(command);
                        if open.is_none() && next.is_none() {
                            (failures, next) = (0, Some(Instant::now()));
                        }
                    }
                    Command::Bed(_) => bed = Some(command),
                    Command::Play(_) => {}
                }
                if let Some(o) = &open {
                    hold(&o.mixer).apply(command);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
/// ALSA writes to the terminal when it finds nothing to open, so look before asking.
#[cfg(target_os = "linux")]
fn worth_trying() -> bool {
    use std::path::Path;
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
    let card = std::fs::read_dir("/dev/snd").is_ok_and(|mut files| {
        files.any(|f| f.is_ok_and(|f| f.file_name().to_string_lossy().starts_with("pcm")))
    });
    card || std::env::var_os("PULSE_SERVER").is_some()
        || runtime.is_some_and(|dir| {
            ["pulse/native", "pipewire-0"]
                .iter()
                .any(|socket| dir.join(Path::new(socket)).exists())
        })
}
#[cfg(not(target_os = "linux"))]
fn worth_trying() -> bool {
    true
}
fn connect(bank: &Arc<Bank>) -> Option<Open> {
    if !worth_trying() {
        return None;
    }
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    let mixer = Arc::new(Mutex::new(Mixer::new(bank.clone(), config.sample_rate())));
    let lost = Arc::new(AtomicBool::new(false));
    let format = config.sample_format();
    let to = (&device, config.into(), mixer.clone(), lost.clone());
    let stream = match format {
        SampleFormat::I8 => stream::<i8>(to),
        SampleFormat::I16 => stream::<i16>(to),
        SampleFormat::I24 => stream::<cpal::I24>(to),
        SampleFormat::I32 => stream::<i32>(to),
        SampleFormat::U8 => stream::<u8>(to),
        SampleFormat::U16 => stream::<u16>(to),
        SampleFormat::U32 => stream::<u32>(to),
        SampleFormat::F32 => stream::<f32>(to),
        SampleFormat::F64 => stream::<f64>(to),
        _ => None,
    }?;
    stream.play().ok()?;
    Some(Open {
        _stream: stream,
        mixer,
        lost,
    })
}
fn stream<T: SizedSample + FromSample<f32>>(
    (device, config, mixer, lost): (&cpal::Device, cpal::StreamConfig, Shared, Arc<AtomicBool>),
) -> Option<cpal::Stream> {
    let channels = usize::from(config.channels).max(1);
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                let mut mixer = hold(&mixer);
                for out in data.chunks_mut(channels) {
                    spread(mixer.frame(), out);
                }
            },
            move |error: cpal::Error| {
                // A late buffer or a new default device sorts itself out.
                if !matches!(
                    error.kind(),
                    ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
                ) {
                    lost.store(true, Ordering::Relaxed);
                }
            },
            None,
        )
        .ok()
}
/// Left and right to the first two speakers, both to a single one, nothing to the rest.
pub fn spread<T: SizedSample + FromSample<f32>>(frame: [f32; 2], out: &mut [T]) {
    let single = out.len() == 1;
    for (i, sample) in out.iter_mut().enumerate() {
        *sample = T::from_sample(match i {
            0 if single => 0.5 * (frame[0] + frame[1]),
            0 | 1 => frame[i],
            _ => 0.0,
        });
    }
}
