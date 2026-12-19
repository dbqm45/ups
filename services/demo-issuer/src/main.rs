//! Issuer of the "Demo PID" SD-JWT VC over OpenID4VCI, with a status list (spec §2.5, F3).
//!
//! Skeleton: only `GET /health` for now; protocol endpoints follow in their work packages.

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let router = ups_service_common::base_router("demo-issuer");
    match ups_service_common::run("demo-issuer", router).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("demo-issuer: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
