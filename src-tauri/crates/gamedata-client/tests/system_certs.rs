//! The certificates installed in the system are trusted besides the built-in ones, as an antivirus
//! that inspects HTTPS needs. The system store is stood in for by `SSL_CERT_FILE`, which is read
//! in its place: hence a test program of its own.

mod common;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::folder;
use gamedata_client::{Fetch, HttpFetch, HttpOptions};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::pki_types::PrivateKeyDer;

/// An authority nobody ships with, and an HTTPS server on this machine signed by it.
fn serve_with_own_authority() -> (String, String) {
    let authority_key = KeyPair::generate().unwrap();
    let mut authority = CertificateParams::new(Vec::new()).unwrap();
    authority.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let authority_pem = authority.self_signed(&authority_key).unwrap().pem();
    let issuer = Issuer::new(authority, authority_key);

    let key = KeyPair::generate().unwrap();
    let leaf = CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap().signed_by(&key, &issuer).unwrap();
    // Only a test server: the provider the client itself is built with is enough.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let builder = rustls::ServerConfig::builder_with_provider(provider).with_safe_default_protocol_versions().unwrap();
    let private = PrivateKeyDer::try_from(key.serialize_der()).unwrap();
    let config = Arc::new(builder.with_no_client_auth().with_single_cert(vec![leaf.der().clone()], private).unwrap());

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://127.0.0.1:{}/", listener.local_addr().unwrap().port());
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut socket = stream.unwrap();
            let mut session = rustls::ServerConnection::new(config.clone()).unwrap();
            let mut tls = rustls::Stream::new(&mut session, &mut socket);
            // A client that does not trust the certificate hangs up during the handshake.
            if tls.read(&mut [0; 4096]).is_ok() {
                let _ = tls.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
                session.send_close_notify();
                let _ = session.write_tls(&mut socket);
            }
        }
    });
    (url, authority_pem)
}

#[test]
fn a_certificate_of_the_system_store_is_trusted() {
    let (url, authority) = serve_with_own_authority();
    let options = HttpOptions { attempts: 1, timeout: Duration::from_secs(10), ..HttpOptions::default() };
    let ask = || HttpFetch::with_options(&url, options).unwrap().fetch("a", 10);
    assert!(ask().is_err(), "nothing vouches for the certificate yet");

    let file = folder("system-certs").join("authority.pem");
    std::fs::write(&file, authority).unwrap();
    std::env::set_var("SSL_CERT_FILE", &file);
    assert_eq!(ask().unwrap(), b"ok");
}
