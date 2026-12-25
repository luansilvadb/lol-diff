//! The question whether a file changed asks for the file as it is: a server may tag a compressed
//! answer differently each time, and the fingerprint would change by itself.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use gamedata_publisher::net::{HttpNetwork, Network};

// Answers one request with the headers of a file and gives back the request's.
fn serve(headers: &'static str) -> (String, thread::JoinHandle<String>) {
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
        let answer = format!("HTTP/1.1 200 OK\r\n{headers}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        stream.write_all(answer.as_bytes()).unwrap();
        String::from_utf8(request).unwrap().to_lowercase()
    });
    (url, server)
}

#[test]
fn a_validator_is_asked_for_without_compression() {
    let (url, server) = serve("ETag: W/\"abc\"");

    let validator = HttpNetwork::new(None).unwrap().validator(&url).unwrap();

    assert_eq!(validator.as_deref(), Some("\"abc\""));
    let request = server.join().unwrap();
    assert!(request.starts_with("head /data.json"), "{request}");
    assert!(!request.contains("accept-encoding"), "{request}");
}
