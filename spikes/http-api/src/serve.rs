//! The listener and the vault's thread. A connection is read and checked on
//! its own thread; only a request that passes reaches the vault.

use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::Arc;
use std::thread;

use pneuma_capture::Client;
use pneuma_mcp_thin::args::Paths;
use pneuma_mcp_thin::held::{fresh_key, Call, Held, Outcome, Refusal};
use serde_json::{json, Value};

use crate::http::{Conn, Head};
use crate::routes::route;

/// The most connections served at once.
const MOST: usize = 16;

struct Job {
    call: Call,
    answer: SyncSender<Outcome>,
}

/// Bind the loopback address. There is no way to name another one.
pub fn bind(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
}

/// Equal, in time that depends only on the lengths.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

/// Whether a request may be served: it names this server, comes from no web
/// page, and holds this launch's secret.
fn check(head: &Head, port: u16, token: &str) -> Result<(), u16> {
    let host = head.header("host").ok_or(400u16)?;
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return Err(403);
    }
    if head.has("origin") {
        return Err(403);
    }
    let given = head
        .header("authorization")
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(401u16)?;
    if same(given.as_bytes(), token.as_bytes()) {
        Ok(())
    } else {
        Err(401)
    }
}

fn refusal(status: u16) -> Value {
    let code = match status {
        400 => "bad-request",
        401 => "unauthorized",
        403 => "forbidden",
        404 => "not-found",
        405 => "method-not-allowed",
        413 => "too-large",
        415 => "not-json",
        431 => "headers-too-large",
        503 => "busy",
        _ => "error",
    };
    json!({ "why": "The request was refused.", "why_not": [code] })
}

fn status_of(out: &Outcome) -> u16 {
    if !out.refused {
        return 200;
    }
    let locked = out.body["why_not"].as_array().is_some_and(|codes| {
        codes
            .iter()
            .any(|c| c.as_str().is_some_and(|c| c.contains("S_LOCKED")))
    });
    if locked {
        409
    } else {
        422
    }
}

fn one(stream: TcpStream, port: u16, token: &str, jobs: &Sender<Job>) {
    let mut conn = Conn::new(stream);
    let call = conn.head().and_then(|head| {
        check(&head, port, token)?;
        if head.method == "POST" {
            let kind = head.header("content-type").unwrap_or("");
            if kind.split(';').next().map(str::trim) != Some("application/json") {
                return Err(415);
            }
        }
        let body = conn.body(&head)?;
        if head.method == "GET" && head.path == "/v1/health" {
            return Ok(None);
        }
        route(&head.method, &head.path, &body).map(Some)
    });
    match call {
        Err(status) => conn.answer(status, &refusal(status)),
        Ok(None) => conn.answer(200, &json!({ "ok": true })),
        Ok(Some(call)) => {
            let (answer, back) = mpsc::sync_channel(1);
            let out = jobs
                .send(Job { call, answer })
                .ok()
                .and_then(|()| back.recv().ok());
            match out {
                Some(out) => conn.answer(status_of(&out), &out.body),
                None => conn.answer(500, &refusal(500)),
            }
        }
    }
}

fn listen(listener: TcpListener, port: u16, token: String, jobs: Sender<Job>) {
    let open = Arc::new(AtomicUsize::new(0));
    let token = Arc::new(token);
    for stream in listener.incoming().flatten() {
        if open.fetch_add(1, Ordering::SeqCst) >= MOST {
            open.fetch_sub(1, Ordering::SeqCst);
            Conn::new(stream).answer(503, &refusal(503));
            continue;
        }
        let (open, token, jobs) = (open.clone(), token.clone(), jobs.clone());
        thread::spawn(move || {
            one(stream, port, &token, &jobs);
            open.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

/// The vault as this process holds it.
pub struct Vaulted {
    paths: Paths,
    client: Client,
    session: String,
    // None when open chats take turns with the vault: it is opened per call.
    held: Option<Held>,
}

impl Vaulted {
    /// Open the vault now, so that a refusal stops the start. With `shared`
    /// it is opened for each call and closed after, as the thin server does.
    pub fn open(paths: Paths, client: Client, shared: bool) -> Result<Vaulted, Refusal> {
        let session = fresh_key()?;
        let held = if shared {
            None
        } else {
            Some(Held::open(&paths, client, session.clone())?)
        };
        Ok(Vaulted {
            paths,
            client,
            session,
            held,
        })
    }

    fn run(&mut self, call: Call) -> Outcome {
        if let Some(held) = self.held.as_mut() {
            return held.run(call);
        }
        match Held::open_shared(&self.paths, self.client, self.session.clone()) {
            Ok(mut held) => held.run(call),
            Err(e) => Outcome::refused("The vault did not open.", &[&e.code]),
        }
    }

    /// Serve until the process ends.
    pub fn serve(mut self, listener: TcpListener, token: String) -> std::io::Result<()> {
        let port = listener.local_addr()?.port();
        let (jobs, queue): (Sender<Job>, Receiver<Job>) = mpsc::channel();
        thread::Builder::new()
            .name("listener".into())
            .spawn(move || listen(listener, port, token, jobs))?;
        for job in queue {
            let _ = job.answer.send(self.run(job.call));
        }
        Ok(())
    }
}
