//! The sources are asked for compressed and read decompressed, against a server on this machine.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use gamedata_builder::source::{HttpSource, Source};

// {"patch":"15.9.1"}, compressed.
const GZIPPED: [u8; 38] = [
    31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 171, 86, 42, 72, 44, 73, 206, 80, 178, 82, 50, 52, 213, 179, 212, 51, 84, 170, 5,
    0, 18, 194, 243, 32, 18, 0, 0, 0,
];

// Answers one request with the compressed body and gives back the request's headers.
fn serve() -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/data.json", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut part = [0; 1024];
        while !request.windows(4).any(|end| end == b"\r\n\r\n") {
            let read = stream.read(&mut part).unwrap();
            assert!(read > 0, "the request ends before its headers do");
            request.extend_from_slice(&part[..read]);
        }
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            GZIPPED.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(&GZIPPED).unwrap();
        String::from_utf8(request).unwrap().to_lowercase()
    });
    (url, server)
}

#[test]
fn a_source_is_asked_for_compressed_and_read_decompressed() {
    let (url, server) = serve();

    let bytes = HttpSource::new().unwrap().get(&url).unwrap();

    assert_eq!(bytes, br#"{"patch":"15.9.1"}"#);
    let request = server.join().unwrap();
    assert!(request.contains("accept-encoding: gzip"), "{request}");
}
