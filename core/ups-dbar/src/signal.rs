//! Signal catalog (spec §8.1) and the `SignalSource` port (spec §7.3).
//!
//! Adapters only report signals; levels and actions are decided by the DBAR rules in the core.

use std::future::Future;

use ups_ports::Timestamp;

/// The two independent barriers (spec §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Barrier {
    /// Barrier A: the phone's Secure Enclave.
    A,
    /// Barrier B: the FIDO2 token.
    B,
}

macro_rules! signal_catalog {
    ($($variant:ident => $code:literal, $barrier:ident, $doc:literal;)+) => {
        /// Identifier of a signal from the catalog in spec §8.1.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum SignalId {
            $(#[doc = $doc] $variant,)+
        }

        impl SignalId {
            /// Every signal in the catalog, in spec order.
            pub const ALL: &'static [SignalId] = &[$(SignalId::$variant,)+];

            /// Spec identifier, e.g. `SIG-A-01`; used in the audit log and relay alarms.
            pub const fn code(self) -> &'static str {
                match self { $(SignalId::$variant => $code,)+ }
            }

            /// Barrier the signal is accounted to.
            pub const fn barrier(self) -> Barrier {
                match self { $(SignalId::$variant => Barrier::$barrier,)+ }
            }

            /// Parses a spec identifier such as `SIG-B-02`.
            pub fn from_code(code: &str) -> Option<Self> {
                match code { $($code => Some(SignalId::$variant),)+ _ => None }
            }
        }
    };
}

signal_catalog! {
    A01AuthFailures => "SIG-A-01", A, "5 failed user authentications in a row within 10 minutes.";
    A02BiometryChanged => "SIG-A-02", A, "Biometry set changed (`evaluatedPolicyDomainState` differs).";
    A03KeyUnusable => "SIG-A-03", A, "A barrier A key is unusable: deleted, or its public key differs from the registry.";
    A04Jailbreak => "SIG-A-04", A, "Jailbreak, injected library or attached debugger detected.";
    A05AppIntegrity => "SIG-A-05", A, "Unexpected app signature or team ID, or App Attest assertion rejected.";
    A06ScreenCapture => "SIG-A-06", A, "Screen recording or mirroring during confirmation, or a screenshot of the recovery kit.";
    A07AttestUnavailable => "SIG-A-07", A, "No fresh App Attest assertion available for rotation or issuance.";
    A08ChainBroken => "SIG-A-08", A, "Broken log or registry chain, bad vault header MAC or bad state file signature.";
    A09ClockBack => "SIG-A-09", A, "Clock moved back more than 10 minutes relative to the last log entry.";
    A10RepeatedDenials => "SIG-A-10", A, "3 denied class H operations within an hour.";
    A11NoSecureEnclave => "SIG-A-11", A, "Running in the simulator or on a device without a Secure Enclave.";
    A12OsTooOld => "SIG-A-12", A, "iOS version below the minimum from the rules file.";
    A13UserReportedLoss => "SIG-A-13", A, "User reports the phone lost or chooses \"This wasn't me\".";
    B01BadTokenSignature => "SIG-B-01", B, "Token signature invalid or made with a key other than K-B-CRED.";
    B02CounterRegression => "SIG-B-02", B, "`signCount` not greater than the last stored value.";
    B03PinRetriesDropped => "SIG-B-03", B, "Fewer PIN retries left than at last use, without a failed attempt in the app.";
    B04TokenUnused => "SIG-B-04", B, "Token unused for 30 days.";
    B05PinFailures => "SIG-B-05", B, "3 wrong token PINs in the app, or the PIN is blocked.";
    B06WrongSecret => "SIG-B-06", B, "S-B from the token does not decrypt the test record.";
    B07UserReportedLoss => "SIG-B-07", B, "User reports the token lost.";
    X01BadRulesFile => "SIG-X-01", A, "Invalid signature on the rules file.";
}

/// One observed signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    /// Which signal.
    pub id: SignalId,
    /// When the platform observed it.
    pub observed_at: Timestamp,
}

/// Callback receiving live signals.
pub type SignalSink = Box<dyn Fn(Signal) + Send + Sync>;

/// Integrity signal port (spec §7.3, `SignalSource`), implemented by `PlatformIntegrity`.
pub trait SignalSource: Send + Sync {
    /// Full read of the environment, at launch and at unlock.
    fn snapshot(&self) -> impl Future<Output = Vec<Signal>> + Send;

    /// Registers a callback for live events (screen capture, debugger attach, …).
    fn subscribe(&self, sink: SignalSink);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn catalog_matches_spec_section_8_1() {
        let codes: Vec<&str> = SignalId::ALL.iter().map(|s| s.code()).collect();
        let expected: Vec<String> = (1..=13)
            .map(|n| format!("SIG-A-{n:02}"))
            .chain((1..=7).map(|n| format!("SIG-B-{n:02}")))
            .chain(std::iter::once("SIG-X-01".to_owned()))
            .collect();
        assert_eq!(codes, expected);
    }

    #[test]
    fn codes_round_trip_and_are_unique() {
        let unique: BTreeSet<&str> = SignalId::ALL.iter().map(|s| s.code()).collect();
        assert_eq!(unique.len(), SignalId::ALL.len());
        for id in SignalId::ALL {
            assert_eq!(SignalId::from_code(id.code()), Some(*id));
        }
        assert_eq!(SignalId::from_code("SIG-A-99"), None);
    }

    #[test]
    fn barrier_follows_the_code_prefix_and_rules_file_counts_as_a() {
        for id in SignalId::ALL {
            let expected = if id.code().starts_with("SIG-B-") {
                Barrier::B
            } else {
                Barrier::A
            };
            assert_eq!(id.barrier(), expected, "{}", id.code());
        }
    }
}
