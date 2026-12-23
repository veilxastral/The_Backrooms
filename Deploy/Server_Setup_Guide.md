# BACKROOMS: LIMINAL — Contabo Debian 13 VPS Kurulum Rehberi (`77.216.133.227`)

- **Alt alan adı:** `backrooms.eaquel.blahaj.tr`
- **Destek e-postası:** `eaquelxonline@gmail.com`
- **Paket adı:** `com.the.backrooms`

## 1. `ss -tlnp` Analizi (Doğrulanan Port Haritan)
| Port / Adres | Servis | Dokunulacak mı? |
|---|---|---|
| `0.0.0.0:80`, `0.0.0.0:443` | **nginx** | Yalnızca yeni `backrooms` config eklenecek |
| `127.0.0.1:10443` | **nginx** (iç HTTPS — büyük olasılıkla `stream {}` SNI hedefi!) | Kontrol edip Option A kullan |
| `0.0.0.0:2053`, `0.0.0.0:8443` | **nginx** | **Dokunma** |
| `127.0.0.1:4431–4435`, `10000`, `10085` | **xray** | **Dokunma** |
| `0.0.0.0:9929`, `127.0.0.1:18080` | **freedom-server** | **Dokunma** |
| `127.0.0.1:10001` | `python3` | **Dokunma** |
| **`127.0.0.1:8088`** | **BOŞ** | **`backrooms-server` burada çalışacak!** |

## 2. Önce Nginx'te `stream {}` ve `10443` Kontrolü Yap
```bash
grep -rn "10443\|ssl_preread\|stream\|proxy_protocol" /etc/nginx/
```
- Eğer `stream { map $ssl_preread_server_name ... }` port `443`'ü tutuyorsa:
  1. `map` içine şu satırı ekle:
     `backrooms.eaquel.blahaj.tr    127.0.0.1:10443;`
  2. `nginx-backrooms.conf.example` içinde **OPTION A** (`listen 127.0.0.1:10443 ssl;`) kullan (`proxy_protocol` varsa onu da ekle!).
  3. **Sertifikayı `--nginx` yerine `--webroot` ile al** (`stream{}` bozulmasın!).
- Eğer `stream {}` yoksa `OPTION B` (`listen 443 ssl;`) kullan.

## 3. DNS Kaydı (`blahaj.tr` paneli / Cloudflare)
- `A` kaydı: `backrooms.eaquel` → `77.216.133.227`
- `Proxy` (turuncu bulut) açık olabilir; WebSocket (`wss://`) desteklenir.

## 4. Sunucuda `backrooms` Kullanıcısı + Dosyalar
```bash
useradd --system --no-create-home --shell /usr/sbin/nologin backrooms
mkdir -p /opt/backrooms /var/www/backrooms-site
```
Kendi bilgisayarından yükle:
```bash
scp -r Site/* root@77.216.133.227:/var/www/backrooms-site/
scp target/release/backrooms-server root@77.216.133.227:/opt/backrooms/
scp Deploy/Backrooms_Server.service root@77.216.133.227:/etc/systemd/system/backrooms-server.service
```
Sunucuda başlat:
```bash
chown -R backrooms:backrooms /opt/backrooms
chmod 755 /opt/backrooms/backrooms-server
chmod -R a+rX /var/www/backrooms-site
systemctl daemon-reload
systemctl enable --now backrooms-server
curl -fsS http://127.0.0.1:8088/healthz
```

## 5. Nginx + TLS Sertifikası
```bash
cp Deploy/Nginx_Configuration.example /etc/nginx/sites-available/backrooms.conf
# Önce dosyayı açıp OPTION A / OPTION B seçimini ve proxy_protocol durumunu kontrol et!
ln -sf /etc/nginx/sites-available/backrooms.conf /etc/nginx/sites-enabled/
nginx -t && systemctl reload nginx

# Webroot ile Let's Encrypt sertifikası:
certbot certonly --webroot -w /var/www/backrooms-site -d backrooms.eaquel.blahaj.tr
nginx -t && systemctl reload nginx
```

## 6. Canlı Testler
```bash
curl -fsS https://backrooms.eaquel.blahaj.tr/healthz
curl -fsS https://backrooms.eaquel.blahaj.tr/api/rooms
curl -fsI https://backrooms.eaquel.blahaj.tr/privacy.html
curl -fsI https://backrooms.eaquel.blahaj.tr/delete-account.html
```
Google Play Console URL'lerin (hazır olduğunda):
- **Gizlilik Politikası:** `https://backrooms.eaquel.blahaj.tr/privacy.html`
- **Hesap / Veri Silme:** `https://backrooms.eaquel.blahaj.tr/delete-account.html`
- **Destek Web:** `https://backrooms.eaquel.blahaj.tr/`
- **Destek E-posta:** `eaquelxonline@gmail.com`

## 7. Güvenlik Notları
- `ufw` ile `8088` portunu **dışarı açma** (yalnızca `127.0.0.1`!).
- Tailscale zaten aktif (`tailscaled`) — yönetim için SSH'ı `tailscale0` üzerinden sınırlamayı veya SSH key + `PermitRootLogin prohibit-password` kullanmayı düşünebilirsin.
- `logrotate` ayarı: Gizlilik politikasındaki "en fazla 30 gün" sözüne uymak için `/etc/logrotate.d/nginx` günlük rotasyonunu `rotate 30` tut.
