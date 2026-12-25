//! A four-byte native-endian length followed by a UTF-8 JSON object.
//! Use the same conservative one MiB limit in both directions.
use std::io::{self, Error, ErrorKind, Read, Write};

pub const LIMIT: usize = 1 << 20;

fn size(n: usize) -> io::Result<()> {
    if (1..=LIMIT).contains(&n) {
        Ok(())
    } else {
        Err(Error::new(ErrorKind::InvalidData, "invalid frame length"))
    }
}

fn validate(bytes: &[u8]) -> io::Result<()> {
    size(bytes.len())?;
    if matches!(
        serde_json::from_slice(bytes),
        Ok(serde_json::Value::Object(_))
    ) {
        Ok(())
    } else {
        Err(Error::new(
            ErrorKind::InvalidData,
            "expected one JSON object",
        ))
    }
}

pub fn read(input: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut header = [0; 4];
    // Only EOF at a frame boundary is a clean shutdown.
    loop {
        match input.read(&mut header[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    input.read_exact(&mut header[1..])?;
    let n = u32::from_ne_bytes(header) as usize;
    size(n)?;
    let mut frame = vec![0; n];
    input.read_exact(&mut frame)?;
    validate(&frame)?;
    Ok(Some(frame))
}

pub fn write(output: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    validate(bytes)?;
    output.write_all(&(bytes.len() as u32).to_ne_bytes())?;
    output.write_all(bytes)?;
    output.flush()
}
