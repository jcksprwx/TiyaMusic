# TiyaMusic Android — Build & Release Guide

## 1. Prerequisites
- **JDK 17 or JDK 21** (e.g., Eclipse Adoptium Temurin 21)
- **Android SDK**:
  - `compileSdk = 35` (Android 15)
  - `minSdk = 26` (Android 8.0)
  - `targetSdk = 35`
  - Android SDK Build-Tools `35.0.0`
- **Rust Android Targets** *(optional for building `libtiya_audio_engine.so` from `android/audio-engine`)*:
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  cargo install cargo-ndk
  ```

## 2. Environment Setup (Windows PowerShell)
```powershell
$env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-21.0.12.101-hotspot"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:PATH = "$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:PATH"
```

## 3. Building the Rust JNI Audio Engine *(Optional)*
From `android/audio-engine/`:
```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o ../app/src/main/jniLibs build --release
```
*(The Android app includes a mathematically identical Kotlin biquad/DSP fallback so Gradle builds and unit tests succeed even without `cargo-ndk` installed.)*

## 4. Building Debug & Release APKs / AAB
From `android/`:
```bash
# Run all unit tests
./gradlew testDebugUnitTest

# Build Debug APK
./gradlew assembleDebug

# Build Release APK (unsigned unless keystore configured)
./gradlew assembleRelease

# Build Android App Bundle (AAB)
./gradlew bundleRelease
```

Outputs:
- Debug APK: `android/app/build/outputs/apk/debug/app-debug.apk`
- Release APK: `android/app/build/outputs/apk/release/app-release.apk`
- Release AAB: `android/app/build/outputs/bundle/release/app-release.aab`

## 5. Configuring Release Signing Credentials
Never commit `.jks` keystores or passwords. Create `android/keystore.properties` (git-ignored) or pass environment variables in CI:
```properties
storeFile=/path/to/tiyamusic-release.jks
storePassword=YOUR_STORE_PASSWORD
keyAlias=tiyamusic
keyPassword=YOUR_KEY_PASSWORD
```
Or environment variables: `TIYA_KEYSTORE_PATH`, `TIYA_KEYSTORE_PASSWORD`, `TIYA_KEY_ALIAS`, `TIYA_KEY_PASSWORD`.
