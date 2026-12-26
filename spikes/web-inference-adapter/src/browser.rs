//! Browser-automation provider for the web-inference adapter.
//!
//! Drives a local Chromium browser over CDP using `chromiumoxide`. The page is
//! always a local `file://` URL loaded from `tests/fixtures/synthetic_chat.html`
//! (or a caller-supplied path to a synthetic page). No real site, account or
//! network endpoint is contacted.

use crate::api::ChatRequest;
use crate::provider::{Provider, ProviderError, RawCapture};
use chromiumoxide::{Browser, BrowserConfig, Page};
use futures::StreamExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How the provider captures the model's reply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptureStrategy {
    /// Inject a script before navigation that wraps `window.fetch`, clones
    /// the SSE response, parses deltas and stores them in `window.__pneumaCapture`.
    #[default]
    FetchSse,
    /// Do not inject capture code; poll the page DOM for the rendered reply.
    DomPoll,
}

impl CaptureStrategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            CaptureStrategy::FetchSse => "fetch-sse-init-script",
            CaptureStrategy::DomPoll => "dom-poll",
        }
    }
}

/// Configuration for the browser provider.
#[derive(Clone, Debug)]
pub struct BrowserProviderConfig {
    /// Path to the Chromium/Chrome binary.
    pub browser_bin: PathBuf,
    /// Run headless. Defaults to true.
    pub headless: bool,
    /// Path to the synthetic HTML page.
    pub page_url: String,
    /// How long to wait for one reply before giving up.
    pub timeout: Duration,
    /// Capture method.
    pub strategy: CaptureStrategy,
}

impl Default for BrowserProviderConfig {
    fn default() -> Self {
        Self {
            browser_bin: find_browser_bin(),
            headless: true,
            page_url: default_page_url(),
            timeout: Duration::from_secs(30),
            strategy: CaptureStrategy::FetchSse,
        }
    }
}

/// A provider that captures replies from a synthetic local chat page.
pub struct BrowserProvider {
    cfg: BrowserProviderConfig,
    name: String,
}

impl BrowserProvider {
    pub fn new(cfg: BrowserProviderConfig) -> Self {
        Self {
            cfg,
            name: "pneuma-web-inference-adapter-browser/0.1.0".into(),
        }
    }

    pub fn default_for_synthetic() -> Self {
        Self::new(BrowserProviderConfig::default())
    }

    async fn run_capture(&self, prompt: &str) -> Result<RawCapture, ProviderError> {
        let user_data_dir = tempfile::tempdir()
            .map_err(|e| ProviderError::Refused(format!("temp profile dir: {e}")))?;

        let mut builder = BrowserConfig::builder()
            .chrome_executable(&self.cfg.browser_bin)
            .user_data_dir(user_data_dir.path())
            .no_sandbox()
            .args([
                "--disable-gpu",
                "--disable-dev-shm-usage",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-domain-reliability",
                "--disable-sync",
                "--disable-default-apps",
                "--no-first-run",
                "--no-default-browser-check",
                "--no-pings",
                "--host-resolver-rules=MAP * ~NOTFOUND",
            ]);

        if self.cfg.headless {
            builder = builder.new_headless_mode();
        } else {
            builder = builder.with_head();
        }

        let (browser, mut handler) = Browser::launch(
            builder
                .build()
                .map_err(|e| ProviderError::Refused(format!("browser config error: {e}")))?,
        )
        .await
        .map_err(|e| ProviderError::Transient(format!("browser launch failed: {e}")))?;

        let handler_task = tokio::spawn(async move { while handler.next().await.is_some() {} });

        let result = async {
            let page = browser
                .new_page("about:blank")
                .await
                .map_err(|e| ProviderError::Transient(format!("new page failed: {e}")))?;

            if self.cfg.strategy == CaptureStrategy::FetchSse {
                page.add_init_script(INIT_SCRIPT).await.map_err(|e| {
                    ProviderError::Transient(format!("add init script failed: {e}"))
                })?;
            }

            page.goto(&self.cfg.page_url).await.map_err(|e| {
                ProviderError::Transient(format!("navigation to synthetic page failed: {e}"))
            })?;

            trigger_turn(&page, prompt).await?;

            let text = match self.cfg.strategy {
                CaptureStrategy::FetchSse => poll_fetch_capture(&page, self.cfg.timeout).await?,
                CaptureStrategy::DomPoll => poll_dom_capture(&page, self.cfg.timeout).await?,
            };

            Ok(RawCapture {
                text,
                model_reported: None,
                capture_method: Some(self.cfg.strategy.as_str().into()),
            })
        }
        .await;

        handler_task.abort();
        drop(browser);
        result
    }
}

#[async_trait::async_trait]
impl Provider for BrowserProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> &str {
        "browser-automation"
    }

    fn thread_mode(&self) -> &str {
        "disposable"
    }

    async fn complete(&self, req: &ChatRequest) -> Result<RawCapture, ProviderError> {
        let prompt = req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        self.run_capture(&prompt).await
    }
}

async fn trigger_turn(page: &Page, prompt: &str) -> Result<(), ProviderError> {
    // The page exposes `window.runTurn(prompt)` so the adapter can pass an
    // arbitrary prompt without relying on form selectors.
    let escaped = serde_json::to_string(prompt)
        .map_err(|e| ProviderError::Refused(format!("json escape failed: {e}")))?;
    let expr = format!("window.runTurn({escaped});");
    page.evaluate(expr)
        .await
        .map_err(|e| ProviderError::Transient(format!("evaluate runTurn failed: {e}")))?;
    Ok(())
}

async fn poll_fetch_capture(page: &Page, timeout: Duration) -> Result<String, ProviderError> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        let res = page
            .evaluate("window.__pneumaCapture")
            .await
            .map_err(|e| ProviderError::Transient(format!("poll capture failed: {e}")))?;
        let val = res.value().cloned().unwrap_or(serde_json::Value::Null);
        let done = val.get("done").and_then(|v| v.as_bool()).unwrap_or(false);
        if done {
            let err = val.get("error").and_then(|v| v.as_str());
            if let Some(e) = err {
                if !e.is_empty() {
                    return Err(ProviderError::Transient(format!("page capture error: {e}")));
                }
            }
            let text = val
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            return Ok(text);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(ProviderError::Transient("browser capture timed out".into()))
}

async fn poll_dom_capture(page: &Page, timeout: Duration) -> Result<String, ProviderError> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        let res = page
            .evaluate(
                r#"(() => {
                    const el = document.querySelector('#last-reply[data-state="done"]');
                    return el ? el.textContent : null;
                })()"#,
            )
            .await
            .map_err(|e| ProviderError::Transient(format!("dom poll failed: {e}")))?;
        if let Some(s) = res.into_value::<Option<String>>().ok().flatten() {
            return Ok(s);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(ProviderError::Transient("dom poll timed out".into()))
}

fn find_browser_bin() -> PathBuf {
    if let Ok(p) = std::env::var("PNEUMA_BROWSER_BIN") {
        return PathBuf::from(p);
    }
    for candidate in [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
    ] {
        let p = PathBuf::from(candidate);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("google-chrome")
}

fn default_page_url() -> String {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = manifest_dir.join("tests/fixtures/synthetic_chat.html");
    format!("file://{}", page.display())
}

const INIT_SCRIPT: &str = r#"
(() => {
  const origFetch = window.fetch;
  window.__pneumaCapture = { text: "", done: false, error: null };

  function sseChunks(text) {
    const words = text.split(/(\s+)/);
    const encoder = new TextEncoder();
    let i = 0;
    return new ReadableStream({
      pull(controller) {
        if (i >= words.length) {
          controller.enqueue(encoder.encode('data: [DONE]\n\n'));
          controller.close();
          return;
        }
        const w = words[i++];
        if (w.length === 0) {
          controller.close();
          return;
        }
        const chunk = JSON.stringify({ choices: [{ delta: { content: w } }] });
        controller.enqueue(encoder.encode('data: ' + chunk + '\n\n'));
      }
    });
  }

  window.fetch = async function(input, init) {
    const url = typeof input === 'string' ? input : (input && input.url ? input.url : String(input));
    if (!url.includes('/chat')) {
      return origFetch.apply(this, arguments);
    }
    let prompt = '';
    if (init && typeof init.body === 'string') {
      prompt = init.body;
    } else {
      try {
        const u = new URL(url, location.href);
        prompt = u.searchParams.get('prompt') || '';
      } catch (e) {}
    }
    const replies = window.__scriptedReplies || {};
    let reply = replies[prompt];
    if (reply === undefined) {
      const keys = Object.keys(replies);
      reply = keys.length > 0 ? replies[keys[0]] : 'No scripted reply.';
    }

    const response = new Response(sseChunks(reply), {
      status: 200,
      headers: { 'content-type': 'text/event-stream; charset=utf-8' }
    });

    (async () => {
      try {
        const reader = response.clone().body.getReader();
        const decoder = new TextDecoder('utf-8');
        let buf = '';
        let text = '';
        while (true) {
          const { value, done } = await reader.read();
          if (done) {
            buf += decoder.decode();
            break;
          }
          buf += decoder.decode(value, { stream: true });
          const events = buf.split('\n\n');
          buf = events.pop();
          for (const ev of events) {
            const line = ev.trim();
            if (line.startsWith('data:')) {
              const data = line.slice(5).trim();
              if (data === '[DONE]') continue;
              try {
                const obj = JSON.parse(data);
                const delta = obj.choices && obj.choices[0] && obj.choices[0].delta;
                if (delta && delta.content) text += delta.content;
              } catch (e) {}
            }
          }
        }
        if (buf.trim()) {
          const line = buf.trim();
          if (line.startsWith('data:')) {
            const data = line.slice(5).trim();
            if (data !== '[DONE]') {
              try {
                const obj = JSON.parse(data);
                const delta = obj.choices && obj.choices[0] && obj.choices[0].delta;
                if (delta && delta.content) text += delta.content;
              } catch (e) {}
            }
          }
        }
        window.__pneumaCapture.text = text;
        window.__pneumaCapture.done = true;
      } catch (e) {
        window.__pneumaCapture.error = String(e);
        window.__pneumaCapture.done = true;
      }
    })();

    return response;
  };
})();
"#;
