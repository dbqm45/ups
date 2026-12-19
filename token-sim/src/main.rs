//! `token-sim [--listen ADDR] [--profile reference|no-pin|no-hmac-secret]`
//!
//! Runs the simulated token on a TCP socket (default `127.0.0.1:7341`, reference profile).

use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use token_sim::{Authenticator, Profile, TokenConfig, serve};

const USAGE: &str = "usage: token-sim [--listen ADDR] [--profile reference|no-pin|no-hmac-secret]";

fn main() -> ExitCode {
    let mut listen = "127.0.0.1:7341".to_owned();
    let mut profile = Profile::Reference;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.next()) {
            ("--listen", Some(addr)) => listen = addr,
            ("--profile", Some(name)) => match Profile::from_name(&name) {
                Some(p) => profile = p,
                None => {
                    eprintln!("unknown profile {name:?}\n{USAGE}");
                    return ExitCode::FAILURE;
                }
            },
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    }

    let listener = match TcpListener::bind(&listen) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("token-sim: cannot listen on {listen}: {e}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!("token-sim listening on {listen} ({profile:?} profile)");
    let token = Arc::new(Mutex::new(Authenticator::new(TokenConfig::for_profile(
        profile,
    ))));
    match serve(listener, token) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("token-sim: {e}");
            ExitCode::FAILURE
        }
    }
}
