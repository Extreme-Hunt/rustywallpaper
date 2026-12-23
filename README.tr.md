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

# RustyWallpaper

Windows 11 x64'te masaüstü simgelerinin arkasında canlı duvar kağıtları: video, sabit görüntüler, GIF'ler, web sayfaları ve Wallpaper Engine sahneleri, seçip ayarlamak için bir stüdyo penceresiyle birlikte. Explorer altında ve rustyfiles'ın kabuk modunda çalışır.

![Stüdyo: kitaplık, durum çubuğunda oynayan duvar kağıdı, seçili olanın denetimleri](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Kurulum

[v0.5.1 sürümünden](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) birini seçin:

- **Kurulum dosyası**: `rustywallpaper-0.5.1-setup-x64.exe` dosyasını çalıştırın. Yönetici izni istemez, `%LOCALAPPDATA%\Programs\RustyWallpaper` klasörüne kurar, Başlat menüsü kısayolu (masaüstü simgesi isteğe bağlı) ve kaldırma girdisi ekler, ardından stüdyoyu başlatmayı önerir. `%LOCALAPPDATA%\RustyWallpaper` içindeki kitaplık ve ayarlar kaldırmadan sonra da kalır.
- **Zip**: `rustywallpaper-0.5.1-x64.zip` dosyasını herhangi bir klasöre çıkarın ve `rustywallpaper.exe` dosyasını çalıştırın. `rustywallpaper.exe` ile `rustywallpaper-engine.exe` yan yana dursun: moturu stüdyo kendisi başlatır.

Windows 11 x64 ve Direct3D 11 destekli bir ekran kartı gerekir; web duvar kağıtları WebView2 kullanır, Windows 11'de zaten vardır. İkili dosyalar imzasız olduğu için SmartScreen bir kez sorabilir.

## 0.5.1'de yenilikler

- Başlık çubuğundaki etiket duvar kağıdının neden duraklatıldığını söyler ("Duraklatıldı · bu ekranda tam ekran", "Duraklatıldı · uygulama kuralıyla duraklatıldı") ve üzerine gelince her ekranı listeler.
- Kitaplıktaki kartlarda tür rozeti (Video, Sahne, Web, GIF, Görüntü) bulunur; üzerine gelince dosya boyutu görünür.
- Ctrl+Shift+P'nin yanında Ctrl+K da komut paletini açar; duvar kağıdının adını yazınca listede çıkar, Enter uygular. Ayrıca "Ekranlara git" ve Sesi kapat / aç eklendi.
- Bir oynatma listesini silmek ya da boşaltmak, listeden öğe çıkarmak ve Varsayılanları sıfırlamak altı saniyelik Geri Al düğmeli bir bildirim bırakır.
- Ekranlar sayfasında, haritanın üstündeki Duvar kağıtları kartı sürüklenebilir: bir duvar kağıdını bir monitöre bırakın, o ekran onu alır.
- Performans sayfası canlı maliyet kartıyla açılır: moturun kendi CPU kullanımı (tek çekirdeğin yüzdesi, 2 saniyede bir ölçülür) son dakika için çubuk çizgi olarak, ve bu PC'nin kademesine uyan kalite ön ayarı tek tıkla.
- Boş kitaplık boş kalmak yerine dosya bırakmaya davet eder.

## Kullanım

- **Duvar kağıdı eklemek** için **+ Ekle**'ye basın ya da dosyaları, klasörleri pencerenin üzerine bırakın. `%LOCALAPPDATA%\RustyWallpaper\library` içinde kalırlar.
- **Uygula** seçili duvar kağıdını ekrana koyar. Her ekranın kendi duvar kağıdı ya da oynatma listesi olabilir (Kopyala ve Yay modları da var).
- **Win+T** her yerden tam ekran duvar kağıdı seçicisini açar. Bildirim alanı simgesi stüdyoyu geri getirir.
- **Tercihler**: soldurma ya da daireyle açılma geçişi, hız, sığdırma, beş görüntü ayarı, ses, fps sınırı ve duraklatma kuralları, gündüz/gece duvar kağıdı, vurgu rengi, başlangıç, güncelleme denetimi.
- **Ekstralar**: 31 masaüstü bileşeni, Inspector'da düzenlenen sahne kullanıcı özellikleri, çok büyük videolar için ffmpeg "hafif" kopyası, Performans sayfasında kalite ön ayarları ve canlı sayaçlar.
- Güncelleme denetimi yalnızca daha yeni bir sürüm olduğunu bildirir; hiçbir şey kendi kendine indirilmez ya da kurulmaz.

## Ölçümler

2026-12-23'te bu makinede ölçüldü: i7-7700K, GTX 1080, 16 GB RAM, toplam 5040x1920 üç ekran. Her çalışma 10 saniyelik örnekten önce oturması beklendi. CPU tek çekirdeğin payı; bellek özel baytlar.

| Duvar kağıdı | CPU (tek çekirdeğin %) | Özel MB |
|---|---|---|
| RustyWallpaper, 4K video, 3 çıkış | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper, 2 katmanlı hareketli `.pkg` sahnesi, 3 çıkış | 4.2 / 5.1 | 163 |
| RustyWallpaper, 2 katmanlı sabit `.pkg` sahnesi, 3 çıkış | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`, aynı 4K video, 3 çıkış | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, hareketli `.pkg`, 3 çıkış | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, sabit `.pkg`, 3 çıkış | 0.0 / 0.3 | 145 |

- Her biri iki çalışma. frame-rust'ın video satırı kendi getirdiği `libmpv-2.dll` (libmpv 2.7), `gpu-next-zero-copy` arka ucu ve üç çıkışta da donanımsal çözme ile: %16.9 ve 1877 MB özel bellek; burada %12.0-12.4 ve 272-273 MB.
- İkisi de sabit bir sahneyi ilk karesinden sonra park eder: bir kez çizim, GPU boşta, çalışma kümesi kırpılır, sonra bir şey değişene kadar hiçbir şey. frame-tools olayları bekler; bu motor saniyede iki kez uyanıp bakar.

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

## Sınırlar

- Atölye ya da topluluk tarayıcısı yok; bir kurulumu paylaşmak medya dosyalarını dışa aktarılmış kurulum dosyasıyla birlikte göndermek demek.
- Uygulama türü Wallpaper Engine projeleri çalışmaz; web ve sahne projeleri çalışır.
- Yalnızca Windows 11 x64 üzerinde derlenip test edildi.

## Derleme

```
cargo build --release
```

`rustywallpaper.exe` (stüdyo, kök paket) ve `rustywallpaper-engine.exe` (`litewall-runtime`) üretilir. `python tools/make_installer.py --version 0.5.1` bu iki dosyadan kurulum exe'sini oluşturur (Inno Setup 6 gerekir); `python tools/package_addon.py` zip dosyasını oluşturur. `--selector`, `--resident`, `--export-setup` ve `--import-setup` stüdyonun bayraklarıdır; `rustywallpaper-engine.exe --status` derlemeyi ve durumu yazdırır, `--help` moturun komutlarını listeler.

## Topluluk

Sorular, fikirler ya da gösterilmeye değer bir duvar kağıdı: [Discord'a gelin](https://discord.gg/wj9ycNgHV6).

## Lisans

MIT; `LICENSE` dosyasına bakın. Aktarılan crate'ler ve lisansları `THIRD_PARTY_NOTICES.md` içinde listelenir.
