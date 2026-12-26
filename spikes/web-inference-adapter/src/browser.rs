//! Browser capture restricted to the bundled synthetic chat page.

use crate::api::{BrowserMeta, ChatRequest, Message, Role};
use crate::provider::{Provider, ProviderError, RawCapture};
use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

mod supervisor;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Hello,
    Retry,
    Banned,
    Stall,
}

impl Scenario {
    fn from_request(request: &ChatRequest) -> Option<Self> {
        let [Message {
            role: Role::User,
            content,
        }] = request.messages.as_slice()
        else {
            return None;
        };
        if request.model != "synthetic" {
            return None;
        }
        match content.as_str() {
            "hello" => Some(Self::Hello),
            "retry" => Some(Self::Retry),
            "banned" => Some(Self::Banned),
            "stall" => Some(Self::Stall),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Hello => "hello",
            Self::Retry => "retry",
            Self::Banned => "banned",
            Self::Stall => "stall",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomCapture {
    pub text: String,
    pub version: String,
    pub headless: bool,
}

/// The driver receives a fixture selector and an attempt number only.
#[async_trait::async_trait]
pub trait DomDriver: Send + Sync {
    async fn read_done(
        &self,
        scenario: Scenario,
        attempt: u32,
    ) -> Result<DomCapture, ProviderError>;
}

pub struct BrowserProvider<D> {
    driver: D,
}

impl<D> BrowserProvider<D> {
    pub fn new(driver: D) -> Self {
        Self { driver }
    }
}

#[async_trait::async_trait]
impl<D: DomDriver> Provider for BrowserProvider<D> {
    fn name(&self) -> &str {
        concat!(
            "pneuma-web-inference-adapter-browser/",
            env!("CARGO_PKG_VERSION")
        )
    }

    fn kind(&self) -> &str {
        "browser-automation"
    }

    fn thread_mode(&self) -> &str {
        "disposable"
    }

    async fn complete(&self, req: &ChatRequest, attempt: u32) -> Result<RawCapture, ProviderError> {
        let scenario = Scenario::from_request(req)
            .ok_or_else(|| ProviderError::Refused("unsupported synthetic request".into()))?;
        let capture = self.driver.read_done(scenario, attempt).await?;
        Ok(RawCapture {
            text: capture.text,
            model_reported: None,
            capture_method: Some("dom-poll".into()),
            browser: Some(BrowserMeta {
                engine: "chromium",
                version: capture.version,
                headless: capture.headless,
            }),
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Playwright {
    visible: bool,
}

impl Playwright {
    /// Use only when an operator explicitly requests the visible demo.
    pub fn visible_demo() -> Self {
        Self { visible: true }
    }
}

#[async_trait::async_trait]
impl DomDriver for Playwright {
    async fn read_done(
        &self,
        scenario: Scenario,
        attempt: u32,
    ) -> Result<DomCapture, ProviderError> {
        let scratch = AttemptDir::create(&std::env::temp_dir())
            .map_err(|_| ProviderError::Refused("browser workspace unavailable".into()))?;
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("browser/driver.cjs");
        let mut child = worker_command(&script, scenario, attempt, self.visible, &scratch)
            .spawn()
            .map_err(|_| ProviderError::Refused("browser supervisor could not start".into()))?;
        // EOF signals cancellation. The blocking task still reaps the worker
        // and removes the attempt directory if the HTTP future is dropped.
        let cancellation = child.stdin.take();
        let result = tokio::task::spawn_blocking(move || {
            let output = finish(child, scratch, Duration::from_millis(9_000))?;
            if output.status.code() == Some(2) {
                return Err(ProviderError::Refused("browser runtime unavailable".into()));
            }
            if !output.status.success() {
                return Err(ProviderError::Transient("browser capture failed".into()));
            }
            serde_json::from_slice(&output.stdout)
                .map_err(|_| ProviderError::Transient("invalid browser capture".into()))
        })
        .await;
        drop(cancellation);
        result.map_err(|_| ProviderError::Transient("browser worker interrupted".into()))?
    }
}

fn worker_command(
    script: &Path,
    scenario: Scenario,
    attempt: u32,
    visible: bool,
    scratch: &AttemptDir,
) -> Command {
    let mut command = supervisor::command();
    command
        .arg(script)
        .arg(scenario.as_str())
        .arg(attempt.to_string())
        .arg(if visible { "visible" } else { "headless" })
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    // System paths and the preinstalled browser cache are all the helper needs.
    for name in [
        "PATH",
        "HOME",
        "SystemRoot",
        "WINDIR",
        "LOCALAPPDATA",
        "USERPROFILE",
        "PLAYWRIGHT_BROWSERS_PATH",
    ] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }

    for name in ["TMP", "TEMP", "TMPDIR", "XDG_CONFIG_HOME", "XDG_CACHE_HOME"] {
        command.env(name, &scratch.0);
    }
    if visible {
        for name in [
            "DISPLAY",
            "XAUTHORITY",
            "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR",
            "XDG_SESSION_TYPE",
        ] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
    }
    command
}

fn finish(
    mut child: Child,
    mut scratch: AttemptDir,
    limit: Duration,
) -> Result<Output, ProviderError> {
    let result = wait_for_worker(&mut child, limit).and_then(|()| child.wait_with_output());
    scratch
        .clean()
        .map_err(|_| ProviderError::Refused("browser workspace cleanup failed".into()))?;
    result.map_err(|_| ProviderError::Transient("browser worker did not finish".into()))
}

fn wait_for_worker(child: &mut Child, limit: Duration) -> io::Result<()> {
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait()? {
            Some(_) => return Ok(()),
            None if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            None => {
                supervisor::stop(child)?;
                child.wait()?;
                return Err(io::ErrorKind::TimedOut.into());
            }
        }
    }
}

struct AttemptDir(PathBuf, bool);

impl AttemptDir {
    fn create(parent: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(
            "pneuma-browser-{}-{time}-{number}",
            std::process::id()
        ));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&path)?;
        }
        #[cfg(not(unix))]
        fs::create_dir(&path)?;
        Ok(Self(path, true))
    }

    fn clean(&mut self) -> io::Result<()> {
        // After a successful cleanup the name no longer belongs to us.
        if !self.1 {
            return Ok(());
        }
        // Windows may briefly hold browser file handles after job termination.
        let deadline = Instant::now() + Duration::from_millis(400);
        loop {
            let removal = fs::remove_dir_all(&self.0); // DELETE-OK(private browser attempt directory)
            match removal {
                Ok(()) => break,
                Err(error) if error.kind() == io::ErrorKind::NotFound => break,
                Err(error) if Instant::now() >= deadline => return Err(error),
                Err(_) => thread::sleep(Duration::from_millis(20)),
            }
        }
        self.1 = false;
        Ok(())
    }
}

impl Drop for AttemptDir {
    fn drop(&mut self) {
        let _ = self.clean();
    }
}
