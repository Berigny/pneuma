//! As much of HTTP/1.1 as a local client needs: one request per
//! connection, a body only by `Content-Length`, hard limits on size and time.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

use serde_json::Value;

/// The most a request line and its headers may take.
pub const HEAD_MOST: usize = 16 * 1024;
/// The most a body may take.
pub const BODY_MOST: usize = 1024 * 1024;
/// How long a whole request may take to arrive.
const DEADLINE: Duration = Duration::from_secs(5);

/// A request as read: its head, with the body still to come.
#[derive(Debug)]
pub struct Head {
    pub method: String,
    pub path: String,
    headers: Vec<(String, String)>,
    early: Vec<u8>,
}

impl Head {
    /// A header's value, when it was given exactly once.
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut found = self
            .headers
            .iter()
            .filter(|(n, _)| n.eq_ignore_ascii_case(name));
        match (found.next(), found.next()) {
            (Some((_, v)), None) => Some(v),
            _ => None,
        }
    }

    /// Whether a header was given at all.
    pub fn has(&self, name: &str) -> bool {
        self.headers
            .iter()
            .any(|(n, _)| n.eq_ignore_ascii_case(name))
    }
}

/// A connection and the time its request must be in by.
pub struct Conn {
    stream: TcpStream,
    until: Instant,
}

impl Conn {
    pub fn new(stream: TcpStream) -> Conn {
        Conn {
            stream,
            until: Instant::now() + DEADLINE,
        }
    }

    fn some(&mut self, into: &mut Vec<u8>) -> io::Result<usize> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(left))?;
        let mut chunk = [0u8; 4096];
        let n = self.stream.read(&mut chunk)?;
        into.extend_from_slice(&chunk[..n]);
        Ok(n)
    }

    /// Read the request line and headers. `Err` holds the status to answer.
    pub fn head(&mut self) -> Result<Head, u16> {
        let mut buf = Vec::new();
        let end = loop {
            if let Some(at) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break at;
            }
            if buf.len() > HEAD_MOST {
                return Err(431);
            }
            match self.some(&mut buf) {
                Ok(0) | Err(_) => return Err(400),
                Ok(_) => {}
            }
        };
        if end > HEAD_MOST {
            return Err(431);
        }
        let early = buf.split_off(end + 4);
        buf.truncate(end);
        let text = String::from_utf8(buf).map_err(|_| 400u16)?;
        let mut lines = text.split("\r\n");
        let mut first = lines.next().ok_or(400u16)?.split(' ');
        let (Some(method), Some(path), Some("HTTP/1.1"), None) =
            (first.next(), first.next(), first.next(), first.next())
        else {
            return Err(400);
        };
        let mut headers = Vec::new();
        for line in lines {
            let (name, value) = line.split_once(':').ok_or(400u16)?;
            if name.is_empty() || name.contains([' ', '\t']) {
                return Err(400);
            }
            headers.push((name.to_string(), value.trim().to_string()));
        }
        Ok(Head {
            method: method.to_string(),
            path: path.to_string(),
            headers,
            early,
        })
    }

    /// Read the body the head declares.
    pub fn body(&mut self, head: &Head) -> Result<Vec<u8>, u16> {
        if head.has("transfer-encoding") {
            return Err(400);
        }
        let length = match head.header("content-length") {
            Some(v) if v.bytes().all(|b| b.is_ascii_digit()) => {
                v.parse::<usize>().map_err(|_| 413u16)?
            }
            None if !head.has("content-length") => 0,
            _ => return Err(400),
        };
        if length > BODY_MOST {
            return Err(413);
        }
        let mut body = head.early.clone();
        while body.len() < length {
            match self.some(&mut body) {
                Ok(0) | Err(_) => return Err(400),
                Ok(_) => {}
            }
        }
        if body.len() > length {
            return Err(400);
        }
        Ok(body)
    }

    /// Answer and close.
    pub fn answer(mut self, status: u16, body: &Value) {
        let body = body.to_string();
        let head = format!(
            "HTTP/1.1 {status} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            reason(status),
            body.len()
        );
        let sent = self
            .stream
            .set_write_timeout(Some(DEADLINE))
            .and_then(|()| self.stream.write_all(head.as_bytes()))
            .and_then(|()| self.stream.write_all(body.as_bytes()));
        if sent.is_ok() && self.stream.shutdown(Shutdown::Write).is_ok() {
            // Take what a refused request was still sending, so that closing
            // does not reset the connection before the answer is read.
            self.until = Instant::now() + Duration::from_millis(500);
            let mut rest = Vec::new();
            while rest.len() <= BODY_MOST && matches!(self.some(&mut rest), Ok(n) if n > 0) {}
        }
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        422 => "Unprocessable Content",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    }
}
