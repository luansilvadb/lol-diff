//! A real HTTP server on 127.0.0.1, with just what the tests need.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use flate2::write::GzEncoder;
use flate2::Compression;

pub struct Reply {
    pub status: u16,
    pub location: Option<String>,
    pub body: Vec<u8>,
    /// Without it the body ends when the connection closes.
    pub length: bool,
    pub gzip: bool,
    /// One byte every 100 ms, for ever.
    pub drip: bool,
}

impl Reply {
    pub fn ok(body: &[u8]) -> Self {
        Self { status: 200, location: None, body: body.to_vec(), length: true, gzip: false, drip: false }
    }

    pub fn status(status: u16) -> Self {
        Self { status, ..Self::ok(b"") }
    }
}

pub struct Server {
    pub url: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Server {
    /// The paths asked for, and forgets them.
    pub fn asked(&self) -> Vec<String> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
}

pub fn serve(reply: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/", listener.local_addr().unwrap().port());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (log, reply) = (asked.clone(), Arc::new(reply));
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (log, reply) = (log.clone(), reply.clone());
            thread::spawn(move || answer(stream, &log, reply.as_ref()));
        }
    });
    Server { url, asked }
}

fn answer(mut stream: TcpStream, log: &Mutex<Vec<String>>, reply: &dyn Fn(&str) -> Reply) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
    let Some(request) = lines.next() else {
        return;
    };
    let path = request.split(' ').nth(1).unwrap_or("/").trim_start_matches('/').to_string();
    let headers: Vec<String> = lines.take_while(|line| !line.is_empty()).map(|line| line.to_ascii_lowercase()).collect();
    let accepts_gzip = headers.iter().any(|line| line.starts_with("accept-encoding:") && line.contains("gzip"));
    log.lock().unwrap().push(path.clone());
    let mut reply = reply(&path);
    let mut head = format!("HTTP/1.1 {} X\r\nConnection: close\r\n", reply.status);
    if let Some(to) = &reply.location {
        head += &format!("Location: {to}\r\n");
    }
    if reply.gzip && accepts_gzip {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&reply.body).unwrap();
        reply.body = encoder.finish().unwrap();
        head += "Content-Encoding: gzip\r\n";
    }
    if reply.drip {
        head += "Content-Length: 100000\r\n";
    } else if reply.length {
        head += &format!("Content-Length: {}\r\n", reply.body.len());
    }
    // The client may hang up early; that is what some tests are about.
    let _ = stream.write_all(format!("{head}\r\n").as_bytes());
    if reply.drip {
        while stream.write_all(b"x").is_ok() {
            thread::sleep(Duration::from_millis(100));
        }
    } else {
        let _ = stream.write_all(&reply.body);
    }
}
