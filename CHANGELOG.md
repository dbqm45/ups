# Changelog

## [0.2.0](https://github.com/dbqm45/ups/compare/v0.1.1...v0.2.0) (2026-12-19)


### Features

* **core:** define platform port traits and test doubles ([#5](https://github.com/dbqm45/ups/issues/5)) ([1254f58](https://github.com/dbqm45/ups/commit/1254f58f0392187bcdff2a87cafcfc8f739ef4d5))
* **crypto:** add ML-KEM-768 keys from seed and SHAKE256 over AWS-LC ([#19](https://github.com/dbqm45/ups/issues/19)) ([f9995b0](https://github.com/dbqm45/ups/commit/f9995b0186b817e915f07f24923581ed23832552))
* **ffi:** add UniFFI facade with api_version and binding generation ([#7](https://github.com/dbqm45/ups/issues/7)) ([71c65d4](https://github.com/dbqm45/ups/commit/71c65d43c3f16c663e972e7e41572ad4e23f30f6))
* **services:** scaffold the four test services with TLS 1.3 and docker compose ([#9](https://github.com/dbqm45/ups/issues/9)) ([1b1c24b](https://github.com/dbqm45/ups/commit/1b1c24bfad715630102dd1fb4bc2b04ae61aa124))
* **token-sim:** scaffold the CTAP simulator with APDU framing and getInfo ([#10](https://github.com/dbqm45/ups/issues/10)) ([80b5b36](https://github.com/dbqm45/ups/commit/80b5b36bb0a1c23d2f43f0a81343e65f48bdb513))


### Tests

* **ffi:** prototype core ports as UniFFI foreign traits ([#17](https://github.com/dbqm45/ups/issues/17)) ([f5df241](https://github.com/dbqm45/ups/commit/f5df24115638bc34c099c6cd8d531af5b6feb274))
* **testkit:** add scripted HttpPort and in-memory RelayPort doubles ([#11](https://github.com/dbqm45/ups/issues/11)) ([99ef7d9](https://github.com/dbqm45/ups/commit/99ef7d998e5ff689a4b1c8ddf3c8aee4c120417c))


### Documentation

* describe the project, contribution rules and repository layout ([#8](https://github.com/dbqm45/ups/issues/8)) ([fbea006](https://github.com/dbqm45/ups/commit/fbea0067d7909ff248d53fe4aff0e3a07e635266))


### CI and tooling

* **core:** build the core for Android with cargo-ndk ([#12](https://github.com/dbqm45/ups/issues/12)) ([457811d](https://github.com/dbqm45/ups/commit/457811dbb499ade00a7b57b5797d02591111c8da))
* **core:** check that the core facade builds reproducibly ([#13](https://github.com/dbqm45/ups/issues/13)) ([291a260](https://github.com/dbqm45/ups/commit/291a26091a05c3bd4fbfed3e29c3bf5f6e6d2b0e))
* **core:** report branch coverage of crypto, policy and DBAR crates ([#14](https://github.com/dbqm45/ups/issues/14)) ([92a7bc3](https://github.com/dbqm45/ups/commit/92a7bc3ebbd31c9c63b22ad518bd076a458fd044))
* **crypto:** pin aws-lc-rs as the crypto library of profile UPS-MVP-1 ([#18](https://github.com/dbqm45/ups/issues/18)) ([d0d0304](https://github.com/dbqm45/ups/commit/d0d03040065e74aedfb7c19ebd988e10360a9c4d))
* pin GitHub Actions to full commit SHAs ([#15](https://github.com/dbqm45/ups/issues/15)) ([79891a5](https://github.com/dbqm45/ups/commit/79891a5493bf5769cabfb5064457b52beec4afe9))

## [0.1.1](https://github.com/dbqm45/ups/compare/v0.1.0...v0.1.1) (2026-12-19)


### Bug fixes

* **ci:** keep Cargo.lock valid across releases and squash-merge PRs ([#4](https://github.com/dbqm45/ups/issues/4)) ([7a23903](https://github.com/dbqm45/ups/commit/7a239031efc09ccd39b12d8cda914678a9ec239b))


### Documentation

* add CLAUDE.md with working rules ([caa9668](https://github.com/dbqm45/ups/commit/caa9668255723938123d1aed544fda72ad98a4e4))


### CI and tooling

* automate versioning, tagging and changelog with release-please ([27cb37d](https://github.com/dbqm45/ups/commit/27cb37de007e774ad41abe3c5ffe782a72665253))
* automate versioning, tagging and changelog with release-please ([3bfa21c](https://github.com/dbqm45/ups/commit/3bfa21c9f09a925046ae2834ea7d4b55b1e8372f))
* dependency review with cargo-deny and cargo-vet; add CLAUDE.md ([b8a6d61](https://github.com/dbqm45/ups/commit/b8a6d616f3609585f7b81743eb7b21f173e8dee6))
* review core dependencies with cargo-deny and cargo-vet ([b8bc43c](https://github.com/dbqm45/ups/commit/b8bc43c6d2ca67ea58b887f8a5417cf4d176b9f3))
