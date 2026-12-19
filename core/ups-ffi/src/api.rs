//! Facade functions exported through `src/ups.udl`.

#![forbid(unsafe_code)]

/// Version of the facade contract (spec §7, `api_version = 1`). Bumped on every incompatible
/// change of `src/ups.udl`.
pub const API_VERSION: u32 = 1;

/// Returns [`API_VERSION`]; the first call every platform makes.
pub fn api_version() -> u32 {
    API_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_version_is_one() {
        assert_eq!(api_version(), 1);
    }
}
