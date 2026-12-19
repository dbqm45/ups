//! Relay of sealed alarms and heartbeats to the companion device (spec §2.5, §8.5).
//!
//! Skeleton: only `GET /health` for now; protocol endpoints follow in their work packages.

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let router = ups_service_common::base_router("alarm-relay");
    match ups_service_common::run("alarm-relay", router).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("alarm-relay: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
