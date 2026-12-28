//! The real network side, against a server on this machine.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use common::server::{serve, Reply};
use gamedata::cdn::index_path;
use gamedata_client::{Error, Fetch, HttpFetch, HttpOptions};

fn quick(url: &str) -> HttpFetch {
    let options = HttpOptions { retry_wait: Duration::from_millis(1), ..HttpOptions::default() };
    HttpFetch::with_options(url, options).unwrap()
}

#[test]
fn only_https_or_this_machine_may_be_asked() {
    for allowed in ["https://luansilvadb.github.io/lol-diff/", "http://127.0.0.1:8000", "http://localhost/site"] {
        assert!(HttpFetch::new(allowed).is_ok(), "{allowed}");
    }
    let refused = [
        "http://luansilvadb.github.io/", "http://127.0.0.1.example.com/", "http://localhost.example.com/",
        "http://127.0.0.1@example.com/", "ftp://127.0.0.1/", "file:///c:/x", "luansilvadb.github.io",
    ];
    for url in refused {
        assert!(matches!(HttpFetch::new(url), Err(Error::Refused(_))), "{url}");
    }
}

#[test]
fn the_address_may_lack_its_last_slash() {
    let server = serve(|_| Reply::ok(b"ok"));
    quick(&format!("{}lol-diff", server.url)).fetch(&index_path(), 10).unwrap();
    assert_eq!(server.asked(), [format!("lol-diff/{}", index_path())]);
}

#[test]
fn gzip_is_undone_and_the_limit_counts_what_comes_out() {
    let server = serve(|_| Reply { gzip: true, ..Reply::ok(&[b'a'; 100_000]) });
    let site = quick(&server.url);
    assert_eq!(site.fetch("a", 100_000).unwrap(), [b'a'; 100_000]);
    // A few hundred bytes on the wire: the limit is on what they unpack to.
    assert!(matches!(site.fetch("a", 99_999), Err(Error::TooLarge { .. })));
}

#[test]
fn a_body_that_does_not_say_its_length_is_cut_at_the_limit() {
    let server = serve(|_| Reply { length: false, ..Reply::ok(&[b'a'; 1000]) });
    assert!(matches!(quick(&server.url).fetch("a", 10), Err(Error::TooLarge { .. })));
    assert_eq!(server.asked().len(), 1);
}

#[test]
fn server_errors_are_tried_again_and_a_missing_file_is_not() {
    let calls = AtomicUsize::new(0);
    let server = serve(move |path| match path {
        "flaky" if calls.fetch_add(1, Ordering::SeqCst) < 2 => Reply::status(503),
        "flaky" => Reply::ok(b"at last"),
        "down" => Reply::status(500),
        _ => Reply::status(404),
    });
    let site = quick(&server.url);
    assert_eq!(site.fetch("flaky", 10).unwrap(), b"at last");
    assert_eq!(server.asked().len(), 3);
    assert!(site.fetch("down", 10).is_err());
    assert_eq!(server.asked().len(), 3);
    let missing = site.fetch("missing", 10).unwrap_err().to_string();
    assert!(missing.contains("HTTP 404"), "{missing}");
    assert_eq!(server.asked().len(), 1);
}

#[test]
fn a_redirect_is_followed_only_inside_the_site() {
    let other = serve(|_| Reply::ok(b"somebody else"));
    let elsewhere = other.url.clone();
    let server = serve(move |path| match path {
        "moved" => Reply { location: Some("/here".into()), ..Reply::status(302) },
        "away" => Reply { location: Some(elsewhere.clone()), ..Reply::status(302) },
        "host" => Reply { location: Some("http://localhost:1/here".into()), ..Reply::status(301) },
        "loop" => Reply { location: Some("/loop".into()), ..Reply::status(302) },
        _ => Reply::ok(b"inside"),
    });
    let site = quick(&server.url);
    assert_eq!(site.fetch("moved", 100).unwrap(), b"inside");
    for path in ["away", "host", "loop"] {
        let error = site.fetch(path, 100).unwrap_err().to_string();
        assert!(error.contains("redirect refused"), "{path}: {error}");
    }
    assert!(other.asked().is_empty());
}

#[test]
fn a_server_that_drips_is_cut_off() {
    let server = serve(|_| Reply { drip: true, ..Reply::ok(b"") });
    let options = HttpOptions { timeout: Duration::from_millis(600), attempts: 1, ..HttpOptions::default() };
    let site = HttpFetch::with_options(&server.url, options).unwrap();
    let started = Instant::now();
    assert!(matches!(site.fetch("slow", 1_000_000), Err(Error::Download { .. })));
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
}

#[test]
fn only_silence_counts_as_being_offline() {
    let server = serve(|_| Reply { status: 404, ..Reply::ok(b"") });
    assert!(matches!(quick(&server.url).fetch("a", 10), Err(Error::Download { offline: false, .. })));

    // A port nobody listens on.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert!(matches!(quick(&format!("http://127.0.0.1:{closed}/")).fetch("a", 10), Err(Error::Download { offline: true, .. })));
}
