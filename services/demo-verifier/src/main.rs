//! Relying party checking age_over_18 over OpenID4VP (spec §2.5, F4).
//!
//! Skeleton: only `GET /health` for now; protocol endpoints follow in their work packages.

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let router = ups_service_common::base_router("demo-verifier");
    match ups_service_common::run("demo-verifier", router).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("demo-verifier: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
