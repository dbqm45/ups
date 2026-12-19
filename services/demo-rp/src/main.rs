//! Service with passkey sign-in and account rebinding after recovery (spec §2.5, F5).
//!
//! Skeleton: only `GET /health` for now; protocol endpoints follow in their work packages.

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let router = ups_service_common::base_router("demo-rp");
    match ups_service_common::run("demo-rp", router).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("demo-rp: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
