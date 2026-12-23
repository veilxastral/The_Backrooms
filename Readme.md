# BACKROOMS: LIMINAL — v3.0.0

Android 11–17 (`minSdk 30`–`targetSdk 37`), yalnızca **64-bit (`arm64-v8a` & `x86_64`)** ve **16 KB ELF/ZIP sayfa hizalamalı** 3B çok oyunculu *The Backrooms* oyunu.

> **Sunucu Uyumluluğu (`v3.0.0`):** `Server/` ve `Core/Protocol.rs` içindeki oyun/protokol mantığı **sıfır satır değiştirilmeden** korunmuştur (`rand 0.9` ve `tokio-tungstenite 0.29` sabit tutuldu); canlı `wss://backrooms.eaquel.blahaj.tr/ws` sunucu ikilisi (`target/release/backrooms-server`, 1.6 MB) istemciyle birebir uyumludur.

## Dizin Yapısı (Sade & Kısaltmasız `Xxxxx_Xxxxx`)
- `Core/` — Sonsuz deterministik dünya (`World_Generator.rs`, `Levels.rs`, `Lore.rs`, `Mathematics.rs`, `Protocol.rs`, `Simulation.rs`)
- `Audio/` — 48 kHz prosedürel korku ses motoru + `Audio/Assets/` (32 CC0 16 kHz IMA-ADPCM klip, `Sample_Bank.rs`)
- `Renderer/` — OpenGL ES 3.0 motoru + `Renderer/Assets/` (38 CC0 `.bmesh` v1 model)
- `Client/` — Android `libbackrooms.so` (`jni 0.22`, `tungstenite 0.30`, `rustls 0.23`)
- `Server/` — Otoriter Tokio/Axum çok oyunculu sunucu (`Main.rs`, `Websocket_Handler.rs`, `Server_State.rs`, `Content_Filter.rs`, `Multiplayer_Flow_Test.rs`)
- `Preview/` — Mesa headless GLES 3.0 1280×720 önizleme aracı (30 sahne)
- `Android/Application/` — Kotlin + Jetpack Compose düzleştirilmiş `Source/`, `Resources/` ve `Native_Libraries/`
- `Deploy/` & `Site/` — VPS kurulum betiği (`Server_Update.py`), Nginx/Caddy örnekleri ve canlı politika/hesap silme sitesi
- `.github/workflows/Android_Release.yml` — JDK 25, Gradle 9.9.4, AGP 9.5.3, Kotlin 2.5.0, Android SDK 37.2, NDK 30

## Öne Çıkan Özellikler (v3.0.0 — Faz 2 Entegre)
- **38 Doğrulanmış CC0 1.0 3B Model (`Renderer/Assets/`)**:
  - **29 Poly Haven** fotogrametri prop (kasetçalar, tekerlekli sandalye, sigorta panosu, ankesörlü telefon, taşınabilir jeneratör, kepenk, alet arabası, yol bariyeri, megafon, duvar saati, endüstriyel lamba, boombox, metal raf, ıslak zemin tabelası, televizyon, varil vb.).
  - **6 Grab3D** korku prop (`Hospital_Gurney`, `Barricaded_Door`, `Dress_Mannequin`, `Old_Camcorder`, `Porcelain_Mask`, `Creepy_Puppet`).
  - **3 Grab3D** yüksek detaydan optimize edilmiş korku varlığı (`Backrooms_Entity` → Bacteria, `Horror_Monster` → Skin-Stealer, `Dire_Wolf` → Hound).
  - Toplam **4.943,3 KB ham (4,83 MB) / 3.443,8 KB gzip (3,36 MB)**. Tam lisans tablosu: [`Asset_Credits.md`](Renderer/Assets/Asset_Credits.md).
- **32 Doğrulanmış CC0 1.0 Ses Klibi (`Audio/Assets/`)**:
  - Kenney Impact/RPG/UI ve receptron CC0 kaynaklarından mono 16 kHz 4-bit IMA-ADPCM (`90,8 KB` ham / `73,7 KB` gzip), sıfır ek Rust bağımlılığıyla gerçek zamanlı prosedürel DSP katmanına harmanlanır.
- **Badem Suyu, Hareket Hissi & 25 Farklı Sonsuz Harita**:
  - Özel torna silüetli **Badem Suyu şişesi** (`MaterialId::AlmondLabel`), 9V pil, glowstick, saha raporu + `Cassette_Player`/`Old_Camcorder`.
  - Dikey zıplama fiziği, eğilme/kalkma yayı, iniş çökmesi, 10 yüzeye duyarlı sesler, `u_transition_fx` noclip darbesi ve 38 PBR materyal.
- **Faz 3 — Profil, Google Giriş, Kozmetik Mağaza, Ayak İzleri & Savaş Bileti**:
  - Gerçek Android Credential Manager (`androidx.credentials 1.6.0` + `googleid 1.2.1`) Google Giriş altyapısı (`-PgoogleWebClientId` eklendiğinde aktif; eksikse şeffaf Misafir/Yerel profil).
  - Kalıcı XP / Seviye / Badem Puanı (`BP`) ekonomisi, 20 aşamalı *Sezon 01: Sarı Koridorlar* Savaş Bileti ve maç sonu otomatik ödül kartı.
  - 3B oyun içine bağlı **8 Hazmat Kostümü** (`suit_skin_id`), **6 Ayak İzi Efekti** (`footprint_style_id`, 96 yuvalı ring buffer) ve **6 Operatör Afişi**.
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
cargo test --workspace                     # 30/30 test (Audio 12 + Core 10 + Server 8)
cargo run --release -p backrooms-preview   # 31 adet 1280x720 GLES 3.0 PNG önizleme üretir
./Build_Android.sh                         # arm64-v8a + x86_64 .so + 16KB kontrol + imzalı APK
```

## Belgeler
- [`Native_Interface_Contract.md`](Native_Interface_Contract.md) · [`Level_Research_Document.md`](Level_Research_Document.md) · [`Asset_Credits.md`](Renderer/Assets/Asset_Credits.md) · [`Asset_Manifest.md`](Renderer/Assets/Asset_Manifest.md) · [`Server_Setup_Guide.md`](Deploy/Server_Setup_Guide.md)
