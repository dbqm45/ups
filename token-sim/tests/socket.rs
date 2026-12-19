//! End-to-end over TCP: select the applet and read `authenticatorGetInfo`, as the iOS token
//! adapter will do over NFC.

// Test helpers: failures should abort the test loudly.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use ciborium::Value;
use token_sim::{Authenticator, Client, CtapCommand, CtapStatus, Profile, TokenConfig, serve};

fn start(profile: Profile) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let token = Arc::new(Mutex::new(Authenticator::new(TokenConfig::for_profile(
        profile,
    ))));
    thread::spawn(move || serve(listener, token));
    addr
}

fn get_info(client: &mut Client) -> Vec<(Value, Value)> {
    let reply = client.ctap(&[CtapCommand::GetInfo.byte()]).unwrap();
    assert_eq!(reply[0], CtapStatus::Ok.byte());
    match ciborium::from_reader(&reply[1..]).unwrap() {
        Value::Map(m) => m,
        other => panic!("not a map: {other:?}"),
    }
}

#[test]
fn get_info_over_tcp_after_selecting_the_applet() {
    let addr = start(Profile::Reference);
    let mut client = Client::connect(addr).unwrap();
    let selected = client.select_fido().unwrap();
    assert!(selected.is_ok());
    assert_eq!(selected.data, b"FIDO_2_0");

    let info = get_info(&mut client);
    let extensions = &info
        .iter()
        .find(|(k, _)| *k == Value::Integer(2.into()))
        .unwrap()
        .1;
    assert!(
        extensions
            .as_array()
            .unwrap()
            .contains(&Value::Text("hmac-secret".into()))
    );
}

#[test]
fn every_connection_is_a_new_session() {
    let addr = start(Profile::NoPin);
    let mut first = Client::connect(addr).unwrap();
    first.select_fido().unwrap();
    get_info(&mut first);
    drop(first);

    let mut second = Client::connect(addr).unwrap();
    let err = second.ctap(&[CtapCommand::GetInfo.byte()]).unwrap_err();
    assert!(err.to_string().contains("6985"), "{err}");
}
