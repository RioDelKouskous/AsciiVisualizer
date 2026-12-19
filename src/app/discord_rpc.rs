//! Optional Discord Rich Presence integration for NEXUS.
//!
//! This runs all Discord IPC work on a dedicated worker thread so a missing
//! Discord client can never stall the eframe UI. The public Application ID is
//! configured below; no bot token or user authentication is needed.

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Create an application at https://discord.com/developers/applications and
/// paste its Application ID here. This ID is public; do not paste a bot token.
const DISCORD_APPLICATION_ID: &str = "1583808309935480984";
const RETRY_DELAY: Duration = Duration::from_secs(5);
const WORKER_POLL: Duration = Duration::from_secs(1);
const PRESENCE_REFRESH: Duration = Duration::from_secs(30);

pub fn is_configured() -> bool {
    !DISCORD_APPLICATION_ID.is_empty()
        && DISCORD_APPLICATION_ID.bytes().all(|byte| byte.is_ascii_digit())
}

struct PresenceData {
    details: String,
    state: String,
    started_at: i64,
}

enum Command {
    SetEnabled(bool),
    SetActivity(PresenceData),
    Clear,
    Shutdown,
}

/// Thread-safe handle owned by the main NEXUS app.
pub struct DiscordPresence {
    sender: Sender<Command>,
    worker: Option<JoinHandle<()>>,
}

impl DiscordPresence {
    pub fn new(enabled: bool) -> Self {
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("nexus-discord-rpc".to_owned())
            .spawn(move || worker_loop(receiver, enabled))
            .ok();

        Self { sender, worker }
    }

    pub fn set_enabled(&self, enabled: bool) {
        let _ = self.sender.send(Command::SetEnabled(enabled));
    }

    pub fn set_activity(
        &self,
        details: impl Into<String>,
        state: impl Into<String>,
    ) {
        let started_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);
        let data = PresenceData {
            details: details.into(),
            state: state.into(),
            started_at,
        };
        let _ = self.sender.send(Command::SetActivity(data));
    }

    pub fn clear(&self) {
        let _ = self.sender.send(Command::Clear);
    }
}

impl Drop for DiscordPresence {
    fn drop(&mut self) {
        let _ = self.sender.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn worker_loop(receiver: Receiver<Command>, mut enabled: bool) {
    let mut client: Option<DiscordIpcClient> = None;
    let mut desired_activity: Option<PresenceData> = None;
    let mut retry_at = Instant::now();
    let mut last_publish = Instant::now();
    let mut warned_missing_id = false;

    loop {
        // Connect/reconnect in the background. Failed attempts are throttled.
        if enabled && client.is_none() && Instant::now() >= retry_at {
            if !is_configured() {
                if !warned_missing_id {
                    eprintln!("NEXUS Discord RPC: set DISCORD_APPLICATION_ID in src/app/discord_rpc.rs first.");
                    warned_missing_id = true;
                }
                retry_at = Instant::now() + RETRY_DELAY;
            } else {
                let mut candidate = DiscordIpcClient::new(DISCORD_APPLICATION_ID);
                match candidate.connect() {
                    Ok(()) => {
                        client = Some(candidate);
                        if let (Some(ipc), Some(data)) = (client.as_mut(), desired_activity.as_ref()) {
                            if publish(ipc, data).is_err() {
                                close_client(&mut client);
                                retry_at = Instant::now() + RETRY_DELAY;
                            } else {
                                last_publish = Instant::now();
                            }
                        }
                    }
                    Err(_) => {
                        // Discord may simply not be running yet. Retry quietly.
                        retry_at = Instant::now() + RETRY_DELAY;
                    }
                }
            }
        }

        // A quiet refresh notices if Discord was closed/restarted while NEXUS
        // stayed open. Reusing the same timestamp keeps the elapsed timer stable.
        if enabled
            && client.is_some()
            && desired_activity.is_some()
            && last_publish.elapsed() >= PRESENCE_REFRESH
        {
            let result = publish(client.as_mut().expect("client checked above"), desired_activity.as_ref().expect("activity checked above"));
            if result.is_err() {
                close_client(&mut client);
                retry_at = Instant::now() + RETRY_DELAY;
            } else {
                last_publish = Instant::now();
            }
        }

        match receiver.recv_timeout(WORKER_POLL) {
            Ok(Command::SetEnabled(value)) => {
                enabled = value;
                if enabled {
                    retry_at = Instant::now();
                } else {
                    if let Some(ipc) = client.as_mut() {
                        let _ = ipc.clear_activity();
                    }
                    close_client(&mut client);
                }
            }
            Ok(Command::SetActivity(data)) => {
                desired_activity = Some(data);
                if enabled {
                    if let (Some(ipc), Some(presence)) = (client.as_mut(), desired_activity.as_ref()) {
                        if publish(ipc, presence).is_err() {
                            close_client(&mut client);
                            retry_at = Instant::now() + RETRY_DELAY;
                        } else {
                            last_publish = Instant::now();
                        }
                    }
                }
            }
            Ok(Command::Clear) => {
                desired_activity = None;
                if let Some(ipc) = client.as_mut() {
                    let _ = ipc.clear_activity();
                }
            }
            Ok(Command::Shutdown) => break,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    if let Some(ipc) = client.as_mut() {
        let _ = ipc.clear_activity();
    }
    close_client(&mut client);
}

fn publish(client: &mut DiscordIpcClient, data: &PresenceData) -> Result<(), discord_rich_presence::error::Error> {
    let payload = activity::Activity::new()
        .name("NEXUS")
        .details(data.details.as_str())
        .state(data.state.as_str())
        .timestamps(activity::Timestamps::new().start(data.started_at));
    client.set_activity(payload)
}

fn close_client(client: &mut Option<DiscordIpcClient>) {
    if let Some(mut ipc) = client.take() {
        let _ = ipc.close();
    }
}
