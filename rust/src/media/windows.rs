//! Windows Global System Media Transport Controls reader; no Python or player-specific API.
use super::{corrected_position, duration_seconds, MediaEvent, MediaSnapshot, POLL_INTERVAL};
use crate::state::Song;
use ::windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::watch;

const API_TIMEOUT: Duration = Duration::from_secs(3);
const FILETIME_UNIX_EPOCH: i128 = 116_444_736_000_000_000;

fn now_ticks() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (FILETIME_UNIX_EPOCH + (elapsed.as_nanos() / 100) as i128).min(i64::MAX as i128) as i64
}

async fn manager() -> Result<Manager, String> {
    tokio::time::timeout(API_TIMEOUT, async { Manager::RequestAsync()?.await })
        .await
        .map_err(|_| "Windows Media API initialization timed out".to_owned())?
        .map_err(|e| e.to_string())
}

async fn read(manager: &Manager) -> Result<MediaEvent, String> {
    let result: ::windows::core::Result<MediaEvent> = async {
        let session = match manager.GetCurrentSession() {
            Ok(session) => session,
            // A successful null WinRT interface is surfaced as a null-pointer error.
            Err(e) if e.code().0 == 0 || e.code().0 == 0x80004003_u32 as i32 => {
                return Ok(MediaEvent::NoSession)
            }
            Err(e) => return Err(e),
        };
        let props = session.TryGetMediaPropertiesAsync()?.await?;
        let title = props.Title()?.to_string();
        let artist = props.Artist()?.to_string();
        let timeline = session.GetTimelineProperties()?;
        let duration =
            duration_seconds(timeline.StartTime()?.Duration, timeline.EndTime()?.Duration);
        let playing = session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
        let position = corrected_position(
            timeline.Position()?.Duration,
            timeline.LastUpdatedTime()?.UniversalTime,
            now_ticks(),
            duration,
            playing,
        );
        Ok(MediaEvent::Session(MediaSnapshot {
            session_id: session.SourceAppUserModelId()?.to_string(),
            song: Song {
                title,
                artist,
                duration,
            },
            position,
            playing,
            sampled_at: Instant::now(),
        }))
    }
    .await;
    result.map_err(|e| e.to_string())
}

/// Publish latest state rather than queueing stale samples. Stops when receiver is dropped.
/// Retries initialization and sampling failures; each operation has a bounded timeout.
pub async fn poll(sender: watch::Sender<MediaEvent>) {
    let mut current = None;
    loop {
        if sender.is_closed() {
            return;
        }
        if current.is_none() {
            match manager().await {
                Ok(m) => current = Some(m),
                Err(e) => {
                    if sender.send(MediaEvent::Unavailable(e)).is_err() {
                        return;
                    }
                    tokio::select! {_ = sender.closed()=>return,_ = tokio::time::sleep(Duration::from_secs(2))=>{}}
                    continue;
                }
            }
        }
        let event = match tokio::time::timeout(
            API_TIMEOUT,
            read(current.as_ref().expect("initialized manager")),
        )
        .await
        {
            Ok(Ok(event)) => event,
            Ok(Err(e)) => {
                current = None;
                MediaEvent::Unavailable(e)
            }
            Err(_) => {
                current = None;
                MediaEvent::Unavailable("Windows Media API request timed out".into())
            }
        };
        if sender.send(event).is_err() {
            return;
        }
        tokio::select! {_ = sender.closed()=>return,_ = tokio::time::sleep(POLL_INTERVAL)=>{}}
    }
}
