# Wektory testowe

- `acvp/` — podzbiory wektorów NIST ACVP (domena publiczna) z repozytorium
  [usnistgov/ACVP-Server](https://github.com/usnistgov/ACVP-Server). Każdy plik podaje źródło i
  commit, z którego pochodzi. Testy `ups-crypto` wczytują je przez `include_str!`.
  - `ml-kem-768-keygen.json` — wszystkie 25 przypadków ML-KEM-768 `keyGen` (FIPS 203).
  - `shake-256.json` — 60 przypadków SHAKE-256 z wejściem i wyjściem wyrównanymi do bajtów.
