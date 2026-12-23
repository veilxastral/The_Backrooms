# BACKROOMS: LIMINAL — v3.0.0

Android 11–17 (`minSdk 30`–`targetSdk 37`), yalnızca **64-bit (`arm64-v8a` & `x86_64`)** ve **16 KB ELF/ZIP sayfa hizalamalı** 3B çok oyunculu *The Backrooms* oyunu.

> **Sunucu Uyumluluğu (`v3.0.0`):** `crates/backrooms-server/` ve `crates/backrooms-core/src/proto.rs` **sıfır satır değiştirilmeden** korunmuştur; `v2.0.0` otoriter sunucu ikilisi (`target/release/backrooms-server`, 1.6 MB) `v3.0.0` istemcisiyle birebir uyumludur.

## Öne Çıkan Özellikler (v3.0.0)
- **17 Doğrulanmış Poly Haven CC0 1.0 3B Model (`backrooms-renderer`)**:
  - `v2.0.0`'daki 5 modele ek olarak **12 yeni optimize CC0 `.bmesh` v1 modeli** eklendi (`cardboard_box_01`, `wooden_crate_01`, `steel_frame_shelves_01`, `fire_extinguisher_01`, `monobloc_chair_01`, `school_chair_01`, `classic_nightstand_01`, `metal_trash_can`, `security_camera_01`, `cassette_player`, `vintage_flashlight`, `plastic_thermos`).
  - Yüksek poligonlu kaynak modeller (16.952 üçgene kadar) uzamsal kümeleme ile 788–1.406 üçgene indirgenip gömülü Albedo + Normal XY + ORM dokularıyla paketlendi — toplam **2.482,4 KB ham (2,42 MB) / 1.685,7 KB gzip (1,65 MB)**. Tam kaynak ve lisans tablosu: [`CREDITS_ASSETS.md`](crates/backrooms-renderer/assets/CREDITS_ASSETS.md) · [`V3_MANIFEST.md`](crates/backrooms-renderer/assets/V3_MANIFEST.md).
- **Badem Suyu (Almond Water) & Hero Eşyalar**:
  - Özel torna silüetli **Badem Suyu şişesi** (`MaterialId::AlmondLabel` `M.E.G. · ALMOND WATER / BADEM SUYU` 5×7 piksel etiket, iç sıvı menisküsü, buzlu cam `alpha: 0.38`, emniyet halkalı kapak) ve dönüşümlü CC0 `plastic_thermos` matara.
  - Bakır uçlu 9V pil, cam ampullü & kordonlu kimyasal glowstick, `MaterialId::NotePaper` VHS saha raporu + CC0 `cassette_player`.
- **Eğilme · Zıplama · Kalkma · Geçişler (Core + Audio + Shader + HUD)**:
  - `backrooms-core`: Dikey zıplama fiziği (`vy`, yerçekimi `21.5`, `coyote_timer=0.11s`, `jump_buffer=0.12s`, tavan boşluk kilidi, düşük kondisyon sıçraması), eğilirken zıplamada otomatik kalkış, kritik sönümlü eğilme/kalkma yayı (`crouch_blend`) ve iniş çökmesi (`land_dip`). Solo modda simülasyon, Online modda dokunulmamış sunucuya karşı istemci tarafı eşdeğer dikey tahmin çalışır.
  - `backrooms-audio`: `JumpEffort`, 10 yüzeye duyarlı `LandThud`, `CrouchRustle { down }` ve VHS/noclip `LevelTransition` prosedürel sentezleri (`unsafe` yok, bellek tahsisi yok).
  - `backrooms-renderer`: `AnimClip::{Jump, Fall, Land}`, bel boşluğu kapalı birleşik karakter rigleri, dinamik FOV tepkisi (`+5.5°` sprint, `+2.0°` havada, `-3.5°` eğilme), 25 seviye arası yumuşak çapraz geçiş ve `POST_FS` içinde `u_transition_fx` VHS noclip bozulma darbesi.
  - `android/`: Zıplama butonu (`ACTION_JUMP = 9`, 16 JNI sembolü korundu), yaylı animasyonlu Eğil/Kalk butonu, duruş göstergesi (`AYAKTA`/`EĞİLİYOR`/`HAVADA`) ve `LevelTransitionOverlay`.
- **25 Farklı & Yüksek Kaliteli Sonsuz Harita + 38 PBR Materyal**:
  - `SplitMix64` tabanlı `16×16` hücrelik (`51.2m × 51.2m`) sınırsız `ChunkCoord(i32, i32)` akışı, 11 `TileType`, 28 `PropKind`, 6 özgün varlık (`Bacteria`, `Smiler`, `Hound`, `Partygoer`, `Skin-Stealer`, dost canlısı `PlushDino`).
  - `v3.0.0` ile **12 yeni 512×512 PBR doku** eklendi (toplam **38 `MaterialId`**), her seviye duvar/zemin/tavan/süpürgelik/UV/pozlama açısından birbirinden tamamen ayrıştırıldı.
- **Kişisel Mühendislik Skill'i**:
  - [`backrooms-gles3-asset-and-feel`](file:///home/antigravity/.gemini/skills/backrooms-gles3-asset-and-feel/SKILL.md) (CC0 `.bmesh` optimizasyonu, GLES 3.0 PBR, zıplama/eğilme hissi, 25 harita ayrıştırma ve 16 KB Android denetim standartları).
- **Otoriter Online Çok Oyunculu & Lobi (`backrooms-server` — Değiştirilmedi)**:
  - `GET /healthz`, `GET /api/rooms`, `GET /ws` (Tokio + Axum 0.8 + WebSocket JSON v1), 6 haneli oda kodları, 1–8 oyuncu, özel seed, `Sonsuz` / `Kaçış` modu, 25 seviye kilidi, otomatik host göçü, 30s yeniden bağlanma ve 20 Hz simülasyon + gömülü Solo yerel sunucu.

## Hızlı Çalıştırma

### 1. İmzalı APK Kurulumu (64-bit Telefon veya Emülatör)
```bash
adb install -r dist/BackroomsLiminal-v3.0.0-arm64-x86_64-release.apk
```
> Emülatörde varsayılan sunucu adresi `ws://10.0.2.2:8080/ws` olarak ayarlıdır. Fiziksel telefonda aynı Wi-Fi'deki bilgisayarınızın LAN IP'sini girin (`ws://192.168.1.X:8080/ws`).

### 2. Otoriter Çok Oyunculu Sunucuyu Başlatma (Değiştirilmedi)
```bash
./scripts/run_server.sh
# veya derlenmiş release ikili dosya ile:
PORT=8080 ./target/release/backrooms-server
# veya Docker ile:
docker build -f Dockerfile.server -t backrooms-server .
docker run --rm -p 8080:8080 -e PORT=8080 backrooms-server
```

### 3. Yeniden Derleme & Testler
```bash
cargo test --workspace
cargo run --release -p backrooms-preview   # 28 adet 1280x720 GLES 3.0 PNG önizleme üretir
./scripts/build_android.sh                 # arm64-v8a + x86_64 .so + 16KB kontrol + imzalı APK
```

## Üretim Çıktıları (`v3.0.0`)
- **APK (`v3.0.0`):** `dist/BackroomsLiminal-v3.0.0-arm64-x86_64-release.apk` (`11.55 MB` / `11.0 MiB`, `11.549.333` bayt, V3 RSA-4096 imzalı, `versionCode=3`, `minSdk 30`–`targetSdk 37`, `arm64-v8a` & `x86_64`, 16 KB ELF & ZIP hizalı)
  - SHA-256: `065d580e93b737da9914568c8732b4c5eccaa5382ca2bc784adaeed2ec73c8b4`
- **Sunucu (Dokunulmadı):** `target/release/backrooms-server` (`1.6 MB`) + `Dockerfile.server`
- **Görsel Önizlemeler:** `previews/*.png` (**28 adet** 1280×720 gerçek GLES 3.0 ekran görüntüsü: 25 seviye + Badem Suyu/Eşyalar + Eğilme/Zıplama + Noclip Geçiş FX)
- **Varlık & Araştırma Belgeleri:** [`CREDITS_ASSETS.md`](crates/backrooms-renderer/assets/CREDITS_ASSETS.md) · [`V3_MANIFEST.md`](crates/backrooms-renderer/assets/V3_MANIFEST.md) · [`RESEARCH_V2.md`](RESEARCH_V2.md)
- **Test Özeti:** `cargo test --workspace` → **29 / 29 geçti** (`backrooms-audio` 11/11, `backrooms-core` 10/10, `backrooms-server` unit 6/6, `backrooms-server` entegrasyon 2/2)
- **İmza Anahtarı:** `signing/liminal-release.p12` (`.gitignore` ile korunuyor; sertifika SHA-256: `febb986358e48aa2d5cdc03b57898fb4edec60e37292bbff3a8eb51f86bb41d1`)
