# UPS — plan realizacji MVP (wariant iOS)

Plan wynika ze specyfikacji „UPS — specyfikacja techniczna MVP (wariant iOS)” z 19.12.2026.
Numery w nawiasach odsyłają do jej sekcji (§), decyzji (D-, O-), sygnałów (SIG-), scenariuszy (A-)
i testów akceptacyjnych (TA-). Kolejność pakietów P0–P9 odpowiada §12.1.

## Jak czytać i aktualizować ten plan

- `[ ]` — do zrobienia, `[x]` — zrobione (scalone do `main`, testy przechodzą).
- Każdy punkt to jedna mała, samodzielnie weryfikowalna zmiana: po jej scaleniu projekt ma coś,
  czego wcześniej nie miał (działający kod z testem, dokument, decyzję albo narzędzie).
- Oznaczenia środowiska:
  - bez oznaczenia — da się zrobić i przetestować na Linuksie (rdzeń Rust, usługi, CI),
  - **[mac]** — wymaga macOS i Xcode (kompilacja iOS, symulator),
  - **[dev]** — wymaga fizycznego iPhone’a z iOS 26 i NFC oraz prawdziwego tokena FIDO2,
  - **[ext]** — wymaga osoby spoza zespołu programistów (kryptograf, prawnik, UX, audytor).
- Zamknięcie pakietu = wszystkie jego punkty `[x]` i zaliczone testy wymienione w nagłówku.
- Repozytorium, kod i interfejs są po angielsku (D-12, §2.6); po polsku zostają specyfikacja
  w `spec/` i ten plan.

---

## Etap 0 — decyzje otwarte (§12.2)

Wymagane przed startem implementacji danego obszaru; O-12 blokuje P1.

- [ ] O-12: potwierdzić u źródła aktualne wersje OpenID4VCI, OpenID4VP (DCQL), SD-JWT VC, RFC 9901, CTAP 2.1, X-Wing, HPKE; zapisać w `spec/references.md`
- [ ] O-12: potwierdzić nazwy API iOS 26 (`SecureEnclave.MLKEM768`, `SecureEnclave.MLDSA65`, `ASCredentialProviderViewController`, `NFCTagReaderSession`, App Attest, klasy ochrony plików) i dopisać do `spec/references.md`
- [ ] O-09: wybrać dwa referencyjne modele iPhone’a (w tym najstarszy wspierany) i zapisać w `spec/devices.md`
- [ ] O-04: wybrać dwa referencyjne modele tokenów FIDO2 (NFC, hmac-secret, PIN/UV 2) i zapisać w `spec/devices.md`
- [ ] O-10: wybrać licencję i dodać plik `LICENSE`
- [ ] O-10: ustalić właściciela konta Apple Developer (konto organizacji) i opisać ceremonię kluczy K-REL w `spec/release-keys.md` **[ext]**
- [ ] O-01/O-02: przekazać kryptografowi pakiet do przeglądu (opakowanie S-A, X-Wing, poziomy parametrów, podział rdzeń/CryptoKit) **[ext]**
- [ ] O-05: zapisać decyzję o zakresie App Attest (tylko aplikacja główna) w `spec/decisions.md`
- [ ] O-06: zapisać decyzję o miejscu pakietu kopii (ręczny eksport do Pliki) w `spec/decisions.md`
- [ ] O-07: zapisać decyzję o postaci zestawu recovery (QR + Base32, bez hasła w MVP) w `spec/decisions.md`
- [ ] O-11: zapisać decyzje dostępności (kod zamiast biometrii, urządzenie towarzyszące opcjonalne) w `spec/decisions.md`
- [ ] O-13: zapisać decyzję o powiadomieniach dla urządzenia towarzyszącego (push bez treści + odpytywanie) w `spec/decisions.md`
- [ ] O-08: zlecić analizę prawną (RODO, EUDI, eksport kryptografii, App Store) **[ext]**

---

## P0 — repozytorium, CI, szkielety (§12.1)

Zamyka: kompilacja rdzenia na iOS i Androida.

### Repozytorium i dokumentacja

- [x] Plan realizacji w `docs/plan.md`
- [x] Zastąpić `README.md` opisem projektu, statusem („tylko usługi testowe, przed audytem”, §1) i odnośnikiem do planu
- [x] Utworzyć katalogi z §2.1 (`core/`, `ios/`, `android/`, `services/`, `token-sim/`, `spec/`, `tests/`) z plikiem `README.md` opisującym rolę każdego
- [ ] Dodać specyfikację do `spec/` (decyzja: czy publikować w publicznym repozytorium)
- [x] Dodać `.gitignore` (Rust `target/`, Xcode `DerivedData/`, `*.xcuserstate`, Gradle, Node/Python usług)
- [x] Dodać `.editorconfig` i `rustfmt.toml`
- [x] Dodać `CLAUDE.md` z zasadami pracy (PR do `main`, Conventional Commits, język kodu)
- [x] Dodać `CONTRIBUTING.md` z regułami D-12 (angielski w kodzie) i §2.4 (kierunek zależności, brak sekretów w logach)

### Workspace Rust

- [x] Utworzyć workspace `core/Cargo.toml` z przypiętą wersją toolchaina (`rust-toolchain.toml`)
- [x] Dodać puste crate’y `ups-crypto`, `ups-keys`, `ups-vault`, `ups-audit`, `ups-policy`, `ups-dbar`, `ups-credentials`, `ups-access`, `ups-recovery`, `ups-ffi` z zależnościami zgodnymi z tabelą §2.2
- [x] Dodać test architektury: żaden crate rdzenia nie zależy od crate’ów spoza dozwolonej listy (§2.4 pkt 1)
- [x] Ustawić `#![forbid(unsafe_code)]` we wszystkich crate’ach poza `ups-ffi` i `ups-crypto`
- [x] Skonfigurować `clippy` z `-D warnings` dla całego workspace’u

### Łańcuch dostaw (§2.4 pkt 8)

- [x] Przypiąć akcje GitHub do pełnych SHA commitów (Dependabot proponuje aktualizacje)
- [x] Workflow CI: `cargo-deny` i `cargo-vet`
- [x] Dodać `cargo-deny` (licencje, znane podatności, zakaz duplikatów) z konfiguracją `deny.toml`
- [x] Dodać `cargo-vet` z początkowym zestawem audytów (importy: Mozilla, Google, Bytecode Alliance)
- [x] Zapewnić odtwarzalną kompilację rdzenia (`Cargo.lock` w repozytorium, `--locked`, sprawdzenie dwóch kompilacji tej samej rewizji w CI)

### CI

- [x] Workflow CI: `fmt`, `clippy`, `test` dla `core/` na Linuksie
- [x] Automatyczne wersjonowanie (release-please): PR wydania z podbiciem wersji (`version.txt`) i `CHANGELOG.md`; scalenie tworzy tag `vX.Y.Z` i release
- [x] Workflow CI: sprawdzanie Conventional Commits w każdym PR (`scripts/check-commits.sh`) i w tytule PR (scalanie przez squash)
- [x] Włączyć w ustawieniach repozytorium „Allow GitHub Actions to create and approve pull requests” (wymagane przez release-please)
- [x] Workflow CI: kompilacja rdzenia na target Androida (`aarch64-linux-android`) przez `cargo-ndk`
- [ ] Workflow CI: kompilacja rdzenia na targety iOS (`aarch64-apple-ios`, `aarch64-apple-ios-sim`) na runnerze macOS **[mac]**
- [x] Workflow CI: raport pokrycia gałęzi dla `ups-crypto`, `ups-policy`, `ups-dbar` (cel 90% z §11.5)

### UniFFI

- [x] Dodać UniFFI do `ups-ffi` z plikiem UDL i jedną funkcją `api_version() -> u32` zwracającą `1` (§7)
- [x] Wygenerować powiązania Swift skryptem `scripts/gen-bindings.sh`
- [x] Wygenerować powiązania Kotlin (szkielet Androida, §1.2)
- [x] Test dymny w CI: wywołanie `api_version()` przez wygenerowane powiązania Python i C ABI biblioteki (`scripts/check-ffi.sh`)
- [x] Sprawdzić, czy traity portów da się wystawić jako interfejsy zwrotne UniFFI (DEV-02)
- [ ] Zbudować `UpsCore.xcframework` skryptem `scripts/build-xcframework.sh` **[mac]**
- [ ] Wariant rdzenia z ograniczonymi funkcjami (feature flags) dla rozszerzenia passkeys (§2.4 pkt 6)

### Projekt iOS

- [ ] Projekt Xcode z targetem `App` (SwiftUI, iOS 26, wymagane NFC) wywołującym `api_version()` **[mac]**
- [ ] Target `CredentialProviderExt` (pusty `ASCredentialProviderViewController`) **[mac]**
- [ ] Wspólna App Group i grupa dostępu Keychain dla aplikacji i rozszerzenia **[mac]**
- [ ] Pakiety Swift `PlatformSecureEnclave`, `PlatformToken`, `PlatformIntegrity`, `Transport`, `Storage` (puste) z przypiętymi wersjami zależności **[mac]**
- [ ] String Catalog i reguła lint zakazująca literałów tekstowych w widokach (§2.6 pkt 4) **[mac]**
- [ ] Workflow CI: kompilacja i testy jednostkowe aplikacji w symulatorze **[mac]**

### Porty i zamienniki

- [x] Zdefiniować w Rust traity portów z §7.3: `KeyProviderA`, `KeyProviderB`/`TokenSession`, `SignalSource`, `HttpPort`, `RelayPort`, `BlobStore`, `Clock`
- [ ] Programowy `KeyProviderA` (P-256, ML-KEM-768, ML-DSA-65 w pamięci) do testów I — wymaga prymitywów z P1
- [x] Programowy `HttpPort` i `RelayPort` (odpowiedzi skryptowane, rejestrowanie ruchu dla TA-17)
- [x] `BlobStore` w pamięci i na dysku (zapis atomowy) do testów
- [x] `Clock` sterowany z testu (przyspieszanie czasu dla TA-24, TA-42)
- [x] `SignalSource` z wstrzykiwaniem sygnałów

### token-sim (szkielet)

- [x] Crate `token-sim` nasłuchujący na gnieździe lokalnym z ramkowaniem CTAP
- [x] `authenticatorGetInfo` zwracający konfigurowalne wersje, rozszerzenia i opcje

### Usługi testowe (szkielety)

- [x] Wybrać stos usług (Rust/axum/rustls, osobny workspace — DEV-06) i zapisać w `spec/decisions.md`
- [x] Szkielety `demo-issuer`, `demo-verifier`, `demo-rp`, `alarm-relay` z endpointem `/health`
- [x] `docker-compose.yml` uruchamiający wszystkie usługi z TLS 1.3 i lokalnym CA
- [x] Workflow CI: kompilacja obrazów i test `/health` każdej usługi

### Prototypy ryzyk (O-03)

- [ ] Prototyp: tworzenie, podpis i dekapsulacja kluczami `SecureEnclave.MLKEM768` / `MLDSA65` z `SecAccessControl` na urządzeniu referencyjnym; zmierzyć czasy **[dev]**
- [ ] Prototyp: użycie tego samego klucza Secure Enclave z aplikacji i z rozszerzenia **[dev]**
- [ ] Zapisać wynik O-03 (sprzętowy czy awaryjny programowy K-A-PQ) w `spec/decisions.md`

---

## P1 — `ups-crypto`: profil UPS-MVP-1 (§4)

Zamyka: TA-01, TA-02, TA-08.

### Fundament

- [x] Wybrać i przypiąć bibliotekę (D-09: `aws-lc-rs`); sprawdzić dostępność ML-KEM-768, ML-DSA-65, X25519, Ed25519, P-256 i opisać luki w `spec/decisions.md` (DEV-10)
- [x] Uzupełnić luki DEV-10: ML-KEM-768 z ziarna `(d, z)` i SHAKE256 (wariant A, wektory ACVP)
- [x] Typ `SecretBytes`: zerowanie przy zwolnieniu, brak `Debug`/`Display`/`Serialize` (§4.4 pkt 5) + test kompilacji negatywnej
- [ ] Port losowości (`Rng`) wstrzykiwany do funkcji, z deterministyczną implementacją do testów (§2.4 pkt 3)
- [ ] Stała `PROFILE_ID = "UPS-MVP-1"` i odrzucanie nieznanego `profile_id`/`format_version` (§4.4 pkt 2)

### Prymitywy (każdy z wektorami KAT — TA-01)

- [ ] SHA-256 z wektorami FIPS 180-4
- [ ] HKDF-SHA-256 z wektorami RFC 5869
- [ ] AES-256-GCM (nonce 96 bitów, AAD) z wektorami SP 800-38D
- [ ] Ed25519 z wektorami RFC 8032
- [ ] ECDSA P-256 / SHA-256: weryfikacja (podpisy sprzętowe) z wektorami
- [ ] ML-KEM-768 z wektorami ACVP
- [ ] ML-DSA-65 z wektorami ACVP
- [ ] X-Wing KEM (X25519 + ML-KEM-768) z wektorami ze specyfikacji X-Wing
- [ ] HPKE base mode (KEM = X-Wing, HKDF-SHA-256, AES-256-GCM) z wektorami RFC 9180 dla części wspólnej

### Konstrukcje UPS

- [ ] Kodowanie `sig_input` (`"UPS/v1/sig"`, długości, purpose) z testami jednoznaczności (§4.2)
- [ ] `HybridSignature` ES256+ML-DSA-65: weryfikacja wymagająca obu składników
- [ ] `HybridSignature` Ed25519+ML-DSA-65: generowanie i weryfikacja
- [ ] TA-02: odrzucenie podpisu z jednym poprawnym składnikiem i podpisu z innym `purpose`
- [ ] Wyprowadzanie kluczy z §3.2: `K-VAULT-D`, `K-VAULT-H`, `K-REC(level,id)`, `K-LOG` z wektorami własnymi w `spec/test-vectors/`
- [ ] Opakowanie S-A (§3.2, D-07): enkapsulacja do kluczy publicznych K-A-WRAP i `KEK` przez HKDF
- [ ] Rozpakowanie S-A z sekretów `ss_c`, `ss_pq` dostarczonych przez port
- [ ] Shamir 2 z 3 nad GF(2^8): podział 32 bajtów i odtworzenie (§9.1)
- [ ] TA-29: odtworzenie z par 1+2, 1+3, 2+3 i test statystyczny niezależności pojedynczego udziału
- [ ] Deterministyczne wyprowadzanie par `K-BACKUP` (X-Wing) i `K-REG-REC`/`K-REBIND` (hybryda) z ziarna (§3.2)

### Formaty (§4.3)

- [ ] Kanoniczny CBOR (deterministyczny) — wybór biblioteki i testy kanoniczności
- [ ] Format `Record` z AAD i serializacją
- [ ] Format `SealedBox` (konteksty `backup`, `alarm`; info HPKE)
- [ ] TA-08: zmiana jednego bajtu rekordu, AAD, szyfrogramu opakowania → `INTEGRITY_FAILED`
- [ ] Cel fuzzingu `cargo-fuzz` dla parserów `Record` i `SealedBox`

### Zgodność z CryptoKit

- [ ] Wektory wymiany rdzeń ↔ CryptoKit w `spec/test-vectors/interop/` (generowane po stronie Rust)
- [ ] Test Swift: CryptoKit odszyfrowuje/weryfikuje dane z rdzenia (X-Wing, HPKE, ML-DSA, ML-KEM) **[mac]**
- [ ] Test Swift: rdzeń weryfikuje dane z CryptoKit (odwrotny kierunek) **[mac]**
- [ ] TA-01 na urządzeniu referencyjnym **[dev]**
- [ ] Zatwierdzenie profilu przez kryptografa (§4.5) **[ext]**

---

## P2 — `ups-keys`, bariera A, App Attest, rejestr kluczy (§3)

Zamyka: TA-03, TA-04, TA-05.

### Rejestr kluczy (§3.5)

- [ ] Typ `KeyStatement` z kanoniczną serializacją i `prev_hash`
- [ ] Dopisywanie do `registry.log` z kontrolą `seq` i `prev_hash`
- [ ] Tabela wymaganych podpisów dla każdego typu oświadczenia (§3.5) jako czysta funkcja
- [ ] Maszyna stanów klucza `PENDING → ACTIVE → SUSPENDED → ACTIVE | REVOKED`
- [ ] Wyliczanie zbioru aktualnie zaufanych kluczy z całego rejestru
- [ ] TA-05: odrzucenie oświadczeń z brakującym podpisem, złym `prev_hash`, powtórzonym `seq`
- [ ] Cel fuzzingu dla `KeyStatement`

### Model kluczy

- [ ] `KeyHandle`, `KeySpec`, `KeyInfo` i katalog kluczy z §3.1 jako typy
- [ ] Generowanie zestawu kluczy bariery A przez port (`K-A-WRAP`, `K-A-SIG`, `K-A-PQ`, `K-A-STATE`, `K-A-HB`)
- [ ] Podpis bariery A jako para K-A-SIG + K-A-PQ nad `sig_input`
- [ ] Oświadczenie `GENESIS` z atestacją i weryfikacją
- [ ] TA-04 (część U): K-VAULT-H zależy od S-B, K-VAULT-D nie; przegląd ścieżek wyprowadzania

### Adapter `PlatformSecureEnclave` **[mac]**

- [ ] `generate` dla P-256, ML-KEM-768, ML-DSA-65 z `SecAccessControl` (`.privateKeyUsage`, `.userPresence`, `WhenPasscodeSetThisDeviceOnly`)
- [ ] `generate` dla K-A-STATE i K-A-HB (`AfterFirstUnlockThisDeviceOnly`, bez `.userPresence`)
- [ ] Zapis `dataRepresentation` w Keychain (wspólna grupa, bez iCloud)
- [ ] `beginAuth`: jeden `LAContext` na operację, bez ponownego użycia uwierzytelnienia
- [ ] `sign`, `agree`, `decapsulate`, `publicKey`, `info`, `delete`
- [ ] Odczyt i porównanie `evaluatedPolicyDomainState` (wejście dla SIG-A-02)
- [ ] Wykrycie braku kodu blokady → `PASSCODE_NOT_SET`
- [ ] Wykrycie symulatora / braku Secure Enclave → SIG-A-11

### App Attest **[mac]**

- [ ] `attest`: utworzenie klucza App Attest i atestacja z `clientDataHash = SHA-256(kluczy publicznych A)`
- [ ] `attest`: asercja nad dowolnym skrótem
- [ ] Weryfikacja atestacji w rdzeniu (łańcuch do korzenia Apple, App ID, środowisko) z nagranymi próbkami jako wektorami
- [ ] TA-03: właściwości kluczy i poprawność atestacji na urządzeniu **[dev]**

---

## P3 — `ups-vault`, `ups-audit`, `Storage` (§5)

Zamyka: TA-06, TA-09, TA-22.

### Sejf

- [ ] `VaultHeader` z serializacją, `write_counter` i MAC pod K-LOG
- [ ] Utworzenie sejfu: `vault_id`, S-A, opakowanie, `salt_B`, nagłówek (F1 kroki 4–5)
- [ ] Odblokowanie: rozpakowanie S-A przez port i wyprowadzenie K-VAULT-D, K-LOG
- [ ] Zapis i odczyt rekordu poziomu D z `record_version` w AAD
- [ ] Zapis i odczyt rekordu poziomu H (K-VAULT-H tylko na czas operacji, zerowany)
- [ ] Rekord 0x06 szyfrowany pod K-A-WRAP (udział 1)
- [ ] Wykrywanie cofnięcia pojedynczego rekordu → `ROLLBACK_DETECTED` (część TA-40)
- [ ] Typy rekordów 0x01–0x0B jako struktury z serializacją
- [ ] Migracja formatu przy odblokowaniu (szkielet dla przyszłego profilu, §4.4 pkt 6)
- [ ] Cel fuzzingu dla nagłówka i rekordów

### Dziennik (§5.3)

- [ ] `AuditEntry` z łańcuchem `prev_hash` i MAC pod K-LOG
- [ ] Dopisywanie wpisu i eksport `audit_head`
- [ ] Weryfikacja całego łańcucha przy odblokowaniu → SIG-A-08 przy niezgodności
- [ ] Zapytania z filtrem i stronicowaniem (`AuditApi.query`)
- [ ] Test: wpisy nigdy nie zawierają wartości atrybutów (typy przyjmują tylko nazwy)
- [ ] Retencja 12 miesięcy i czyszczenie z wpisem kontrolnym (operacja H — podpięcie w P4)
- [ ] TA-41: usunięcie środkowego wpisu i zmiana treści → SIG-A-08

### Stan DBAR przed odblokowaniem (§5.4)

- [ ] Plik `dbar.state` podpisany K-A-STATE z kolejką sygnałów
- [ ] Przepisanie kolejki do dziennika po odblokowaniu
- [ ] Poziom po wczytaniu = max(`dbar.state`, ostatni wpis dziennika)

### Adapter `Storage` **[mac]**

- [ ] `BlobStore` w kontenerze App Group: zapis przez plik tymczasowy i zmianę nazwy
- [ ] Klasy ochrony plików z tabeli §5.1
- [ ] `isExcludedFromBackup` na wszystkich plikach
- [ ] Blokada zapisu wspólna dla aplikacji i rozszerzenia (`NSFileCoordinator`)

### Testy

- [ ] TA-06: przeszukanie kontenera pod kątem wartości testowych atrybutów (test I na zamiennikach)
- [ ] TA-09: kopia iCloud / komputer i odtworzenie na innym telefonie **[dev]**
- [ ] TA-22: spójność dziennika po zapisach z dwóch procesów **[mac]**

---

## P4 — bariera B, `token-sim`, `ups-policy`, F2 i F6 (§3.4, §6, §7.4)

Zamyka: TA-07, TA-10, TA-11, TA-12.

### token-sim

- [ ] `authenticatorClientPIN`: protokół PIN/UV 2, ustawienie PIN, `getPinUvAuthToken` z uprawnieniami `mc`/`ga`, `getPINRetries`
- [ ] `authenticatorMakeCredential`: ES256, `credProtect = 3`, `hmac-secret`
- [ ] `authenticatorGetAssertion` z `signCount` i `hmac-secret` (salt1)
- [ ] Wstrzykiwanie błędów: cofnięty licznik, zły podpis, inny klucz, zerwana sesja, zmniejszone próby PIN
- [ ] Testy zgodności token-sim z wektorami CTAP 2.1

### Rdzeń: bariera B

- [ ] Klient CTAP w rdzeniu nad portem `TokenSession` (info / enroll / assert / pinRetries)
- [ ] Walidacja `getInfo` (hmac-secret, clientPin, PIN/UV 2) → `TOKEN_UNSUPPORTED`
- [ ] Weryfikacja podpisu tokena kluczem K-B-CRED z rejestru i kontrola `signCount`
- [ ] Rekord 0x05 `TokenBinding`

### `ups-policy` (§6.1)

- [ ] Klasyfikacja operacji D / H / K jako czysta funkcja
- [ ] Wymagane czynniki dla klasy i stanu DBAR (tabela §8.3) → zezwól / odmów / podnieś
- [ ] Tryb izolowany drugiej bariery (tylko REVOKE, ENROLL, RECOVERY_COMPLETE)
- [ ] Testy tabelaryczne wszystkich kombinacji klasa × poziom A × poziom B

### Oświadczenie operacji (§6.2)

- [ ] `OperationStatement` z kanonicznym CBOR i `statement_hash`
- [ ] Monotoniczny `counter_A`, jednorazowy `nonce`, `not_after` = 120 s
- [ ] `DisplayLine` generowane z pól oświadczenia jako klucz tekstu + parametry (§2.6 pkt 4)
- [ ] `OperationsApi.prepare` / `execute` / `cancel` w rdzeniu

### Przepływy

- [ ] F2: parowanie tokena na token-sim (kroki 2–7, oświadczenie ENROLL B, test S-B, rekord testowy H)
- [ ] F6: potwierdzenie operacji klasy H na token-sim, wpisy TOKEN_CONFIRM / DENIED
- [ ] Przekazywanie błędów barier do DBAR jako sygnały (§7.6, bez NFC_UNAVAILABLE/TIMEOUT)

### Adapter `PlatformToken` **[mac]**

- [ ] Decyzja O-04: biblioteka producenta czy własna warstwa APDU (zapis w `spec/decisions.md`)
- [ ] `NFCTagReaderSession` (ISO 7816) z AID apletu FIDO w uprawnieniach
- [ ] Ramkowanie CTAP w APDU i `withSession` z jedną sesją NFC na operację
- [ ] Ekran wprowadzania PIN przed otwarciem sesji (PIN nie przechodzi przez rdzeń)

### Testy

- [ ] TA-07: odczyt 0x03 bez tokena → `FACTOR_REQUIRED(B)`, z tokenem odczyt, K-VAULT-H wyzerowany
- [ ] TA-10: token bez PIN, bez hmac-secret, poprawny (token-sim)
- [ ] TA-10 z prawdziwymi tokenami **[dev]**
- [ ] TA-11: zmiana parametru po `prepare`, wygaśnięcie 120 s, powtórne użycie, zerwana sesja
- [ ] TA-12: odłączenie tokena (REVOKE, token odrzucany potem)

---

## P5 — `ups-credentials`, demo-issuer, demo-verifier, zgoda (§6.5–6.6)

Zamyka: TA-13 – TA-19.

### SD-JWT VC

- [ ] Parser i weryfikator SD-JWT (podpis ES256, skróty ujawnień, `vct`, ważność, `cnf`)
- [ ] Budowa prezentacji z wybranymi ujawnieniami
- [ ] Key Binding JWT (`aud`, `nonce`, `sd_hash`) podpisywany przez port (K-HOLDER)
- [ ] Cel fuzzingu dla parsera SD-JWT
- [ ] Lista statusów: pobranie całej listy, weryfikacja podpisu, odczyt indeksu (§5.6 pkt 4)

### demo-issuer

- [ ] `GET /.well-known/openid-credential-issuer` i przypięty klucz wystawcy
- [ ] `POST /admin/offers`: oferta z kodem wstępnie autoryzowanym (QR / link)
- [ ] `POST /token`: wymiana kodu na token dostępu
- [ ] `POST /nonce`: `c_nonce`
- [ ] `POST /credential`: weryfikacja dowodów posiadania i wydanie 10 kopii „Demo PID” (różne sole, klucze, indeksy statusu)
- [ ] Weryfikacja asercji App Attest w `/credential` (z trybem testowym dla symulatora)
- [ ] `GET /status/{list}` i `POST /admin/revoke`

### Klient OpenID4VCI (F3)

- [ ] `resolveOffer`: pobranie metadanych i sprawdzenie listy zaufanych wystawców → `UNTRUSTED_ISSUER`
- [ ] `acceptOffer` jako operacja klasy H: token, `c_nonce`, 10 kluczy K-HOLDER, dowody `openid4vci-proof+jwt`, jedna asercja App Attest
- [ ] Weryfikacja 10 kopii i zapis 0x01/0x02 (D) i 0x03 (H), wpis ISSUANCE
- [ ] TA-13 na token-sim i zamiennikach

### demo-verifier

- [ ] `POST /sessions` → `request_uri` i QR
- [ ] `GET /request/{id}`: podpisany obiekt żądania (`x509_san_dns`) z zapytaniem DCQL
- [ ] `POST /response/{id}`: odbiór `direct_post.jwt`, weryfikacja podpisu, statusu, Key Binding, nonce, `age_over_18`
- [ ] `GET /sessions/{id}`: wynik weryfikacji

### Klient OpenID4VP (F4)

- [ ] `resolvePresentationRequest`: weryfikacja podpisu i weryfikatora z listy zaufanych → `UNTRUSTED_VERIFIER` / `REQUEST_INVALID`
- [ ] Klasyfikacja żądania: tylko `age_over_18` = D, cokolwiek innego = H
- [ ] Wybór nieużytej kopii; propozycja ponownego wydania przy < 3 kopiach
- [ ] Szyfrowanie odpowiedzi `direct_post.jwt` kluczem z żądania i wysyłka
- [ ] `decline`: brak jakiegokolwiek ruchu do `response_uri`
- [ ] Rekord zgody 0x0A, wpis PRESENTATION, oznaczenie kopii jako użytej

### Testy

- [ ] TA-14: odpowiedź zawiera wyłącznie ujawnienie `age_over_18`
- [ ] TA-15: dwie prezentacje → różne kopie, klucze i sole
- [ ] TA-16: żądanie z datą urodzenia bez tokena i z tokenem
- [ ] TA-17: odmowa przy rejestrowanym ruchu
- [ ] TA-18: unieważnienie przez wystawcę
- [ ] TA-19: zestaw testów zgodności OpenID4VCI/OpenID4VP (profil SD-JWT VC)

### UI **[mac]**

- [ ] Skaner QR i obsługa schematów `openid-credential-offer://` oraz żądań prezentacji
- [ ] Ekran Consent: wystawca/weryfikator, każdy atrybut osobno, brak domyślnych zaznaczeń
- [ ] Ekran Wallet: lista poświadczeń i liczba pozostałych kopii

---

## P6 — `ups-access`, CredentialProviderExt, demo-rp (§6.7)

Zamyka: TA-20, TA-21.

### demo-rp

- [ ] `POST /webauthn/register/options` i `/register/verify` (standardowa biblioteka WebAuthn)
- [ ] `POST /webauthn/login/options` i `/login/verify`
- [ ] Prosta strona WWW z rejestracją i logowaniem passkey
- [ ] `PUT /ups/rebind-key`: zapis klucza publicznego K-REBIND (sesja zalogowana)
- [ ] `POST /ups/rebind/options` i `/ups/rebind/verify`: wymiana passkey po weryfikacji `HybridSignature(purpose = "rebind")`

### Rdzeń `ups-access`

- [ ] `createPasskey`: osobny K-PASSKEY na `rp_id`, atestacja `none`, rekord 0x04
- [ ] `getAssertion`: kontrola klasy D i DBAR, podpis `authenticatorData || clientDataHash`, licznik, wpis LOGIN
- [ ] Rekord 0x0B `RebindSeed` (poziom H) i wyprowadzanie K-REBIND[rp]
- [ ] `registerRebindKey` jako operacja klasy H (tylko aplikacja główna); status „Not recoverable” do tego czasu
- [ ] `listAccounts`
- [ ] Test U/I: rejestracja i logowanie wobec demo-rp przez zamienniki

### CredentialProviderExt **[mac]**

- [ ] `prepareInterface(forPasskeyRegistration:)` wywołujący `createPasskey`
- [ ] Obsługa `ASPasskeyCredentialRequest` wywołująca `getAssertion`
- [ ] Zapis tożsamości w `ASCredentialIdentityStore`
- [ ] Odmowa i przekierowanie do aplikacji, gdy DBAR blokuje klasę D
- [ ] Ekran Sign-in w aplikacji: instrukcja włączenia dostawcy i sprawdzenie stanu → `PROVIDER_NOT_ENABLED`
- [ ] Pomiar pamięci rozszerzenia przy ograniczonym rdzeniu

### Testy

- [ ] TA-21: dwie instancje demo-rp o różnych `rp_id` — brak wspólnych wartości
- [ ] TA-20: rejestracja i logowanie w Safari przez rozszerzenie **[dev]**

---

## P7 — `ups-dbar`, PlatformIntegrity, alarm-relay, tryb towarzyszący (§8)

Zamyka: TA-23, TA-24, TA-25, TA-28.

### `ups-dbar`

- [x] Typy `Signal` z katalogiem §8.1 (SIG-A-01 … SIG-A-13, SIG-B-01 … SIG-B-07, SIG-X-01)
- [ ] Funkcja przejść `(stan, zdarzenie, czas) → (stan, akcje)` dla jednej bariery (§8.2)
- [ ] Reguła eskalacji 1: dwa różne sygnały poziomu 1 w 24 h → poziom 2
- [ ] Reguła eskalacji 2: sygnał poziomu 2 w 7 dni po RESUME → poziom 3
- [ ] Reguła 3: wygasanie poziomu 1 (24 h lub potwierdzenie); poziomy 2 i 3 bez wygasania
- [ ] Akcje: SUSPEND, REVOKE (z kolejką, gdy druga bariera niedostępna), alarm, wpisy w dzienniku
- [ ] RESUME wymagający podpisów obu barier
- [ ] Plik reguł podpisany K-REL: weryfikacja hybrydowa, ignorowanie wartości łagodniejszych od minimum, SIG-X-01
- [ ] TA-23: każdy sygnał osobno, wynik zgodny z tabelami 8.1–8.3
- [ ] TA-24: reguły eskalacji, restart, upływ czasu
- [ ] TA-51: RESUME z jednym podpisem, z podpisem zawieszonego klucza, podmiana `dbar.state`

### alarm-relay

- [ ] `PUT /v1/channels/{id}`: kanał z kluczem zapisu Ed25519, tokenem odczytu i tokenem push
- [ ] `POST /v1/channels/{id}/messages`: weryfikacja podpisu, `seq`, przechowywanie do 14 dni
- [ ] `GET /v1/channels/{id}/messages?after={seq}`
- [ ] Wysyłka powiadomienia push bez treści (APNs; w testach zamiennik)
- [ ] TA-53: zrzut bazy i logów przekaźnika bez treści

### Kanał alarmowy w rdzeniu (§8.5)

- [ ] `RelayMessage` (HEARTBEAT / ALARM / STATEMENT) podpisany K-A-HB, w `SealedBox` do K-COMP
- [ ] Kolejka `relay.queue` z ponawianiem do skutku
- [ ] Reguły wysyłki HEARTBEAT (pierwszy plan ≥ 6 h, po operacji H, zadanie w tle)
- [ ] ALARM wysyłany przed pokazaniem lokalnego ekranu blokady
- [ ] Parowanie urządzenia towarzyszącego (klasa H): K-COMP, kanał, skrót GENESIS; rekord 0x09
- [ ] Odłączenie urządzenia towarzyszącego jako klasa H

### Tryb towarzyszący

- [ ] Logika odbiorcza w rdzeniu: odszyfrowanie, weryfikacja podpisu i łańcucha `seq`/`write_counter`
- [ ] Reguły ostrzeżeń: 7 dni ciszy, malejący licznik, zły podpis, ALARM
- [ ] Ekran trybu towarzyszącego z QR parowania i listą alarmów **[mac]**

### PlatformIntegrity **[mac]**

- [ ] SIG-A-04: wykrywanie jailbreaku, wstrzykniętych bibliotek, debuggera
- [ ] SIG-A-05: weryfikacja identyfikatora zespołu i podpisu aplikacji
- [ ] SIG-A-06: `UIScreen.isCaptured` i wykrycie zrzutu ekranu
- [ ] SIG-A-09: cofnięty zegar; SIG-A-12: wersja iOS poniżej minimum
- [ ] Zasłanianie treści w przełączniku aplikacji i ukrywanie danych przy nagrywaniu (§5.6 pkt 2)

### UI **[mac]**

- [ ] Ekran Security: poziomy obu barier, aktywne sygnały, `acknowledge`, `reportLost`, RESUME
- [ ] Ekran Activity: widok dziennika z filtrem

### Testy

- [ ] TA-25: poziom 2 bariery B (D działa, H zablokowana) i bariery A (D i H zablokowane, rozszerzenie odmawia)
- [ ] TA-25 na urządzeniu **[dev]**
- [ ] TA-28: alarm na urządzeniu towarzyszącym w ciągu 60 s **[dev]**

---

## P8 — `ups-recovery`, rotacje R-A i R-B, ponowne wiązanie (§8.4, §9)

Zamyka: TA-26, TA-27, TA-29, TA-30.

### Zestaw recovery (§9.2)

- [ ] `RecoveryKit` z serializacją, sumą kontrolną i kodowaniem Base32 + QR
- [ ] Cel fuzzingu dla `RecoveryKit`
- [ ] `createKit`: RRS, S-REBIND, K-BACKUP, K-REG-REC; udział 1 → 0x06, udział 2 pod kluczem z `salt_R`, udział 3 → zestaw
- [ ] Oświadczenie ENROLL REC podpisane obiema barierami; rekord 0x07
- [ ] `verifyKit`: odtworzenie z udziałów 1+3 i porównanie `reg_rec_key_id`
- [ ] Zerowanie RRS i kluczy prywatnych po operacji (test instrumentowany)
- [ ] `rotateShares` (klasa H) z nowym `share_set`

### Pakiet kopii (§5.5)

- [ ] Budowa `backup.pkg` (rekordy 0x01, 0x03, 0x04, 0x08, 0x0B + rejestr) w `SealedBox` do K-BACKUP
- [ ] Odświeżanie pakietu po zmianie objętych rekordów
- [ ] `exportBackup` jako operacja klasy H

### Recovery na nowym urządzeniu (§9.4)

- [ ] `beginRecovery`: sprawdzenie zestawu (suma, profil) i odszyfrowanie udziału 2 tokenem
- [ ] Odtworzenie RRS z udziałów 2+3 i kontrola `reg_rec_key_id` → `SHARE_SET_MISMATCH`
- [ ] Odszyfrowanie pakietu kopii, weryfikacja rejestru i `share_set`
- [ ] Oświadczenia REVOKE starego A, ENROLL nowego A, RECOVERY_COMPLETE
- [ ] Zapis rekordów z pakietu do nowego sejfu i nowa `salt_B`
- [ ] Obowiązkowa wymiana sekretu recovery po odtworzeniu
- [ ] Ścieżka bez pakietu kopii (tylko S-REBIND z zestawu)
- [ ] Ponowne wiązanie kont: nowy K-PASSKEY i `/ups/rebind/verify` dla każdej usługi
- [ ] Ponowne wydanie poświadczenia i zgłoszenie starych kopii do unieważnienia
- [ ] `RecoveryReport` z listą rzeczy odtworzonych i wymagających działania

### Rotacje (§8.4)

- [ ] Warunki czystego środowiska → `ENVIRONMENT_NOT_CLEAN`
- [ ] R-A: nowe klucze A, ENROLL (nowy A + token), przeszyfrowanie rekordów, test, REVOKE starego, STATEMENT
- [ ] R-A: wycofanie przy błędzie (stan sprzed rotacji, nowy klucz usunięty)
- [ ] R-B: nowy token, ENROLL (A + nowy token + stary token lub K-REG-REC), przeszyfrowanie H, REVOKE, nowy zestaw recovery
- [ ] `startRotation` z poziomu 3

### UI **[mac]**

- [ ] Ekran Recovery: zestaw pokazany raz, ostrzeżenie o zrzucie ekranu, weryfikacja przepisanego kodu
- [ ] Komunikat „utrata dwóch nośników = brak dostępu” w onboardingu i ekranie Recovery (§9.3)
- [ ] Kreator recovery na nowym urządzeniu z raportem końcowym

### Testy

- [ ] TA-27: R-B po utracie tokena z udziałami 1 i 3 (token-sim)
- [ ] TA-30 na zamiennikach (pełne recovery, rebind w demo-rp, ponowne wydanie)
- [ ] TA-26: R-A na czystym urządzeniu **[dev]**
- [ ] TA-27 i TA-30 na urządzeniu **[dev]**

---

## Onboarding i spinanie aplikacji (F1, §6.3) **[mac]**

Wymaga P2–P4 i P8; może powstawać przyrostowo.

- [ ] Fasada `UpsCore.initialize` / `unlock` / `lock` / `status` / `reportSignal` w `ups-ffi`
- [ ] Mapowanie błędów `UpsError` z §7.6 na typy Swift
- [ ] Ekran Welcome: kontrola środowiska i kodu blokady z odmową i wyjaśnieniem
- [ ] Ostrzeżenie, że wyłączenie kodu blokady wymusza recovery (§3.4)
- [ ] Onboarding: tworzenie kluczy A → atestacja → sejf → GENESIS
- [ ] Onboarding: parowanie tokena (F2) jako krok obowiązkowy
- [ ] Onboarding: zestaw recovery z weryfikacją jako krok obowiązkowy
- [ ] Onboarding: opcjonalne urządzenie towarzyszące i włączenie dostawcy passkeys
- [ ] Ekran Token: stan, ostatni `signCount`, odłączenie
- [ ] Ekran „About security” z ograniczeniami §1.4 i ryzykami §10.2

---

## P9 — scenariusze ataków, fuzzing, przeglądy (§10, §11)

Zamyka: TA-31 – TA-53 i kryteria §11.5.

### Model zagrożeń

- [ ] Przenieść tabele §10.1–10.2 do `spec/threat-model/` jako żywy dokument
- [ ] Szablon PR z punktem „wpływ na model zagrożeń” (§10.3)

### Testy ataków w `tests/attacks/` (I na zamiennikach, chyba że zaznaczono)

- [ ] TA-32 (A-02): znany kod — logowanie działa, reszta `FACTOR_REQUIRED(B)`, SIG-A-02
- [ ] TA-35 (A-05): kompilacja bez `ups-policy`, `POLICY_SET` bez podpisu tokena
- [ ] TA-36 (A-06): podmieniony ekran potwierdzenia, prawdziwe parametry w dzienniku i STATEMENT
- [ ] TA-37 (A-07): sam token — blokada PIN, brak odszyfrowania
- [ ] TA-38 (A-08): cofnięty `signCount` i mniej prób PIN w token-sim
- [ ] TA-39 (A-09): recovery samym zestawem
- [ ] TA-40 (A-10): cofnięcie rekordu i całego kontenera
- [ ] TA-42 (A-12): 7 dni ciszy (zegar przyspieszony), wyłączenie kanału bez tokena
- [ ] TA-43 (A-13): żądania niepodpisane / nieznany certyfikat / niezgodny identyfikator
- [ ] TA-44 (A-14): powtórzenie prezentacji, asercji WebAuthn i oświadczenia operacji
- [ ] TA-45 (A-15): porównanie danych dwóch sesji weryfikatora i dwóch instancji RP
- [ ] TA-46 (A-16): MITM z własnym certyfikatem i serwer tylko z TLS 1.2
- [ ] TA-47 (A-17): pliki reguł ze złym / częściowym podpisem i łagodniejszymi progami
- [ ] TA-48 (A-18): nieznany i zbyt niski `profile_id`
- [ ] TA-49 (A-19): rotacja przy SIG-A-04 i nieudanej asercji; przerwanie w połowie
- [ ] TA-50 (A-20): zestaw z błędną sumą, starszym `share_set`, podmienionym udziałem; podmieniony rejestr w pakiecie
- [ ] TA-52 (A-22): inspekcja nagłówka, pakietu, alarmów i uzgodnienia TLS
- [ ] TA-31 (A-01): zablokowany telefon i recovery **[dev]**
- [ ] TA-33 (A-03): urządzenie po jailbreaku z wstrzykiwaniem kodu **[dev]**
- [ ] TA-34 (A-04): nagrywanie ekranu i aplikacja z tym samym schematem adresu **[dev]**
- [ ] TA-47 część kompilacji podpisanej innym certyfikatem **[dev]**

### Kryteria wyjścia (§11.5)

- [ ] Pokrycie gałęzi ≥ 90% w `ups-crypto`, `ups-policy`, `ups-dbar`
- [ ] Fuzzing wszystkich parserów (SD-JWT, CBOR, `KeyStatement`, `RecoveryKit`, `Record`, komunikaty tokena) ≥ 24 h bez awarii
- [ ] Dokumentacja użytkownika z ograniczeniami §1.4 i ryzykami §10.2
- [ ] Pisemne zatwierdzenie profilu kryptograficznego **[ext]**
- [ ] Niezależny przegląd architektury **[ext]**
- [ ] Wewnętrzny test penetracyjny bez otwartych podatności krytycznych i wysokich **[ext]**
- [ ] Wszystkie TA-01 – TA-53 zaliczone w CI i na urządzeniu referencyjnym **[dev]**
- [ ] Dystrybucja pilotażowa przez TestFlight **[mac]**
