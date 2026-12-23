# BACKROOMS: LIMINAL — v3.0.0

Android 11–17 (`minSdk 30`–`targetSdk 37`), yalnızca **64-bit (`arm64-v8a` & `x86_64`)** ve **16 KB ELF/ZIP sayfa hizalamalı** 3B çok oyunculu *The Backrooms* oyunu.

> **Sunucu Uyumluluğu (`v3.0.0`):** `Server/` ve `Core/Protocol.rs` içindeki oyun/protokol mantığı **sıfır satır değiştirilmeden** korunmuştur (`rand 0.9` ve `tokio-tungstenite 0.29` sabit tutuldu); canlı `wss://backrooms.eaquel.blahaj.tr/ws` sunucu ikilisi (`target/release/backrooms-server`, 1.6 MB) istemciyle birebir uyumludur.

## Dizin Yapısı (Sade & Kısaltmasız `Xxxxx_Xxxxx`)
- `Core/` — Sonsuz deterministik dünya (`World_Generator.rs`, `Levels.rs`, `Lore.rs`, `Mathematics.rs`, `Protocol.rs`, `Simulation.rs`)
- `Audio/` — 48 kHz prosedürel korku ses motoru (`Ambience.rs`, `Signal_Processing.rs`, `Sound_Effects.rs`)
- `Renderer/` — OpenGL ES 3.0 motoru + `Renderer/Assets/` (17 CC0 `.bmesh` v1 model)
- `Client/` — Android `libbackrooms.so` (`jni 0.22`, `tungstenite 0.30`, `rustls 0.23`)
- `Server/` — Otoriter Tokio/Axum çok oyunculu sunucu (`Main.rs`, `Websocket_Handler.rs`, `Server_State.rs`, `Content_Filter.rs`, `Multiplayer_Flow_Test.rs`)
- `Preview/` — Mesa headless GLES 3.0 1280×720 önizleme aracı
- `Android/Application/` — Kotlin + Jetpack Compose düzleştirilmiş `Source/`, `Resources/` ve `Native_Libraries/`
- `Deploy/` & `Site/` — VPS kurulum betiği (`Server_Update.py`), Nginx/Caddy örnekleri ve canlı politika/hesap silme sitesi
- `.github/workflows/Android_Release.yml` — JDK 25, Gradle 9.9.4, AGP 9.5.3, Kotlin 2.5.0, Android SDK 37.2, NDK 30

## Öne Çıkan Özellikler (v3.0.0)
- **17 Doğrulanmış Poly Haven CC0 1.0 3B Model (`Renderer/Assets/`)**:
  - `Barrel_One.bmesh`, `Cardboard_Box_One.bmesh`, `Cassette_Player.bmesh`, `Classic_Nightstand_One.bmesh`, `Fire_Extinguisher_One.bmesh`, `Metal_Trash_Can.bmesh`, `Monobloc_Chair_One.bmesh`, `Plastic_Thermos.bmesh`, `School_Chair_One.bmesh`, `Security_Camera_One.bmesh`, `Shelf_One.bmesh`, `Steel_Frame_Shelves_One.bmesh`, `Television_One.bmesh`, `Vintage_Flashlight.bmesh`, `Wet_Floor_Sign.bmesh`, `Wooden_Crate_One.bmesh`, `Wooden_Table_Two.bmesh`.
  - Toplam **2.482,4 KB ham (2,42 MB) / 1.685,7 KB gzip (1,65 MB)**. Tam kaynak ve lisans tablosu: [`Asset_Credits.md`](Renderer/Assets/Asset_Credits.md) · [`Asset_Manifest.md`](Renderer/Assets/Asset_Manifest.md).
- **Badem Suyu, Hareket Hissi & 25 Farklı Sonsuz Harita**:
  - Özel torna silüetli **Badem Suyu şişesi** (`MaterialId::AlmondLabel`), 9V pil, glowstick, saha raporu + `Cassette_Player.bmesh`.
  - Dikey zıplama fiziği, eğilme/kalkma yayı, iniş çökmesi, 10 yüzeye duyarlı sesler, `u_transition_fx` noclip darbesi ve 38 PBR materyal.
- **Canlı Altyapı & CI/CD**:
  - Sunucu ve politika sitesi: `https://backrooms.eaquel.blahaj.tr` · `wss://backrooms.eaquel.blahaj.tr/ws` · `eaquelxonline@gmail.com`
  - Kalıcı paket adı: `com.the.backrooms` (`versionCode = 3`, `versionName = "3.0.0"`, Android 11–17, 64-bit `arm64-v8a` & `x86_64`, 16 KB ELF/ZIP).

## Hızlı Çalıştırma

### 1. Otoriter Çok Oyunculu Sunucuyu Başlatma
```bash
./Run_Server.sh
# veya derlenmiş release ikili dosya ile:
PORT=8080 ./target/release/backrooms-server
# veya Docker ile:
docker build -f Server_Container.Dockerfile -t backrooms-server .
docker run --rm -p 8080:8080 -e PORT=8080 backrooms-server
```

### 2. Yeniden Derleme & Testler
```bash
cargo test --workspace
cargo run --release -p backrooms-preview   # 28 adet 1280x720 GLES 3.0 PNG önizleme üretir
./Build_Android.sh                         # arm64-v8a + x86_64 .so + 16KB kontrol + imzalı APK
```

## Belgeler
- [`Native_Interface_Contract.md`](Native_Interface_Contract.md) · [`Level_Research_Document.md`](Level_Research_Document.md) · [`Asset_Credits.md`](Renderer/Assets/Asset_Credits.md) · [`Asset_Manifest.md`](Renderer/Assets/Asset_Manifest.md) · [`Server_Setup_Guide.md`](Deploy/Server_Setup_Guide.md)
