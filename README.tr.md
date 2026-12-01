# Muster Task Manager

[![build](https://github.com/smyrna-pergamum/muster-task-manager/actions/workflows/build.yml/badge.svg)](https://github.com/smyrna-pergamum/muster-task-manager/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/smyrna-pergamum/muster-task-manager)](https://github.com/smyrna-pergamum/muster-task-manager/releases)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) · **Türkçe** · [Deutsch](README.de.md)

**Muster Task Manager**, **Windows, Linux ve macOS** için platformlar arası bir süreç ve kaynak yöneticisidir.
Çalışan her süreci canlı CPU, bellek, iş parçacığı (thread) ve disk G/Ç değerleriyle gösterir; tek bir süreci ya da
bütün süreç ağacını güvenle sonlandırır, önceliği değiştirir. Bunun yanında canlı performans grafikleri, başlangıç
girdileri, kullanıcı başına kaynak kullanımı ve (Windows'ta) hizmet denetimi sunar — hepsi Tauri 2 ve Rust ile
yazılmış, hızlı ve yerel tek bir masaüstü uygulamasında.

![Muster Task Manager — Süreçler görünümü](docs/screenshots/processes.png)

## Özellikler

| Görünüm | Ne yapar |
| --- | --- |
| **Processes (Süreçler)** | Her süreç için makinenin toplamına göre CPU payı, bellek, iş parçacığı, disk okuma / yazma, üst süreç (PID), kullanıcı ve durum. Sıralama, filtreleme, CSV dışa aktarma. Bir satıra tıklayınca ayrıntı paneli açılır (öncelik, çalışma dizini, komut satırı, alt süreçler); sağ tıkla işlemler menüsü gelir. |
| **Performance (Performans)** | Canlı CPU / bellek / disk / ağ göstergeleri, 2 dakikalık CPU + bellek geçmişi, çekirdek başına yük, bellek dağılımı, takas alanı (swap), çalışma süresi. |
| **Startup (Başlangıç)** | Açılışta başlayan girdiler, kaynağı ve kapsamıyla: Kayıt Defteri `Run` anahtarları ve Başlangıç klasörleri (Windows), XDG autostart (Linux), LaunchAgents / LaunchDaemons (macOS). |
| **Users (Kullanıcılar)** | Kullanıcı başına toplanmış CPU, bellek ve disk G/Ç; ayrıca işletim sisteminin bildiği yerel hesaplar ve oturum açık olup olmadıkları. |
| **Services (Hizmetler)** *(Windows)* | Windows hizmetleri: durum, başlangıç türü, PID ve hesap; başlat / durdur / yeniden başlat. Linux ve macOS'ta bu görünüm gizlenir. |

Ayrıca: **Görevi sonlandır / Süreç ağacını sonlandır**, **öncelik denetimi** (Idle · Below normal · Normal ·
Above normal · High), **Dosya konumunu aç**, **HTML sistem raporu** dışa aktarma, komut paleti (`Ctrl K`), açık / koyu
tema ve klavye kısayolları (`Alt 1…5` görünümler, `F5` yenile, `Ctrl Shift L` tema).

> Arayüz şu an İngilizcedir; Türkçe arayüz [yol haritasında](#yol-haritası).

## Ekran görüntüleri

| Performans | Süreç ayrıntıları |
| --- | --- |
| ![Performans görünümü](docs/screenshots/performance.png) | ![Süreç ayrıntı paneli](docs/screenshots/process-details.png) |
| **Kullanıcılar** | **Başlangıç** |
| ![Kullanıcılar görünümü](docs/screenshots/users.png) | ![Başlangıç görünümü](docs/screenshots/startup.png) |

<sub>Ekran görüntüleri gerçek bir makineden değil, yerleşik demo veri setinden (`npm run dev`) alınmıştır.</sub>

## Güvenlik

- **Önce onay** — bir süreci ya da ağacı sonlandırmak, bir hizmeti durdurmak / yeniden başlatmak her zaman onay ister.
- **PID tekrar kullanımına karşı koruma** — her işlem, uygulanmadan hemen önce hedefin PID'ini *ve* başlangıç zamanını
  yeniden kontrol eder.
- **Korunan süreçler** — kritik sistem süreçleri (ör. Windows'ta `csrss.exe`, `lsass.exe`, `System`; Linux'ta PID 1 ve
  çekirdek iş parçacıkları; macOS'ta `kernel_task`, `launchd`, `WindowServer`) ve Muster'ın kendisi reddedilir.
- **Önce alt süreçler** — "Süreç ağacını sonlandır" en alttaki alt süreçlerden başlar.
- **Sessiz yetki yükseltme yok** — Windows'ta yönetici hakkı gerektiren işlemler açık bir UAC yeniden başlatması önerir;
  Linux / macOS'ta uygulamayı `sudo` ile veya yönetici hesabıyla başlatın.
- **Yalnızca yerel** — Muster hiçbir ağ bağlantısı kurmaz; dışa aktarımlar `İndirilenler` (Downloads) klasörüne yazılır.

## Kurulum

Sisteminize uygun kurulum dosyasını [Releases](https://github.com/smyrna-pergamum/muster-task-manager/releases)
sayfasından indirin:

| Platform | Paket |
| --- | --- |
| Windows 10 / 11 (x64) | `.exe` (NSIS) veya `.msi` |
| Linux (x64) | `.deb` veya `.rpm` |
| macOS 11+ (Apple Silicon / Intel) | `.dmg` |

> Kurulum dosyaları henüz kod imzalı değil. İlk açılışta Windows SmartScreen ("Ek bilgi → Yine de çalıştır") ve macOS
> Gatekeeper (sağ tık → Aç) bir uyarı gösterir.

## Geliştirme

Gereksinimler: [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (stable) ve
[Tauri 2 ön koşulları](https://v2.tauri.app/start/prerequisites/) (Windows'ta WebView2, Linux'ta WebKitGTK 4.1).

```bash
npm install
npm run dev          # http://127.0.0.1:5173 adresinde, açıkça etiketlenmiş demo verisiyle tarayıcı önizlemesi
npm run tauri dev    # canlı verilerle masaüstü uygulaması
npm run build        # üretim frontend derlemesi (dist/)
npm run tauri build  # bu platform için kurulum dosyaları
npm run icons        # simgeleri design/icon-1024.png dosyasından yeniden üret
```

Backend kontrolleri:

```bash
cd src-tauri
cargo clippy --all-targets -- -D warnings
cargo test
```

### Proje yapısı

```
src/                 Frontend (sade JavaScript + Vite, framework yok)
  main.js            Kabuk: gezinme, canlı telemetri, komut paleti, rapor dışa aktarma
  api.js             Tauri IPC köprüsü (normal tarayıcıda demo.js'e düşer)
  ui.js              Tablolar, diyaloglar, ayrıntı paneli, bildirimler ve SVG grafikler
  pages/             processes · performance · startup · users · services
src-tauri/src/       Rust backend
  sampler.rs         Her 2 sn'de bir anlık görüntü yayınlayan arka plan iş parçacığı (sysinfo)
  actions.rs         Görevi / ağacı sonlandırma, öncelik, süreç ayrıntıları
  tree.rs            Alt süreç taraması ve korunan süreç kuralları
  startup.rs         Run anahtarları, Başlangıç klasörleri, XDG autostart, launchd ayrıştırıcıları
  accounts.rs        Kullanıcı başına toplamlar ve yerel hesaplar
  services.rs        PowerShell / CIM ile Windows hizmetleri
  platform.rs        Yetki yükseltme, öncelik, iş parçacığı sayıları, "dosya konumunu aç"
```

## Derleme ve sürüm

GitHub Actions ([`build.yml`](.github/workflows/build.yml)), her push ve pull request'te Windows, Linux ve macOS
üzerinde frontend derlemesini, `cargo clippy` ve `cargo test` adımlarını çalıştırır. Bir `v*.*.*` etiketi itildiğinde
ayrıca kurulum dosyalarını (Windows NSIS / MSI, Linux deb / rpm, arm64 ve x64 için macOS dmg) derler ve
[`.github/release-notes.md`](.github/release-notes.md) ile bir GitHub sürümü olarak yayınlar.

## Yol haritası

Planlanan — henüz uygulanmadı. Fikirlere ve pull request'lere açığız.

- [ ] Süreç listesi için **ağaç görünümü** (açılıp kapanan üst / alt süreç hiyerarşisi)
- [ ] Bağdaştırıcı ve süreç başına **GPU** kullanımı ve video belleği
- [ ] **Süreç başına ağ** etkinliği (bağlantılar ve aktarım hızı)
- [ ] **Yerel yapay zekâ servisleri**: çalışan [Ollama](https://ollama.com) / [llama.cpp](https://github.com/ggml-org/llama.cpp)
      sunucularını algılama, yüklü modelleri CPU, RAM ve VRAM kullanımlarıyla gösterme
- [ ] **Başlangıç girdilerini etkinleştirme / devre dışı bırakma** (özgün girdinin yedeğiyle)
- [ ] **Kaynak geçmişi**: CPU / bellek / disk örneklerini saatlerce kaydetme ve dışa aktarma
- [ ] **Yerelleştirilmiş arayüz** (Türkçe ve Almanca)
- [ ] **Kod imzalı** Windows ve macOS kurulum dosyaları

## Katkıda bulunma

Katkılarınızı bekliyoruz — hata bildirimleri, fikirler ve pull request'ler.

1. Küçük bir düzeltmeden büyük her şey için **önce bir issue açın**, yaklaşım üzerinde anlaşalım.
2. Depoyu fork'layın ve `main`'den bir dal açın (`fix/…`, `feat/…`, `docs/…`).
3. Projeyi [Geliştirme](#geliştirme) bölümündeki gibi kurun. Arayüz üzerinde çalışmanın en hızlı yolu tarayıcı
   önizlemesidir (`npm run dev`); açıkça etiketlenmiş bir demo veri seti kullanır.
4. Pull request açmadan önce şunların geçtiğinden emin olun:
   ```bash
   npm run build
   cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test
   ```
5. Pull request'leri odaklı tutun, **neyin** ve **neden** değiştiğini yazın; arayüz değişikliklerine ekran görüntüsü ekleyin.

Temel kurallar:

- **Önce güvenlik** — bir şeyi sonlandıran, değiştiren ya da yetki yükselten her işlem onay istemeli, hedefi yeniden
  kontrol etmeli ve asla sessizce yetki yükseltmemelidir. Yeni korunan süreç kuralları `tree.rs` içinde bir birim
  testiyle gelir.
- **Telemetri yok** — Muster hiçbir yere veri göndermemelidir.
- **Platformlar arası** — platforma özgü kod Rust'ta `cfg(...)` arkasında durur ve arayüzde düzgünce devre dışı kalır.
- Commit mesajları [Conventional Commits](https://www.conventionalcommits.org) biçimini izler (`fix:`, `feat:`, `docs:` …).

Bir güvenlik sorunu mu buldunuz? Lütfen herkese açık bir issue yerine
[GitHub güvenlik bildirimi](https://github.com/smyrna-pergamum/muster-task-manager/security/advisories/new) üzerinden
gizli olarak bildirin.

## Lisans

[MIT](LICENSE) © 2026 smyrna-pergamum
