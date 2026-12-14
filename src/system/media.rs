use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

use crate::render::decode_image_to_pbgra;

#[derive(Debug, Clone)]
pub struct MediaSnapshot {
    pub has_session: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub playback_rate: f64,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub track_key: String,
    pub art_pbgra: Option<Arc<(u32, u32, Vec<u8>)>>,
    pub captured_at: Instant,
}

impl Default for MediaSnapshot {
    fn default() -> Self {
        Self {
            has_session: false,
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            is_playing: false,
            playback_rate: 1.0,
            position_ms: 0,
            duration_ms: 0,
            track_key: String::new(),
            art_pbgra: None,
            captured_at: Instant::now(),
        }
    }
}

impl MediaSnapshot {
    /// Interpolated current playback position in milliseconds for smooth lyrics & progress bar.
    pub fn live_position_ms(&self) -> i64 {
        if !self.is_playing {
            return self.position_ms;
        }
        let elapsed = (self.captured_at.elapsed().as_millis() as f64 * self.playback_rate.clamp(0.25, 4.0)) as i64;
        let est = self.position_ms + elapsed;
        if self.duration_ms > 0 {
            est.min(self.duration_ms)
        } else {
            est
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
    SeekMs(i64),
}

pub struct MediaController {
    pub state: Arc<Mutex<MediaSnapshot>>,
    cmd_tx: mpsc::Sender<MediaCommand>,
}

impl MediaController {
    pub fn start() -> Self {
        let state = Arc::new(Mutex::new(MediaSnapshot::default()));
        let state_bg = Arc::clone(&state);
        let (cmd_tx, cmd_rx) = mpsc::channel::<MediaCommand>();

        thread::Builder::new()
            .name("xure-smtc".into())
            .spawn(move || {
                let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
                let mut last_track_key = String::new();
                let mut cached_art: Option<Arc<(u32, u32, Vec<u8>)>> = None;
                let mut anchor_track = String::new();
                let mut anchor_raw_pos = -1i64;
                let mut anchor_playing = false;
                let mut anchor_time = Instant::now();

                let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                    .ok()
                    .and_then(|op| op.get().ok());

                loop {
                    // Process pending commands immediately
                    while let Ok(cmd) = cmd_rx.try_recv() {
                        if let Some(ref mgr) = manager {
                            if let Ok(session) = mgr.GetCurrentSession() {
                                match cmd {
                                    MediaCommand::PlayPause => {
                                        let _ = session.TryTogglePlayPauseAsync().and_then(|o| o.get());
                                    }
                                    MediaCommand::Next => {
                                        let _ = session.TrySkipNextAsync().and_then(|o| o.get());
                                    }
                                    MediaCommand::Previous => {
                                        let _ = session.TrySkipPreviousAsync().and_then(|o| o.get());
                                    }
                                    MediaCommand::SeekMs(ms) => {
                                        let ticks = ms.max(0) * 10_000;
                                        let _ = session
                                            .TryChangePlaybackPositionAsync(ticks)
                                            .and_then(|o| o.get());
                                    }
                                }
                            }
                        }
                    }

                    let mut snap = MediaSnapshot {
                        captured_at: Instant::now(),
                        ..Default::default()
                    };

                    if let Some(ref mgr) = manager {
                        if let Ok(session) = mgr.GetCurrentSession() {
                            snap.has_session = true;
                            if let Ok(info) = session.GetPlaybackInfo() {
                                if let Ok(status) = info.PlaybackStatus() {
                                    snap.is_playing = status
                                        == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
                                }
                                if let Ok(rate_ref) = info.PlaybackRate() {
                                    if let Ok(r) = rate_ref.Value() {
                                        if r.is_finite() && r >= 0.25 && r <= 4.0 {
                                            snap.playback_rate = r;
                                        }
                                    }
                                }
                            }
                            let mut raw_pos_ms = 0i64;
                            let mut lut_delta_ms: Option<i64> = None;
                            let mut tl_captured_at = Instant::now();
                            if let Ok(tl) = session.GetTimelineProperties() {
                                if let Ok(pos) = tl.Position() {
                                    raw_pos_ms = (pos.Duration / 10_000).max(0);
                                }
                                if let Ok(end) = tl.EndTime() {
                                    snap.duration_ms = (end.Duration / 10_000).max(0);
                                }
                                if let Ok(lut) = tl.LastUpdatedTime() {
                                    if lut.UniversalTime > 116_444_736_000_000_000 {
                                        let now_ft = current_utc_filetime_100ns();
                                        tl_captured_at = Instant::now();
                                        let d = (now_ft - lut.UniversalTime) / 10_000;
                                        if (-2000..=6 * 3600 * 1000).contains(&d) {
                                            lut_delta_ms = Some(d.max(0));
                                        }
                                    }
                                }
                            }
                            if let Ok(op) = session.TryGetMediaPropertiesAsync() {
                                if let Ok(props) = op.get() {
                                    snap.title = props.Title().map(|s| s.to_string()).unwrap_or_default();
                                    snap.artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
                                    snap.album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();
                                    snap.track_key = format!("{}||{}", snap.artist, snap.title);

                                    if snap.track_key != last_track_key {
                                        last_track_key = snap.track_key.clone();
                                        cached_art = read_thumbnail_pbgra(&props);
                                    }
                                    snap.art_pbgra = cached_art.clone();
                                }
                            }
                            // Chrome/Edge YouTube only updates SMTC Position on play/pause/seek,
                            // so advance using LastUpdatedTime (and local anchor fallback) while playing!
                            if snap.is_playing {
                                if let Some(d) = lut_delta_ms {
                                    let est = raw_pos_ms + (d as f64 * snap.playback_rate) as i64;
                                    snap.position_ms = if snap.duration_ms > 0 { est.min(snap.duration_ms) } else { est };
                                    snap.captured_at = tl_captured_at;
                                    anchor_track = snap.track_key.clone();
                                    anchor_raw_pos = raw_pos_ms;
                                    anchor_playing = true;
                                    anchor_time = Instant::now();
                                } else {
                                    if snap.track_key != anchor_track || raw_pos_ms != anchor_raw_pos || !anchor_playing {
                                        anchor_track = snap.track_key.clone();
                                        anchor_raw_pos = raw_pos_ms;
                                        anchor_playing = true;
                                        anchor_time = Instant::now();
                                    }
                                    let now_anchor = Instant::now();
                                    let est = raw_pos_ms + (now_anchor.duration_since(anchor_time).as_millis() as f64 * snap.playback_rate) as i64;
                                    snap.position_ms = if snap.duration_ms > 0 { est.min(snap.duration_ms) } else { est };
                                    snap.captured_at = now_anchor;
                                }
                            } else {
                                snap.position_ms = raw_pos_ms;
                                snap.captured_at = Instant::now();
                                anchor_track = snap.track_key.clone();
                                anchor_raw_pos = raw_pos_ms;
                                anchor_playing = false;
                                anchor_time = Instant::now();
                            }
                        } else {
                            last_track_key.clear();
                            cached_art = None;
                            anchor_track.clear();
                            anchor_raw_pos = -1;
                            anchor_playing = false;
                        }
                    }

                    let is_playing_now = snap.is_playing && snap.has_session;
                    if let Ok(mut guard) = state_bg.lock() {
                        *guard = snap;
                    }

                    // Sleep reactively: wake immediately on command, or poll every 450ms while playing (750ms idle)
                    let poll_ms = if is_playing_now { 450 } else { 750 };
                    match cmd_rx.recv_timeout(Duration::from_millis(poll_ms)) {
                        Ok(cmd) => {
                            if let Some(ref mgr) = manager {
                                if let Ok(session) = mgr.GetCurrentSession() {
                                    match cmd {
                                        MediaCommand::PlayPause => {
                                            let _ = session.TryTogglePlayPauseAsync().and_then(|o| o.get());
                                        }
                                        MediaCommand::Next => {
                                            let _ = session.TrySkipNextAsync().and_then(|o| o.get());
                                        }
                                        MediaCommand::Previous => {
                                            let _ = session.TrySkipPreviousAsync().and_then(|o| o.get());
                                        }
                                        MediaCommand::SeekMs(ms) => {
                                            let ticks = ms.max(0) * 10_000;
                                            let _ = session
                                                .TryChangePlaybackPositionAsync(ticks)
                                                .and_then(|o| o.get());
                                        }
                                    }
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
                if com_ok {
                    unsafe {
                        CoUninitialize();
                    }
                }
            })
            .ok();

        Self { state, cmd_tx }
    }

    pub fn snapshot(&self) -> MediaSnapshot {
        self.state.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn send(&self, cmd: MediaCommand) {
        let _ = self.cmd_tx.send(cmd);
    }
}

fn current_utc_filetime_100ns() -> i64 {
    const EPOCH_DIFF_100NS: i64 = 116_444_736_000_000_000;
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    EPOCH_DIFF_100NS + (dur.as_nanos() / 100) as i64
}

fn read_thumbnail_pbgra(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Arc<(u32, u32, Vec<u8>)>> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 8 * 1024 * 1024 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader.LoadAsync(size as u32).ok()?.get().ok()?;
    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    let decoded = decode_image_to_pbgra(&bytes)?;
    Some(Arc::new(decoded))
}
