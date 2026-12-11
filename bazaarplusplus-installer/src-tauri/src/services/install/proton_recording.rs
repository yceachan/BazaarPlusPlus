use std::fs::{self, OpenOptions};
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const ENDPOINT: &str = "BepInEx/tools/replay-encoder.endpoint";
const RECORD: &str = "--proton-replay-host";
const WIDTH: usize = 1920;
const HEIGHT: usize = 1080;
const FRAME_BYTES: usize = WIDTH * HEIGHT * 3 / 2;
// Leave up to 400 ms for FFmpeg to open the hardware encoder without blocking the Proton readback worker.
const ENCODER_QUEUE_DEPTH: usize = 24;
const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
const READINESS_TIMEOUT: Duration = Duration::from_millis(250);

pub(crate) fn start_host(game: &Path) -> io::Result<()> {
    let endpoint = game.join(ENDPOINT);
    if endpoint_ready(&endpoint) {
        return Ok(());
    }

    Command::new(std::env::current_exe()?)
        .arg(RECORD)
        .arg(game)
        .stdin(Stdio::null())
        .spawn()?;
    Ok(())
}

fn endpoint_ready(endpoint: &Path) -> bool {
    let probe = || -> io::Result<bool> {
        let config = fs::read_to_string(endpoint)?;
        let (port, token) = config.trim().split_once('\t').ok_or_else(invalid_request)?;
        let address = SocketAddr::from((
            Ipv4Addr::LOCALHOST,
            port.parse::<u16>().map_err(|_| invalid_request())?,
        ));
        let mut stream = TcpStream::connect_timeout(&address, READINESS_TIMEOUT)?;
        stream.set_read_timeout(Some(READINESS_TIMEOUT))?;
        writeln!(stream, "{token}\tprobe")?;
        let mut reply = String::new();
        BufReader::new(stream).read_line(&mut reply)?;
        Ok(reply.trim() == "ready")
    };
    matches!(probe(), Ok(true))
}

pub fn run_if_requested(mut args: impl Iterator<Item = std::ffi::OsString>) -> Option<i32> {
    if args.next()?.as_os_str() != RECORD {
        return None;
    }

    let result = args
        .next()
        .map(PathBuf::from)
        .ok_or_else(invalid_request)
        .and_then(|game| serve(&game));
    Some(match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("Proton replay recording host: {error}");
            1
        }
    })
}

fn serve(game: &Path) -> io::Result<()> {
    if endpoint_ready(&game.join(ENDPOINT)) {
        return Ok(());
    }
    let endpoint = game.join(ENDPOINT);
    fs::create_dir_all(endpoint.parent().ok_or_else(invalid_request)?)?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(endpoint.with_extension("lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => return Ok(()),
        Err(fs::TryLockError::Error(error)) => return Err(error),
    }
    let root = crate::services::paths::combat_replay_videos_dir(game).canonicalize()?;
    encoder()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let mut secret = [0u8; 24];
    fs::File::open("/dev/urandom")?.read_exact(&mut secret)?;
    let token: String = secret.iter().map(|byte| format!("{byte:02x}")).collect();
    let temporary = endpoint.with_extension(format!("tmp.{}", std::process::id()));
    let output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&temporary)?;
    writeln!(&output, "{}\t{token}", listener.local_addr()?.port())?;
    fs::rename(&temporary, &endpoint)?;

    let active = Mutex::new(());
    std::thread::scope(|scope| -> io::Result<()> {
        for incoming in listener.incoming() {
            let mut stream = incoming?;
            let (root, token, active) = (&root, &token, &active);
            scope.spawn(move || {
                if let Err(error) = handle(&mut stream, root, token, active) {
                    let message = error.to_string().replace(['\r', '\n'], " ");
                    let _ = writeln!(stream, "error\t{message}");
                }
            });
        }
        Ok(())
    })
}

#[derive(Debug)]
enum EncoderKind {
    Nvenc,
    Vaapi(PathBuf),
}

static ENCODER: OnceLock<EncoderKind> = OnceLock::new();

fn encoder() -> io::Result<&'static EncoderKind> {
    if let Some(encoder) = ENCODER.get() {
        return Ok(encoder);
    }
    let detected = detect_encoder()?;
    Ok(ENCODER.get_or_init(|| detected))
}

fn detect_encoder() -> io::Result<EncoderKind> {
    let nvenc = probe_encoder(&["-c:v", "h264_nvenc"]).err();
    if nvenc.is_none() {
        return Ok(EncoderKind::Nvenc);
    }
    let mut vaapi = Vec::new();
    for device in vaapi_devices() {
        let path = device.to_string_lossy().into_owned();
        match probe_encoder(&[
            "-vaapi_device",
            &path,
            "-vf",
            "format=nv12,hwupload",
            "-c:v",
            "h264_vaapi",
        ]) {
            Ok(()) => return Ok(EncoderKind::Vaapi(device)),
            Err(error) => vaapi.push(format!("{path}: {error}")),
        }
    }
    Err(io::Error::other(format!(
        "No usable FFmpeg hardware encoder: NVENC failed ({}); VAAPI failed ({})",
        nvenc.expect("NVENC probe failed"),
        if vaapi.is_empty() {
            "no /dev/dri render device".to_string()
        } else {
            vaapi.join(", ")
        }
    )))
}

fn vaapi_devices() -> Vec<PathBuf> {
    if let Some(device) = std::env::var_os("BPP_VAAPI_DEVICE") {
        return vec![PathBuf::from(device)];
    }
    let mut devices: Vec<PathBuf> = fs::read_dir("/dev/dri")
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("renderD"))
                })
                .collect()
        })
        .unwrap_or_default();
    devices.sort();
    devices
}

fn probe_encoder(args: &[&str]) -> io::Result<()> {
    let mut encoder = Encoder(
        ffmpeg()
            .args([
                "-f",
                "lavfi",
                "-i",
                "color=size=1920x1080:rate=60",
                "-frames:v",
                "1",
            ])
            .args(args)
            .args(["-f", "null", "-"])
            .spawn()?,
    );
    let result = encoder.wait(Duration::from_secs(5))?;
    if result.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "FFmpeg probe exited with {result}"
        )))
    }
}

fn ffmpeg() -> Command {
    let mut command = Command::new("ffmpeg");
    command.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-n"]);
    command.stdout(Stdio::null());
    command
}

fn handle(stream: &mut TcpStream, root: &Path, token: &str, active: &Mutex<()>) -> io::Result<()> {
    stream.set_read_timeout(Some(FRAME_TIMEOUT))?;
    stream.set_write_timeout(Some(FRAME_TIMEOUT))?;
    let mut reader = BufReader::with_capacity(256 * 1024, stream.try_clone()?);
    let mut header = String::new();
    (&mut reader).take(1024).read_line(&mut header)?;
    if !header.ends_with('\n') {
        return Err(invalid_request());
    }
    let mut fields = header.trim_end_matches(['\r', '\n']).split('\t');
    if fields.next() != Some(token) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unknown recording session token",
        ));
    }
    let command = fields.next().ok_or_else(invalid_request)?;
    if command == "probe" {
        return writeln!(stream, "ready");
    }

    let _recording = active
        .try_lock()
        .map_err(|_| io::Error::other("A replay recording is active"))?;
    match command {
        "record" => {
            let path = output_path(root, fields.next().ok_or_else(invalid_request)?, "mp4")?;
            let bitrate = fields
                .next()
                .ok_or_else(invalid_request)?
                .parse::<u32>()
                .map_err(|_| invalid_request())?;
            if !(1..=100_000).contains(&bitrate) {
                return Err(invalid_request());
            }
            if path.try_exists()? {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Recording file already exists",
                ));
            }
            match record(&mut reader, stream, &path, bitrate) {
                Ok(frames) => writeln!(stream, "done\t{frames}"),
                Err(error) => {
                    if let Err(cleanup) = fs::remove_file(&path) {
                        if cleanup.kind() != io::ErrorKind::NotFound {
                            eprintln!("Could not remove aborted replay recording: {cleanup}");
                        }
                    }
                    Err(error)
                }
            }
        }
        "mux" => {
            let video = output_path(root, fields.next().ok_or_else(invalid_request)?, "mp4")?;
            let audio = output_path(root, fields.next().ok_or_else(invalid_request)?, "wav")?;
            let output = output_path(root, fields.next().ok_or_else(invalid_request)?, "mp4")?;
            let mut encoder = Encoder(
                ffmpeg()
                    .arg("-i")
                    .arg(video)
                    .arg("-i")
                    .arg(audio)
                    .args([
                        "-map",
                        "0:v:0",
                        "-map",
                        "1:a:0",
                        "-c:v",
                        "copy",
                        "-c:a",
                        "aac",
                        "-b:a",
                        "192k",
                        "-af",
                        "apad",
                        "-shortest",
                        "-movflags",
                        "+faststart",
                    ])
                    .arg(output)
                    .spawn()?,
            );
            let status = encoder.wait(Duration::from_secs(50))?;
            if !status.success() {
                return Err(io::Error::other(format!(
                    "FFmpeg audio mux failed ({status})"
                )));
            }
            writeln!(stream, "done")
        }
        _ => Err(invalid_request()),
    }
}

fn output_path(root: &Path, relative: &str, extension: &str) -> io::Result<PathBuf> {
    let (date, file) = relative.split_once('/').ok_or_else(invalid_request)?;
    let valid_date = date.len() == 10
        && date.bytes().enumerate().all(|(index, byte)| {
            if index == 4 || index == 7 {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        });
    if !valid_date
        || file.is_empty()
        || file.contains(['/', '\\', ':'])
        || Path::new(file).extension().and_then(|value| value.to_str()) != Some(extension)
    {
        return Err(invalid_request());
    }
    let parent = root.join(date);
    fs::create_dir_all(&parent)?;
    if parent.canonicalize()? != parent {
        return Err(invalid_request());
    }
    let path = parent.join(file);
    if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_symlink()) {
        return Err(invalid_request());
    }
    Ok(path)
}

fn invalid_request() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid Proton replay recording request",
    )
}

struct Encoder(Child);

impl Encoder {
    fn wait(&mut self, timeout: Duration) -> io::Result<std::process::ExitStatus> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.0.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "FFmpeg did not exit in time",
                ));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn record(
    reader: &mut impl io::Read,
    stream: &mut TcpStream,
    path: &Path,
    bitrate: u32,
) -> io::Result<u64> {
    let selected = encoder()?;
    let mut command = ffmpeg();
    if let EncoderKind::Vaapi(device) = selected {
        command.arg("-vaapi_device").arg(device);
    }
    command.args([
        "-f",
        "rawvideo",
        "-pixel_format",
        "nv12",
        "-video_size",
        "1920x1080",
        "-framerate",
        "60",
        "-i",
        "pipe:0",
        "-an",
    ]);
    match selected {
        EncoderKind::Nvenc => {
            command.args([
                "-c:v",
                "h264_nvenc",
                "-preset",
                "p3",
                "-colorspace",
                "bt709",
                "-color_primaries",
                "bt709",
                "-color_trc",
                "bt709",
                "-color_range",
                "tv",
            ]);
        }
        EncoderKind::Vaapi(_) => {
            // FFmpeg inserts a colour conversion for explicit colour tags that cannot
            // consume VAAPI surfaces, so the VAAPI path only tags the range.
            command.args([
                "-vf",
                "format=nv12,hwupload",
                "-c:v",
                "h264_vaapi",
                "-color_range",
                "tv",
            ]);
        }
    }
    command
        .args(["-movflags", "+faststart", "-b:v"])
        .arg(format!("{bitrate}k"))
        .arg(path)
        .stdin(Stdio::piped());
    let mut encoder = Encoder(command.spawn()?);
    let mut input = encoder.0.stdin.take().ok_or_else(invalid_request)?;
    writeln!(stream, "ready")?;
    let (frames, queued) = mpsc::sync_channel::<(Vec<u8>, u64)>(ENCODER_QUEUE_DEPTH);
    let (recycle, buffers) = mpsc::sync_channel(ENCODER_QUEUE_DEPTH + 2);
    let next = std::thread::scope(|scope| {
        let writer = scope.spawn(move || -> io::Result<()> {
            for (frame, copies) in queued {
                for _ in 0..copies {
                    input.write_all(&frame)?;
                }
                let _ = recycle.try_send(frame);
            }
            Ok(())
        });
        let result = (|| -> io::Result<u64> {
            let mut frame_index = [0u8; 8];
            let mut frame_count = [0u8; 4];
            let mut next = 0;
            loop {
                reader.read_exact(&mut frame_index)?;
                reader.read_exact(&mut frame_count)?;
                let first = u64::from_le_bytes(frame_index);
                let count = u32::from_le_bytes(frame_count);
                if first == u64::MAX && count == 0 {
                    return Ok(next);
                }
                if first < next || first - next > 600 || !(1..=600).contains(&count) {
                    return Err(invalid_request());
                }
                let mut frame = buffers
                    .try_recv()
                    .unwrap_or_else(|_| vec![0u8; FRAME_BYTES]);
                reader.read_exact(&mut frame)?;
                let end = first + u64::from(count);
                let deadline = Instant::now() + FRAME_TIMEOUT;
                let mut packet = (frame, end - next);
                loop {
                    match frames.try_send(packet) {
                        Ok(()) => break,
                        Err(mpsc::TrySendError::Full(pending)) if Instant::now() < deadline => {
                            packet = pending;
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        Err(mpsc::TrySendError::Full(_)) => {
                            return Err(io::Error::new(
                                io::ErrorKind::TimedOut,
                                "Hardware encoder input is full",
                            ));
                        }
                        Err(mpsc::TrySendError::Disconnected(_)) => {
                            return Err(io::Error::other("FFmpeg stopped accepting NV12 frames"));
                        }
                    }
                }
                next = end;
            }
        })();
        drop(frames);
        // Killing FFmpeg closes its pipe and releases a pending write.
        if result.is_err() {
            let _ = encoder.0.kill();
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while !writer.is_finished() {
            if Instant::now() >= deadline {
                let _ = encoder.0.kill();
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Hardware encoder input did not drain",
                ));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let frames = result?;
        writer
            .join()
            .map_err(|_| io::Error::other("NV12 encoder writer panicked"))??;
        Ok(frames)
    })?;
    let status = encoder.wait(Duration::from_secs(10))?;
    if next == 0 || !status.success() {
        return Err(io::Error::other(format!(
            "FFmpeg recording failed ({status})"
        )));
    }
    Ok(next)
}
