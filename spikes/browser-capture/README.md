# Synthetic native messaging host

E50-T02 tests the [native messaging protocol](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging#native-messaging-protocol) on binary standard input and output. There is no installed browser binding, site access, port, account or persistent store. Use only scripted fixtures.

The host echoes a UTF-8 JSON object after checking a four-byte native-endian length. Both directions use a local maximum of 1,048,576 bytes, excluding the prefix. An empty stream ends normally. A partial header, truncated body, invalid object or out-of-range size terminates the host with an error. Validation occurs before output. No attempt is made to resynchronise after an error. A shorter claimed length that happens to delimit a complete valid object is indistinguishable from the next frame until its header is read.

Run `cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test framing`. The subprocess test sends two-byte and four-byte characters, CRLF, a newline length byte and a control-Z length byte through real pipes. The Linux no-network job runs after its canary. The same framing tests run on macOS and Windows. This checks transport only. Standing, independent copies and vault import remain separate.
