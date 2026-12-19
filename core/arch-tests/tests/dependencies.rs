//! Dependency rules from spec sections 2.2, 2.4 and 4.4.

// Test helpers: a malformed `cargo metadata` should abort the test loudly.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use serde_json::Value;

/// Allowed internal dependencies of every core crate (spec section 2.2, plus `ups-ports` and
/// `ups-testkit`, see spec/decisions.md DEV-01).
const ALLOWED: &[(&str, &[&str])] = &[
    ("ups-ports", &[]),
    ("ups-crypto", &[]),
    ("ups-audit", &["ups-ports", "ups-crypto"]),
    ("ups-keys", &["ups-ports", "ups-crypto", "ups-audit"]),
    ("ups-vault", &["ups-ports", "ups-crypto", "ups-keys"]),
    ("ups-dbar", &["ups-ports", "ups-keys", "ups-audit"]),
    ("ups-policy", &["ups-ports", "ups-dbar"]),
    (
        "ups-credentials",
        &[
            "ups-ports",
            "ups-crypto",
            "ups-keys",
            "ups-vault",
            "ups-policy",
        ],
    ),
    (
        "ups-access",
        &["ups-ports", "ups-keys", "ups-vault", "ups-policy"],
    ),
    (
        "ups-recovery",
        &["ups-ports", "ups-crypto", "ups-keys", "ups-vault"],
    ),
    (
        "ups-ffi",
        &[
            "ups-ports",
            "ups-crypto",
            "ups-keys",
            "ups-vault",
            "ups-audit",
            "ups-policy",
            "ups-dbar",
            "ups-credentials",
            "ups-access",
            "ups-recovery",
        ],
    ),
    // Test doubles may implement any port, but nothing ships with them (see the test below).
    (
        "ups-testkit",
        &["ups-ports", "ups-crypto", "ups-keys", "ups-dbar"],
    ),
];

/// Crates that implement cryptographic primitives. Only `ups-crypto` may depend on them
/// directly (spec section 4.4, rule 1).
const CRYPTO_LIBRARIES: &[&str] = &[
    "aws-lc-rs",
    "aws-lc-sys",
    "ring",
    "openssl",
    "openssl-sys",
    "boring",
    "sha2",
    "sha3",
    "hmac",
    "hkdf",
    "aes",
    "aes-gcm",
    "chacha20poly1305",
    "ed25519-dalek",
    "x25519-dalek",
    "curve25519-dalek",
    "p256",
    "ecdsa",
    "ml-kem",
    "ml-dsa",
    "pqcrypto",
    "hpke",
    "hpke-rs",
    "libcrux",
];

/// Platform bindings. No core crate may pull them in, directly or transitively
/// (spec section 2.4, rule 1: the core imports nothing from the platform).
const PLATFORM_CRATES: &[&str] = &[
    "objc",
    "objc2",
    "block2",
    "core-foundation",
    "core-foundation-sys",
    "security-framework",
    "security-framework-sys",
    "jni",
    "jni-sys",
    "ndk",
    "ndk-sys",
    "android_logger",
];

/// Targets the core ships on; platform-specific dependencies are resolved for each of them.
const SHIPPING_TARGETS: &[&str] = &["aarch64-apple-ios", "aarch64-linux-android"];

struct Workspace {
    /// Workspace member name -> names of its direct normal (non-dev, non-build) dependencies.
    direct: BTreeMap<String, BTreeSet<String>>,
    /// Package name -> names of its normal dependencies, for every resolved package.
    resolved: BTreeMap<String, BTreeSet<String>>,
}

fn load_workspace() -> Workspace {
    load_workspace_for(None)
}

/// Reads `cargo metadata`, optionally resolving dependencies only for one target triple.
fn load_workspace_for(target: Option<&str>) -> Workspace {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut command = Command::new(cargo);
    command.args(["metadata", "--format-version", "1", "--locked"]);
    if let Some(target) = target {
        command.args(["--filter-platform", target]);
    }
    let output = command
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output()
        .expect("cargo metadata runs");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let meta: Value = serde_json::from_slice(&output.stdout).expect("cargo metadata is JSON");

    let members: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();

    let normal = |dep: &Value| dep["kind"].is_null();

    let mut direct = BTreeMap::new();
    for pkg in meta["packages"].as_array().unwrap() {
        if !members.contains(pkg["id"].as_str().unwrap()) {
            continue;
        }
        let deps = pkg["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| normal(d))
            .map(|d| d["name"].as_str().unwrap().to_owned())
            .collect();
        direct.insert(pkg["name"].as_str().unwrap().to_owned(), deps);
    }

    let id_to_name: BTreeMap<&str, &str> = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["id"].as_str().unwrap(), p["name"].as_str().unwrap()))
        .collect();
    let mut resolved: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for node in meta["resolve"]["nodes"].as_array().unwrap() {
        let name = id_to_name[node["id"].as_str().unwrap()].to_owned();
        let deps = node["deps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["dep_kinds"].as_array().unwrap().iter().any(normal))
            .map(|d| id_to_name[d["pkg"].as_str().unwrap()].to_owned());
        resolved.entry(name).or_default().extend(deps);
    }

    Workspace { direct, resolved }
}

fn allowed() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
    ALLOWED
        .iter()
        .map(|(k, v)| (*k, v.iter().copied().collect()))
        .collect()
}

fn transitive(ws: &Workspace, root: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![root.to_owned()];
    while let Some(name) = stack.pop() {
        for dep in ws.resolved.get(&name).into_iter().flatten() {
            if seen.insert(dep.clone()) {
                stack.push(dep.clone());
            }
        }
    }
    seen
}

#[test]
fn every_core_crate_has_a_rule() {
    let ws = load_workspace();
    let allowed = allowed();
    for name in ws
        .direct
        .keys()
        .filter(|n| n.starts_with("ups-") && *n != "ups-arch-tests")
    {
        assert!(
            allowed.contains_key(name.as_str()),
            "{name} has no entry in ALLOWED; add it together with the spec module table"
        );
    }
    for name in allowed.keys() {
        assert!(
            ws.direct.contains_key(*name),
            "{name} is listed in ALLOWED but not in the workspace"
        );
    }
}

#[test]
fn internal_dependencies_follow_the_module_table() {
    let ws = load_workspace();
    for (name, permitted) in allowed() {
        let internal: Vec<&String> = ws.direct[name]
            .iter()
            .filter(|d| d.starts_with("ups-"))
            .collect();
        for dep in internal {
            assert!(
                permitted.contains(dep.as_str()),
                "{name} must not depend on {dep} (spec section 2.2)"
            );
        }
    }
}

#[test]
fn nothing_depends_on_the_ffi_facade() {
    let ws = load_workspace();
    for (name, deps) in &ws.direct {
        assert!(
            !deps.contains("ups-ffi"),
            "{name} must not depend on ups-ffi (spec section 2.4)"
        );
    }
}

#[test]
fn test_doubles_are_never_a_normal_dependency() {
    let ws = load_workspace();
    for (name, deps) in &ws.direct {
        assert!(
            !deps.contains("ups-testkit"),
            "{name} depends on ups-testkit; use it only under [dev-dependencies]"
        );
    }
}

#[test]
fn only_ups_crypto_uses_crypto_libraries() {
    let ws = load_workspace();
    for (name, deps) in &ws.direct {
        if name == "ups-crypto" {
            continue;
        }
        for lib in CRYPTO_LIBRARIES {
            assert!(
                !deps.contains(*lib),
                "{name} depends on crypto library {lib}; only ups-crypto may (spec section 4.4)"
            );
        }
    }
}

#[test]
fn core_pulls_in_no_platform_bindings() {
    for target in SHIPPING_TARGETS {
        let ws = load_workspace_for(Some(target));
        for name in allowed().keys().filter(|n| **n != "ups-testkit") {
            let all = transitive(&ws, name);
            for platform in PLATFORM_CRATES {
                assert!(
                    !all.contains(*platform),
                    "{name} pulls in platform crate {platform} on {target} (spec section 2.4)"
                );
            }
        }
    }
}
