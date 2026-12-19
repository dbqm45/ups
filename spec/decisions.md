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
  adaptery między traitami rdzenia a interfejsami UniFFI. **Wynik:** DEV-09.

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

## DEV-06: stos usług testowych

- **Status:** przyjęta (P0); zamyka punkt planu „wybrać stos usług”.
- **Decyzja:**
  - Usługi testowe są w Rust (axum, tokio, rustls), w osobnym workspace `services/`. Mogą później
    korzystać z typów rdzenia (np. formatów SD-JWT, `HybridSignature`) przez zależności ścieżkowe,
    a ich zależności nie wpływają na `Cargo.lock` ani audyty rdzenia.
  - TLS kończy się w procesie usługi: rustls z dostawcą aws-lc-rs, wyłącznie TLS 1.3 (A-16,
    TA-46). Domyślne grupy wymiany kluczy tego dostawcy obejmują hybrydową X25519MLKEM768;
    jej faktyczne uzgadnianie z `URLSession` sprawdza TA-52.
  - Certyfikaty wystawia lokalny testowy CA (`services/scripts/gen-certs.sh`), nigdy
    commitowany. Aplikacja przypina certyfikaty usług testowych (§2.3).
  - Jeden obraz Dockera zawiera cztery usługi; `docker-compose.yml` wybiera binarkę.
    Argument `BASE_REGISTRY` pozwala budować przez mirror rejestru.
  - Usługi sprawdza `cargo-deny` z tą samą polityką licencji i źródeł co rdzeń; duplikaty
    wersji są tylko ostrzeżeniem. `cargo vet` nie obejmuje usług, bo nie trafiają do aplikacji.

## DEV-07: transport token-sim

- **Status:** przyjęta (P0); doprecyzowuje §7.4.
- **Decyzja:**
  - `token-sim` jest osobnym workspace (jak `services/`), więc jego zależności nie trafiają do
    `Cargo.lock` ani audytów rdzenia; sprawdza go `cargo-deny` z polityką rdzenia.
  - Symulator mówi tym samym protokołem co token NFC: APDU ISO 7816-4 (SELECT AID FIDO
    `A0000006472F0001` → `FIDO_2_0`, NFCCTAP_MSG `80 10`) z CTAP 2.1 w CBOR. Dzięki temu
    ramkowanie CTAP w APDU w rdzeniu (P4) jest testowane bez zmian względem prawdziwego tokena.
  - APDU przesyłane są przez TCP w ramkach z 4-bajtową długością (big-endian), limit 65544 B.
    Jedno połączenie odpowiada jednej sesji NFC; wybór apletu nie przeżywa rozłączenia.
  - Szkielet obsługuje tylko `authenticatorGetInfo` z profilami `reference`, `no-pin`,
    `no-hmac-secret`. Łańcuchowanie APDU, GET RESPONSE i NFCCTAP_GETRESPONSE dochodzą w P4,
    gdy pojawią się odpowiedzi dłuższe niż jedna ramka.

## DEV-08: pokrycie gałęzi na przypiętym nightly

- **Status:** przyjęta (P0); dotyczy celu 90% z §11.5.
- **Decyzja:**
  - Pokrycie gałęzi (`-C instrument-coverage` z gałęziami) jest w rustc niestabilne, więc tylko
    job pokrycia używa przypiętego nightly (`scripts/coverage.sh`, zmienna `COVERAGE_TOOLCHAIN`)
    i `cargo-llvm-cov`. Kompilacja, testy, clippy i artefakty nadal używają stabilnego 1.97.0.
  - Próg 90% gałęzi obowiązuje łącznie dla `ups-crypto`, `ups-policy` i `ups-dbar` od teraz;
    gdy w tych crate'ach nie ma jeszcze gałęzi, sprawdzenie przechodzi. Raport lcov jest
    artefaktem joba.
  - Datę nightly podnosimy świadomie, osobnym PR.
  - Z metryki wyłączony jest tylko shim AWS-LC `ups-crypto/src/aws_lc_ext.rs`: jego pozostałe
    gałęzie to awarie alokacji i biblioteki, których testy nie wywołają; weryfikują go wektory
    ACVP (DEV-10). Każde kolejne wyłączenie wymaga wpisu tutaj.

## DEV-09: porty platformy przez obce traity UniFFI

- **Status:** przyjęta (P0); zamyka pytanie z DEV-02.
- **Sprawdzenie:** prototyp `core/tools/ffi-probe` (nigdy nie trafia do aplikacji) deklaruje w
  UDL obce traity (`[Trait, WithForeign]`) dla portu synchronicznego (`BlobStore`),
  asynchronicznego (`HttpPort`) i sesji tokena (kształt `open_session`). Implementacje w Pythonie
  i w Swifcie 6 (CI na Linuksie, `scripts/check-ffi-probe.sh`) są wołane przez adaptery
  rdzenia. Działają: wartości zwrotne, błędy w obu kierunkach, wywołania współbieżne, a
  zwolnienie sesji przez rdzeń uruchamia `deinit` obiektu Swift.
- **Wnioski:**
  - Traitów rdzenia nie da się wystawić bezpośrednio: są generyczne (`impl Future`, typy
    skojarzone) i używają typów rdzenia bez konwerterów FFI. Fasada `ups-ffi` definiuje więc
    obce traity w UDL z typami FFI, a w Rust adaptery `Foreign*`, które implementują traity
    rdzenia. Rdzeń pozostaje generyczny i nie zna UniFFI.
  - Obiekty `Future` zwracane przez obce metody asynchroniczne są `Send`, więc
    adaptery spełniają wymaganie DEV-02. Swift dostaje protokoły `async throws` i `Sendable`.
  - Trait w Rust deklaruje się ręcznie z `#[uniffi::trait_interface]`, a trait z metodami
    asynchronicznymi także z `#[async_trait::async_trait]` (bezpośrednia zależność `async-trait`,
    już obecna w drzewie przez UniFFI).
  - Błąd rzucany przez platformę musi być wyliczeniem z polami (`[Error] interface`) i
    implementować `From<UnexpectedUniFFICallbackError>`; nieoczekiwany wyjątek adaptera staje się
    błędem `INTERNAL`.
  - **Ograniczenie UniFFI 0.33:** obca metoda asynchroniczna nie może zwrócić obcego obiektu
    (zarówno z UDL, jak i z makr proceduralnych kompilacja kończy się błędem „not general
    enough”). Dlatego `KeyProviderB.open_session` na granicy FFI jest synchroniczne i zwraca
    obiekt sesji (wyświetla arkusz NFC), a czekanie na token to asynchroniczne `connect()` sesji.
    Adapter w Rust łączy oba kroki, więc trait rdzenia z DEV-02 się nie zmienia.
  - Kod generowany do korzenia crate'u pisze pełne ścieżki, więc korzeń fasady potrzebuje
    `#![allow(unused_qualifications)]` (atrybut na wywołaniu makra nie działa, jak w DEV-04).

## DEV-10: `aws-lc-rs` jako biblioteka profilu UPS-MVP-1 i jej luki

- **Status:** przyjęta (P1, D-09). Luki 1 i 2 uzupełnia wariant A (decyzja właściciela
  projektu); do potwierdzenia przez kryptografa (§4.5).
- **Decyzja:** `ups-crypto` zależy od `aws-lc-rs =1.20.0` (backend `aws-lc-sys 0.48.0`, bez
  wariantu FIPS, bez funkcji `unstable`). Tylko `ups-crypto` może z niej korzystać (test
  architektury). Wersja jest przypięta dokładnie; podniesienie to osobny PR z ponownym
  sprawdzeniem wektorów. `aws-lc-rs` i `aws-lc-sys` są w `cargo vet` wyjątkami do audytu przed
  zamknięciem P9 (jak w DEV-05).
- **Dostępne w bezpiecznym API** (`core/ups-crypto/tests/library_availability.rs`):
  SHA-256, SHA3-256, HKDF-SHA-256, AES-256-GCM, Ed25519 (także z ziarna), ECDSA P-256/SHA-256,
  X25519 (także z bajtów klucza prywatnego), ML-KEM-768 (klucze losowe, import surowych kluczy,
  enkapsulacja, dekapsulacja), ML-DSA-65 (także z 32-bajtowego ziarna, kontekst FIPS 204).
  Rozmiary kluczy, szyfrogramów i podpisów zgadzają się z FIPS 203/204.
- **Luki:**
  1. **ML-KEM-768 z ziarna `(d, z)`** (`KeyGen_internal`, FIPS 203): brak w bezpiecznym API.
     Potrzebne do X-Wing (klucz prywatny to 32-bajtowe ziarno), do deterministycznej pary
     K-BACKUP z RRS (§3.2) i do wektorów ACVP `keyGen`.
  2. **SHAKE256**: brak w bezpiecznym API. Potrzebne do rozwinięcia ziarna X-Wing.
  3. **Podpis ML-DSA tylko randomizowany** (wariant „hedged”). Wektory ACVP `sigGen`
     deterministycznego wariantu nie dadzą się odtworzyć; TA-01 dla ML-DSA opiera się na
     wektorach `keyGen` (przez `from_seed`) i `sigVer`. Specyfikacja nie wymaga podpisu
     deterministycznego, więc to nie jest luka funkcjonalna.
  4. **X-Wing i HPKE z KEM X-Wing** nie istnieją w `aws-lc-rs`. Zostaną złożone w `ups-crypto`
     z prymitywów biblioteki według specyfikacji X-Wing i RFC 9180, z ich wektorami (§4.4 pkt 1
     dopuszcza konstrukcje wyłącznie w `ups-crypto`).
- **Warianty uzupełnienia luk 1 i 2:**
  - **A.** Cienka warstwa `unsafe` nad `aws-lc-sys` (`EVP_PKEY_keygen_deterministic`,
    `EVP_shake256`, razem kilkadziesiąt linii) w osobnym małym crate, objęta testami KAT i
    wyjątkiem w teście architektury. Wszystkie prymitywy pochodzą z AWS-LC.
  - **B.** `sha3` i `ml-kem` z RustCrypto (czysty Rust, bez `unsafe`) tylko do wyprowadzenia
    kluczy z ziarna; wynikowe surowe klucze są importowane do `aws-lc-rs`, który wykonuje
    enkapsulację i dekapsulację. Dwie implementacje ML-KEM w aplikacji; `ml-kem` nie ma
    publicznego audytu.
  - **C.** Zgłoszenie do `aws-lc-rs` (publiczne `from_seed` dla ML-KEM i SHAKE) i tymczasowo A
    albo B, usuwane po wydaniu.
- **Rekomendacja:** C z A jako stanem przejściowym.
- **Realizacja wariantu A:**
  - Moduł `core/ups-crypto/src/aws_lc_ext.rs` (zamiast osobnego crate'u: `ups-crypto` już ma
    `deny(unsafe_code)` właśnie po to, by FFI do biblioteki mogło dostać zgodę lokalnie). Test
    architektury pilnuje, że żaden inny plik `ups-crypto` nie zawiera `unsafe`.
  - `ml_kem_768_keypair_from_seed(d || z)` przez `EVP_PKEY_keygen_deterministic` oraz
    `shake256` przez `EVP_DigestInit_ex(EVP_shake256)` i `EVP_DigestFinalXOF`. Obiekty AWS-LC
    mają strażników zwalniających je na każdej ścieżce; AWS-LC zeruje pamięć w `OPENSSL_free`,
    a klucz dekapsulacji trafia od razu do `SecretBytes`.
  - `aws-lc-sys =0.48.0` jest bezpośrednią zależnością `ups-crypto` w tej samej wersji, którą
    linkuje `aws-lc-rs`. `EVP_PKEY_keygen_deterministic` jest w bibliotece na każdym targecie,
    ale `aws-lc-sys` deklaruje ją tylko w zestawie `all-bindings`, który nie ma gotowych
    deklaracji dla iOS. Moduł deklaruje więc tę jedną funkcję sam, według nagłówka
    `kem_deterministic_api.h`, z nazwą symbolu z prefiksem wersji; zmiana wersji
    `aws-lc-sys` kończy się błędem linkowania, a nie wywołaniem innej funkcji.
  - Testy KAT: wszystkie 25 przypadków ACVP ML-KEM-768 `keyGen` (potwierdza kolejność
    `d || z`) i 60 przypadków ACVP SHAKE-256 (`spec/test-vectors/acvp/`). Klucze z ziarna
    importują się do `aws-lc-rs` i działają z jego enkapsulacją i dekapsulacją.
  - Gałęzie obsługujące awarie alokacji i biblioteki nie dają się wywołać w testach, więc ten
    plik nie wchodzi do progu pokrycia gałęzi (DEV-08).
