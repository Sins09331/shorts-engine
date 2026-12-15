# Shorts Engine

Aplikasi video vertikal (shorts) dan beranda ala YouTube dengan **engine Rust** yang sama untuk
Windows dan Android. Satu core Rust (`engine/`) memegang katalog, resolusi stream, dan sesi
playback; shell tipis di tiap platform hanya menyediakan permukaan render + decoder video bawaan OS.

```
engine/            Rust core: model, katalog demo, command JSON, persist progress (rlib + cdylib)
desktop/           Shell Windows: tao + wry (WebView2)
android/           Shell Android: Gradle + WebView + JNI ke engine
ui/                Satu sumber UI (index.html, app.js, style.css) dipakai kedua shell
.github/workflows  Build CI: exe Windows, APK Android, unit test engine
```

## Cara kerja playback

Engine tidak mendekode video sendiri; ia memilih stream dan menyerahkannya ke decoder platform
lewat `<video>` di webview:

| Platform | Permukaan | Decoder video |
|---|---|---|
| Windows | WebView2 (Chromium/Edge) | Media Foundation + GPU |
| Android | Android WebView (Chromium) | MediaCodec + SurfaceView |

HLS ditangani `hls.js` (dibundel di `ui/vendor/hls.min.js`) karena Chromium tidak punya HLS
native; MP4 progresif diputar langsung. Jalur encoder-native murni (Media Foundation → tekstur wgpu
di Windows, MediaCodec → SurfaceTexture di Android) adalah langkah berikutnya bila Anda ingin
melepas webview sepenuhnya.

## Command engine

UI memanggil engine lewat satu permukaan JSON (`engine/src/commands.rs`):

| Command | Payload | Hasil |
|---|---|---|
| `boot` / `feed` | – | `{ feed: { shorts, home }, settings }` |
| `clip` | `{ id }` | satu klip |
| `resume` | `{ id }` | `{ positionMs }` |
| `record_progress` | `{ id, positionMs, durationMs }` | `{ positionMs, persisted }` |
| `history` | – | daftar klip yang pernah ditonton |

Semua balasan berbentuk `{ ok: true, data }` atau `{ ok: false, error }`.
Progress disimpan di `%LOCALAPPDATA%\shorts-engine\progress.json` (Windows) atau
`~/.local/share/shorts-engine/progress.json` (lain), dan bisa dialihkan lewat env
`SHORTS_ENGINE_DATA`.

## Menjalankan

```bash
cargo test -p engine          # unit test core
cargo run -p shorts-desktop   # Windows app (butuh WebView2, sudah ada di Windows 11)
```

Android dibangun di CI (butuh JDK 17 + Android SDK/NDK, ~2–3 GB, tidak perlu di laptop):

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o android/app/src/main/jniLibs build --release -p engine
cd android && gradle :app:assembleDebug
```

`gradle :app:assembleDebug` akan menjalankan task `bundleUi` yang menginline `ui/` menjadi
`android/app/src/main/assets/index.html`.

## GitHub Actions

Setiap push ke `main` menjalankan tiga job dan mengunggah artifact:

- `shorts-windows-x64` → `shorts-desktop.exe`
- `shorts-android-apk` → `app-debug.apk` (signed dengan debug keystore, bisa langsung di-install)
- `engine tests` → `cargo test` + `cargo clippy -D warnings`

Unduh dari tab **Actions → run terakhir → Artifacts**.

## Catatan konten

Klip demo memakai sampel publik Blender/Google (`gtv-videos-bucket`, `test-streams.mux.dev`) sebagai
placeholder. Untuk konten nyata, ganti `engine/src/catalog.rs` dengan sumber Anda (HLS/DASH dari CDN
sendiri, atau API). Stream YouTube resmi tidak bisa diputar lewat player sendiri (dibatasi ToS +
Widevine DRM); kalau itu yang dibutuhkan, gunakan embed player resmi YouTube di webview.

Android shell mengaktifkan `allowUniversalAccessFromFileURLs` karena aset dimuat dari
`file:///android_asset`; aman selama halaman 100% bundel sendiri, tapi jangan diaktifkan kalau
nanti memuat halaman pihak ketiga.
