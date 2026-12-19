# android

Android build of the Rust core and skeletons of the platform adapters (spec §1.2). No UI in the
MVP: the Android app is built on the same core after the MVP.

Build the core for Android (arm64-v8a devices, x86_64 emulator, API 28+):

```bash
scripts/build-android.sh
```

It needs cargo-ndk and an Android NDK in `ANDROID_NDK_HOME`, and writes
`android/jniLibs/<abi>/libups_ffi.so` (not committed). CI runs it in the `core` workflow.
