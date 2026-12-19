# Decyzje implementacyjne

Decyzje podjęte w trakcie implementacji, które doprecyzowują specyfikację albo od niej odchodzą.
Decyzje otwarte ze specyfikacji (O-01…O-13) są zapisywane tutaj po ich zamknięciu.

## DEV-01: crate'y `ups-ports` i `ups-testkit`

- **Status:** przyjęta (P0).
- **Kontekst:** §2.4 wymaga, by rdzeń nie wykonywał I/O samodzielnie, a §7.3 definiuje porty
  `BlobStore`, `HttpPort`, `RelayPort` i `Clock`. Tabela modułów §2.2 nie wskazuje, gdzie te porty
  leżą. Potrzebują ich moduły bez wzajemnych zależności (`ups-audit`, `ups-vault`, `ups-dbar`,
  `ups-credentials`), więc umieszczenie ich w którymkolwiek z nich wymusiłoby zależności
  niezgodne z §2.2.
- **Decyzja:**
  - Nowy crate `ups-ports` bez zależności zawiera porty I/O ogólnego użytku: `BlobStore`,
    `HttpPort`, `RelayPort`, `Clock` oraz wspólny typ błędu portów `PortError` (kody z §7.6
    pochodzące z platformy). Może od niego zależeć każdy moduł rdzenia poza `ups-crypto`.
  - Porty związane z konkretną dziedziną zostają w modułach wskazanych przez §2.2:
    `KeyProviderA`, `KeyProviderB` i `TokenSession` w `ups-keys`, `SignalSource` w `ups-dbar`.
  - Nowy crate `ups-testkit` zawiera programowe zamienniki portów do testów poziomów U i I
    (§10.3). Wolno go używać wyłącznie jako zależności deweloperskiej; pilnuje tego test
    architektury.
- **Konsekwencje:** tabela dozwolonych zależności w `core/arch-tests` zawiera oba crate'y.

## DEV-02: kształt portów asynchronicznych w Rust

- **Status:** przyjęta (P0).
- **Decyzja:**
  - Metody asynchroniczne portów mają postać `fn … -> impl Future<Output = …> + Send`.
    Implementacja może być zwykłym `async fn`, a rdzeń może być generyczny względem portów i
    działać na wielowątkowym executorze. Rdzeń nie zależy od żadnego runtime'u asynchronicznego.
  - `KeyProviderB.withSession(body)` z §7.3 jest wyrażone jako `open_session()`, które zwraca
    wartość `TokenSession`; czas życia tej wartości wyznacza czas sesji NFC (zamknięcie przy
    zwolnieniu). Reguła „wszystkie wywołania jednej operacji w jednej sesji” pozostaje bez zmian.
  - `BlobStore` jest synchroniczny, jak w §7.3.
  - `PinEntry` i `AuthContext` są nieprzezroczystymi uchwytami: rdzeń przekazuje je dalej, ale
    nie może odczytać PIN-u ani kontekstu uwierzytelnienia (§7.3, §2.4 pkt 2).
- **Do sprawdzenia w P0 (UniFFI):** czy UniFFI generuje z tych traitów interfejsy zwrotne
  (callback interfaces) implementowalne w Swifcie; jeśli nie, fasada `ups-ffi` dostarczy
  adaptery między traitami rdzenia a interfejsami UniFFI.

## DEV-03: `zeroize` jako jedyna zależność `SecretBytes`

- **Status:** przyjęta (P1).
- **Decyzja:** `SecretBytes` opakowuje `zeroize::Zeroizing<Vec<u8>>` zamiast własnego kodu z
  `unsafe`. Wersja jest przypięta dokładnie (`=1.9.1`) do najnowszej wersji objętej
  zaimportowanymi audytami `safe-to-deploy` w `cargo vet`. Podniesienie wersji wymaga audytu
  różnicy albo nowego importu.

## DEV-04: `unsafe` w `ups-ffi`

- **Status:** przyjęta (P0).
- **Kontekst:** kod generowany przez UniFFI z pliku UDL deklaruje granicę FFI
  (`#[unsafe(no_mangle)] extern "C"`) i musi leżeć w korzeniu crate'u. Lint `unsafe_code` zgłasza
  te deklaracje, a atrybut `allow` na wywołaniu makra nie działa, więc `#![deny(unsafe_code)]` na
  poziomie crate'u uniemożliwia kompilację.
- **Decyzja:** korzeń `ups-ffi` (`src/lib.rs`) zawiera wyłącznie deklaracje modułów, reeksporty i
  `uniffi::include_scaffolding!`. Każdy ręcznie pisany moduł zaczyna się od
  `#![forbid(unsafe_code)]`. Test architektury sprawdza obie reguły.

## DEV-05: licencja UniFFI i zaufani wydawcy w `cargo vet`

- **Status:** przyjęta (P0), licencja do potwierdzenia w analizie prawnej (O-08).
- **Decyzja:**
  - UniFFI (D-01) jest na licencji MPL-2.0 (copyleft na poziomie pliku). `cargo-deny` dopuszcza
    MPL-2.0 wyłącznie dla crate'ów `uniffi*`; dla pozostałych zależności obowiązuje lista
    licencji permisywnych.
  - Narzędzie `uniffi-bindgen` jest narzędziem budowania i ma w `cargo vet` kryterium
    `safe-to-run`; zależności wysyłane w aplikacji wymagają `safe-to-deploy`.
  - `cargo vet` ufa wydawcom, którym ufają jednocześnie Mozilla i Bytecode Alliance (m.in.
    dtolnay, epage, BurntSushi, sunfishcode, Manishearth, Darksonn, kennykerr, rust-lang-owner).
    Pozostałe nowe zależności mają wyjątki (`exemptions`) do audytu przed zamknięciem P9.
  - `syn` w wersji 2 obok 3 jest dopuszczony, bo wciąga go tylko `uniffi-bindgen` (przez `goblin`).
