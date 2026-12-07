# TiyaMusic Android (Kotlin) Analytics Integration

Non-blocking OkHttp + Coroutines client for TiyaMusic Android.

## Usage

```kotlin
val analytics = TiyaAnalytics(
    apiBaseUrl = "https://tiyamusic-api.<YOUR_WORKERS_SUBDOMAIN>.workers.dev",
    appVersion = BuildConfig.VERSION_NAME
)

// In Application.onCreate() or MainActivity.onStart():
analytics.start()
analytics.trackEvent("app_open")

// When app moves to background / exits:
analytics.stop()
```
