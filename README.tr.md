<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <b>Türkçe</b>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Rust'de sıfırdan oluşturulmuş Windows 10 ve 11 için canlı duvar kağıtları.</b><br>
  Masaüstü simgelerinizin arkasında video, hareketsiz görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine sahneleri.<br>
  Her ekran için bir stüdyo, 31 masaüstü widget'ı ve motorun ne yaptığına canlı bir bakış.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="En son sürüm"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MİT Lisansı"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="Stüdyo: kitaplık, durum çubuğunda oynayan duvar kağıdı, seçili olanın denetimleri" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Kurulum</b></a> ·
  <a href="#what-it-does"><b>Ne işe yarar</b></a> ·
  <a href="#screenshots"><b>Ekran görüntüleri</b></a> ·
  <a href="#benchmarks"><b>Ölçümler</b></a> ·
  <a href="#build"><b>Derleme</b></a>
</p>

<a id="install"></a>
## Kurulum

**Windows 10 (sürüm 2004 veya daha yeni) veya Direct3D 11 GPU ile Windows 11, x64.** Web duvar kağıtları WebView2 kullanır. [v0.5.1 sürümünden](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) indirin:

| [Kurulum dosyası](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.1/rustywallpaper-0.5.1-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.1/rustywallpaper-0.5.1-x64.zip) |
|---|---|
| `rustywallpaper-0.5.1-setup-x64.exe` | `rustywallpaper-0.5.1-x64.zip` |
| `%LOCALAPPDATA%\Programs\RustyWallpaper`'ye kullanıcı başına kurulum, Başlat menüsü kısayolu, isteğe bağlı masaüstü simgesi ve kaldırma girişi. Yönetici hakları yok. | `rustywallpaper.exe`'yi herhangi bir yerde açın ve çalıştırın. `rustywallpaper.exe` ve `rustywallpaper-engine.exe`'yi bir arada tutun; stüdyo motoru kendisi başlatır. |

`%LOCALAPPDATA%\RustyWallpaper` içindeki kitaplığınız ve ayarlarınız kaldırmadan sonra da korunur. İkili dosyalar imzalı olmadığı için SmartScreen bir kez sorabilir.

## Öne Çıkanlar

| Duvar kağıtları ve sahneler | Ekranlar ve çalma listeleri | Oynatma kontrolleri |
|---|---|---|
| Video, hareketsiz görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine sahneleri tek bir kitaplıkta. Explorer'ın arkasında ve rustyfiles'nin kabuk modunda çalışır. | **Win+T** üzerinde her yerden ekran başına duvar kağıtları ve çalma listeleri, Klonlama ve Yayma düzenleri, bir monitör haritası ve duvar kağıdı seçici. | 31 masaüstü widget'ı, 4 sığdırma modu, geçişler, hız, ses, çerçeve sınırı, duraklatma kuralları, gündüz/gece duvar kağıdı ve vurgu rengi. |

- **Durumu gösteren bir stüdyo.** Başlık çubuğundaki durum etiketi, hangi duvar kağıdının çalıştığını ve neden duraklatıldığını belirtir. Her bir ekranı görmek için üzerine gelin.
- **Klavye.** **Ctrl+K** komut paletini açar; **Ctrl+Shift+P** Tercihler'i açar; **Win+T** tam ekran duvar kağıdı seçiciyi açar.
- **Gerçek sayıların yer aldığı bir performans sayfası.** Canlı motor CPU'su (bir çekirdeğin yüzdesi), bellek, mevcut hız, kod çözücü sayısı ve çalışma süresi, son bir dakikanın izi ve bu bilgisayarın desteklediği ön ayar.
- **Ağır video için daha hafif kopyalar.** Daha küçük bir ffmpeg kopyası oluşturun, bunu orijinalin yerine oynatın ve orijinale dokunmadan saklayın.
- **Gerçekten düzenlenebilir sahneler.** Wallpaper Engine `.pkg` sahneleri katmanları, efektleri, parçacıkları ve komut dosyalarıyla çalışır; sahne kullanıcı özellikleri Inspector'da düzenlenir.
- **4K videoda bellek.** Üç ekrandaki bir 4K video, frame-rust'nin libmpv ardışık düzeni için 1.877 MB'a karşılık burada 272-273 MB özel bellek kullanır; bkz. [Karşılaştırmalar](#benchmarks).
- **Daha fazla kontrol.** Otomatik duraklatma kuralları, pil ve uzak oturum kuralları, gündüz/gece programları, oynatma listesini karıştırma ve döngüleme, kurulum dosyasını dışa ve içe aktarma.

<a id="screenshots"></a>
## Ekran görüntüleri

| Bileşenler | Ekranlar |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Bileşenler: aktif masaüstü widget'ları ve canlı önizlemeler" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Ekranlar: haritayı ve ekrana özel duvar kağıdı kartlarını izleyin" width="100%"> |
| **31 widget:** saatler, dünya saatleri, ekolayzır kartları, düzen düzenleyici ve canlı önizlemeler. | **Her monitör kendi başına:** düzeni eşleyin, ekran başına bir duvar kağıdı atayın ve ardından duvar kağıtlarını haritaya sürükleyin. |
| **Tercihler** | **Performans** |
| <img src="docs/screenshots/studio-preferences.png" alt="Tercihler: görünüm, oynatma ve daha hafif kopyalar" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performans: canlı motor trendi ve oynatma ön ayarları" width="100%"> |
| Vurgu rengi, yazı tipi, metin boyutu, animasyonlar, geçişler, oynatma ve daha hafif kopyalar. | Canlı CPU ve bellek izi, kalite ön ayarları, kare hızı, işleme boyutu ve kalite düzenleyici. |

<a id="what-it-does"></a>
## Ne işe yarar

- **Duvar kağıtlarını seçin.** Video, hareketsiz görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine `.pkg` sahneleri. **+ Ekle** ile bunları ekleyin veya pencereye dosya veya klasörleri bırakın; `%LOCALAPPDATA%\RustyWallpaper\library`'de kalırlar.
- **Uygula ve yerleştir.** Seçilen duvar kağıdını **Uygula** ile ekrana koy. Her ekranın kendi duvar kağıdı ya da çalma listesi olabilir; **Klon** ve **Span** modları da vardır.
- **Oynatmayı ayarlayın.** Sığdır, doldur, uzat ve ortala; oynatma hızı; çapraz geçiş veya daire ortaya çıkarma geçişleri; beş görsel ayarlama; ses; kare hızı sınırı; duraklatma kuralları; gündüz/gece duvar kağıdı; vurgu rengi.
- **Widget'ları kullanın.** Saatler, dünya saatleri ve ekolayzır dahil 31 masaüstü widget'ı. Paylaşılan düzeni veya duvar kağıdının kendi düzenini seçin, ardından widget'ın önizlemesini ve konumunu düzenleyin.
- **Klavyeden kontrol.** **Ctrl+K** komut paletini açar: bir duvar kağıdının adını yazın ve uygulamak için Enter tuşuna basın; ayrıca **Ekranlara Git** ve **Sesleri kapat/aç** özelliklerini de ekler. **Ctrl+Shift+P** Tercihler'i açar; **Win+T** duvar kağıdı seçiciyi herhangi bir yerde açar.
- **Performans.** Sayfa, canlı maliyet kartıyla açılır: son dakikadaki motor CPU'su (bir çekirdeğin yüzdesi), mevcut hız, bellek, kod çözücüler ve çalışma süresi, bu bilgisayarın desteklediği kalite ön ayarıyla.
- **Daha hafif kopyalar.** Büyük boyutlu videolar için daha hafif bir ffmpeg kopyası oluşturun ve onun yerine onu oynatın.
- **Hataları geri alın.** Bir çalma listesini silmek veya temizlemek, bir çalma listesi öğesini kaldırmak ve Varsayılanları sıfırlamak, altı saniyelik bir Geri Al bildirimi bırakır.
- **Taşınabilir kurulum.** Duvar kağıtları atayın, bir çalma listesi kaydedin, bir kurulum dosyasını dışa aktarın ve başka bir bilgisayara aktarın. Güncelleme kontrolü yalnızca daha yeni bir sürümü bildirir; hiçbir şey kendi kendine indirilmez veya kurulmaz.

### 0.5.1'de yenilikler

- Başlık çubuğundaki etiket duvar kağıdının neden duraklatıldığını söyler ("Duraklatıldı · bu ekranda tam ekran", "Duraklatıldı · uygulama kuralıyla duraklatıldı") ve üzerine gelince her ekranı listeler.
- Kitaplıktaki kartlarda tür rozeti (Video, Sahne, Web, GIF, Görüntü) bulunur; üzerine gelince dosya boyutu görünür.
- Ctrl+Shift+P'nin yanında Ctrl+K da komut paletini açar; duvar kağıdının adını yazınca listede çıkar, Enter uygular. Ayrıca "Ekranlara git" ve Sesi kapat / aç eklendi.
- Bir oynatma listesini silmek ya da boşaltmak, listeden öğe çıkarmak ve Varsayılanları sıfırlamak altı saniyelik Geri Al düğmeli bir bildirim bırakır.
- Ekranlar sayfasında, haritanın üstündeki Duvar kağıtları kartı sürüklenebilir: bir duvar kağıdını bir monitöre bırakın, o ekran onu alır.
- Performans sayfası canlı maliyet kartıyla açılır: motorun kendi CPU kullanımı (tek çekirdeğin yüzdesi, 2 saniyede bir ölçülür) son dakika için çubuk çizgi olarak, ve bu PC'nin kademesine uyan kalite ön ayarı tek tıkla.
- Boş kitaplık boş kalmak yerine dosya bırakmaya davet eder.

<a id="benchmarks"></a>
## Ölçümler

2026-12-23'te bu makinede ölçüldü: i7-7700K, GTX 1080, 16 GB RAM, toplam 5040x1920 üç ekran. Her çalışma 10 saniyelik örnekten önce oturması beklendi. CPU tek çekirdeğin payı; bellek özel baytlar.

| İş yükü, üç çıktı | RustyWallpaper CPU | RustyWallpaper özel MB | frame-rust 2.3.3 CPU | frame-rust özel MB |
|---|--:|--:|--:|--:|
| 4K video | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Animasyonlu 2 katmanlı `.pkg` sahnesi | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| Statik 2 katmanlı `.pkg` sahnesi | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- Her biri iki çalışma. frame-rust'ın video satırı kendi getirdiği `libmpv-2.dll` (libmpv 2.7), `gpu-next-zero-copy` arka ucu ve üç çıkışta da donanımsal çözme ile: %16.9 ve 1877 MB özel bellek; burada %12.0-12.4 ve 272-273 MB.
- İkisi de sabit bir sahneyi ilk karesinden sonra park eder: bir kez çizim, GPU boşta, çalışma kümesi kırpılır, sonra bir şey değişene kadar hiçbir şey. frame-tools olayları bekler; bu motor saniyede iki kez uyanıp bakar.

<details>
<summary><b>Her ölçüm ve nasıl alındığı</b></summary>

Aynı sahneler, çalışma kümesi ile özel bellek karşılaştırması (30 fps, 3 çıkış):

| Program | Çalışma kümesi MB | Özel MB |
|---|---|---|
| RustyWallpaper motoru, hareketli `.pkg` | 112 | 163 |
| RustyWallpaper motoru, sabit `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, hareketli `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, sabit `.pkg` | 2 / 4 | 145 |

Gerçek Wallpaper Engine sahnesi: "Stray Feline" (Atölye 3085606089: 13 katman, 2 efekt, 2 parçacık sistemi, 1 kukla, 8 betik), 30 fps, 70 saniye oturduktan sonra 5 tane 8 saniyelik örnek, medyan (aralık):

| Program | Ekranlar (çözünürlük) | CPU (tek çekirdeğin %) | Çalışma kümesi MB | Özel MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper motoru | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper motoru | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- İkisi de varsayılan olarak her ekranı kapsar. Tek ekranlı satırlarda her motorun kendi ayarı kullanılır: frame-rust `--monitor`, bu motor `behavior.only_output` = `"primary"` (stüdyonun tek çıkış seçeneği, bir ekranın kararlı kimliğini de kabul eder). Ad eşleşmezse tüm çıkışlara düşer. frame-tools `--fps 30 --no-pause --mute` ile, bu motor varsayılan 30 fps ile çalıştı.
- Oturma beklemesi çalışma kümesi için önemli: bu motor onu açılıştan sonra ve ardından her 60 saniyede kırpar; başlatmadan 12 saniye sonra alınan örnek, kararlı 37-40 MB yerine kırpma öncesi değeri (üç ekranda 191-195 MB) okur.
- CPU aralıkları geniş ve çakışıyor; iki motor arasındaki farklar bu sahnenin çalışmadan çalışmaya yayılımı içinde. Özel bellek yakın: yeni bir sahnenin ilk karesinden sonra bu motor betik çöpünü toplar ve çalışma kümesini kırpar (frame-tools yüklenirken aynısını yapar). Bu, üç ekranlık sayıyı 299-301 MB'dan 290-294 MB'a indirdi, frame-tools'ta 289-294 MB; tek ekranlık sayı değişmedi (öncesi ve sonrası 259 MB), yani üç ekrandaki kazanç küçük. Tek ekran: 260 MB, frame-tools'ta 254 MB.
- Wallpaper Engine'in kendisi (`wallpaper64.exe`) burada kurulu değil, o satır ölçülemez. frame-rust'ın README'si aynı sahneyi başka bir makinede Ryzen 9 8945H / Radeon 780M, 1080p30 için frame-rust'ta 44.9 MB çalışma kümesi / 226.0 MB özel, Wallpaper Engine'de 202.3 / 308.6 MB olarak veriyor.

</details>

## Kullanım

- **Duvar kağıdı eklemek** için **+ Ekle**'ye basın ya da dosyaları, klasörleri pencerenin üzerine bırakın. `%LOCALAPPDATA%\RustyWallpaper\library` içinde kalırlar.
- **Uygula** seçili duvar kağıdını ekrana koyar. Her ekranın kendi duvar kağıdı ya da oynatma listesi olabilir (Kopyala ve Yay modları da var).
- **Win+T** her yerden tam ekran duvar kağıdı seçicisini açar. Bildirim alanı simgesi stüdyoyu geri getirir.
- **Tercihler**: soldurma ya da daireyle açılma geçişi, hız, sığdırma, beş görüntü ayarı, ses, fps sınırı ve duraklatma kuralları, gündüz/gece duvar kağıdı, vurgu rengi, başlangıç, güncelleme denetimi.
- **Ekstralar**: 31 masaüstü bileşeni, Inspector'da düzenlenen sahne kullanıcı özellikleri, çok büyük videolar için ffmpeg "hafif" kopyası, Performans sayfasında kalite ön ayarları ve canlı sayaçlar.
- Güncelleme denetimi yalnızca daha yeni bir sürüm olduğunu bildirir; hiçbir şey kendi kendine indirilmez ya da kurulmaz.

## Sınırlar

- Atölye ya da topluluk tarayıcısı yok; bir kurulumu paylaşmak medya dosyalarını dışa aktarılmış kurulum dosyasıyla birlikte göndermek demek.
- Uygulama türü Wallpaper Engine projeleri çalışmaz; web ve sahne projeleri çalışır.
- Windows 11 x64 üzerinde oluşturulmuş ve test edilmiştir. Windows 10'de stüdyo Sağlam görünüme geri dönüyor ve henüz gerçek Windows 10 donanımı üzerinde çalıştırılmadı.

<a id="build"></a>
## Derleme

```
cargo build --release
```

`rustywallpaper.exe` (stüdyo, kök paket) ve `rustywallpaper-engine.exe` (`litewall-runtime`) üretilir. `python tools/make_installer.py --version 0.5.1` bu iki dosyadan kurulum exe'sini oluşturur (Inno Setup 6 gerekir); `python tools/package_addon.py` zip dosyasını oluşturur. `--selector`, `--resident`, `--export-setup` ve `--import-setup` stüdyonun bayraklarıdır; `rustywallpaper-engine.exe --status` derlemeyi ve durumu yazdırır, `--help` moturun komutlarını listeler.

## Topluluk

Sorular, fikirler ya da gösterilmeye değer bir duvar kağıdı: [Discord'a gelin](https://discord.gg/wj9ycNgHV6).

## Lisans

MIT; `LICENSE` dosyasına bakın. Aktarılan crate'ler ve lisansları `THIRD_PARTY_NOTICES.md` içinde listelenir.
