use pneuma_browser_capture::{read, write, LIMIT};
use std::io::{ErrorKind, Write};
use std::process::{Command, Stdio};

fn frame(n: usize, bytes: &[u8]) -> Vec<u8> {
    [&(n as u32).to_ne_bytes()[..], bytes].concat()
}

#[test]
fn lengths_are_bounded_before_allocation_and_before_writing() {
    for n in [0, LIMIT + 1, u32::MAX as usize] {
        assert_eq!(
            read(&mut frame(n, &[]).as_slice()).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    let mut body = br#"{"a":""}"#.to_vec();
    body.resize(LIMIT, b' ');
    let mut buf = Vec::new();
    write(&mut buf, &body).unwrap();
    assert_eq!(read(&mut buf.as_slice()).unwrap(), Some(body.clone()));
    body.push(b' ');
    assert!(write(&mut buf, &body).is_err());
    assert_eq!(buf.len(), LIMIT + 4);
}

#[test]
fn only_an_empty_boundary_is_clean_eof() {
    let full = frame(2, b"{}");
    assert_eq!(read(&mut &full[..0]).unwrap(), None);
    for end in 1..full.len() {
        assert_eq!(
            read(&mut &full[..end]).unwrap_err().kind(),
            ErrorKind::UnexpectedEof
        );
    }
    for malformed in [
        frame(1, b"{}"),
        frame(3, b"{}"),
        frame(4, b"{}{}"),
        frame(2, b"[]"),
        frame(3, b"{\xff}"),
        frame(4, b"{no}"),
    ] {
        assert!(read(&mut malformed.as_slice()).is_err());
    }
}

fn run(bytes: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pneuma-browser-capture"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn binary_stdio_preserves_newline_bytes_and_multibyte_text() {
    let second = r#"{"reply":"Café 🐦"}"#.as_bytes();
    let input = [
        frame(10, b"{\r\n      }"),
        frame(second.len(), second),
        frame(26, &[b"{}".as_slice(), &[b' '; 24]].concat()),
    ]
    .concat();
    let out = run(&input);
    assert!(out.status.success());
    assert_eq!(out.stdout, input);
    assert!(out.stderr.is_empty());
}

#[test]
fn malformed_input_emits_no_reply_or_payload() {
    let out = run(&frame(8, b"bad-data"));
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("bad-data"));
}
