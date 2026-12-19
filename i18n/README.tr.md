<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### Bilgisayarım neden çöktü?

WhyCrash, Windows olay günlüklerinizi ve çökme dökümlerinizi okur; mavi ekranları, ani kapanmaları, donmaları ve uygulama çökmelerini sade bir dille açıklar ve çözüm için net adımlar verir.

[English](../README.md) · **Türkçe** · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [简体中文](README.zh.md)

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../LICENSE)

**[Windows için indir](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Web sitesi](https://hhasanguclu.github.io/whycrash/?lang=tr)

<img src="../assets/tr-overview.svg" alt="WhyCrash" width="900">

</div>

## Neleri bulur

- **Mavi ekranların şifresi çözülür.** Her durdurma kodu (VIDEO_TDR_FAILURE veya IRQL_NOT_LESS_OR_EQUAL gibi) olası nedeni ve yapılacaklarla birlikte sade bir dille açıklanır.
- **Ani kapanmalar ve donmalar.** Elektrik kesintisini, güç düğmesiyle kapatılan donmuş bir bilgisayardan ayırır ve olağan şüphelileri gösterir.
- **Ekran kartı sürücüsü sorunları.** Ekran sürücüsü sıfırlamalarını, grafikle ilgili mavi ekranları ve oyun çökmelerini tek bulguda birleştirir ve üreticiyi söyler: NVIDIA, AMD veya Intel.
- **Tekrarlayan uygulama çökmeleri.** Çökmeleri programa ve hatalı modüle göre gruplar; birçok programın aynı yerde çökmesini, yani sistem genelinde bir sorunu fark eder.
- **Erken donanım uyarıları.** Düzeltilen donanım (WHEA) hatalarını ve disk hatalarını, çökmeye veya dosya kaybına dönüşmeden önce gösterir.
- **Paylaşılabilir rapor.** Bir arkadaşa, foruma veya servise göndermek için temiz bir metin raporu kaydedin ya da kopyalayın. Betikler için JSON çıktısı da var.

## Nasıl çalışır

1. **İndir ve çalıştır.** whycrash.exe dosyasını indirip çift tıklayın ya da Windows Terminal'den çalıştırın. Kurulum yok.
2. **Okur, asla değiştirmez.** WhyCrash Sistem ve Uygulama olay günlüklerini ve çökme döküm dosyalarının başlıklarını okur. Hiçbir şeyi değiştirmez, hiçbir şey göndermez.
3. **Bulguları okuyun.** En ciddi örüntüler önce gelir. Birini açın: ne olduğunu, olası nedeni ve çözüm için numaralı adımları görün.

## İndir

64 bit Windows 10 veya 11 için en son whycrash.exe dosyasını indirin. **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [Tüm sürümler](https://github.com/hhasanguclu/whycrash/releases)

> Windows SmartScreen yeni ve imzasız bir program için uyarı verebilir. "Ek bilgi" ve ardından "Yine de çalıştır" seçeneğine tıklayın. Kaynak kod herkese açıktır ve her sürüm GitHub Actions tarafından derlenir.

## Kullanım

```bat
whycrash                          :: etkileşimli görünümü aç
whycrash --demo                   :: örnek verilerle dene
whycrash report --days 90 --lang tr  :: son 90 günün raporunu Türkçe yazdır
whycrash report --json --out r.json
whycrash --ascii --no-color       :: betikler için JSON, eski konsollar için düz ASCII
```

## Tuşlar

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | Listede gezin |
| <kbd>Enter</kbd> | Ayrıntıları aç |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | Ekran değiştir |
| <kbd>P</kbd> | Dönem: 7, 30, 90, 365 gün |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | Olayları filtrele |
| <kbd>/</kbd> | Ara |
| <kbd>E</kbd> · <kbd>C</kbd> | Raporu kaydet veya kopyala |
| <kbd>L</kbd> | Dil |
| <kbd>?</kbd> · <kbd>Q</kbd> | Yardım · Çıkış |

## Ekran görüntüleri

<table><tr><td><img src="../assets/tr-events.svg" alt="Olaylar"></td><td><img src="../assets/tr-detail.svg" alt="Ayrıntılar"></td></tr></table>

## Neleri okur

- **Sistem günlüğü:** mavi ekranlar (Kernel-Power 41, BugCheck 1001), ani kapanmalar, ekran sürücüsü sıfırlamaları (4101), donanım hataları (WHEA-Logger), disk ve dosya sistemi hataları.
- **Uygulama günlüğü:** program çökmeleri (1000), .NET çökmeleri (1026) ve donan programlar (1002).
- **Çökme dökümleri:** `C:\Windows\Minidump` içindeki dosyaların yalnızca başlığı (durdurma kodu ve parametreler). Bunları okumak için yönetici izni gerekir; geri kalan her şey izinsiz çalışır.

## Gizlilik

WhyCrash tamamen çevrimdışı çalışır. İnternete asla bağlanmaz, sisteminizi değiştirmez ve veri toplamaz. Rapor yalnızca E tuşuna bastığınızda kaydedilir.

## Sorular

<details><summary><b>Çalıştırmak güvenli mi?</b></summary>

Evet. WhyCrash yalnızca günlükleri okur. Sürücü kurmaz, ayar değiştirmez, kayıt defterini temizlemez ve internete bağlanmaz.

</details>

<details><summary><b>Yönetici izni gerekir mi?</b></summary>

Hayır. Yönetici izni olmadan da olay günlüklerini okur. Yönetici olarak çalıştırırsanız daha fazla ayrıntı için çökme döküm dosyalarını da okuyabilir.

</details>

<details><summary><b>Bilgisayarımı onarır mı?</b></summary>

Neyin yanlış gittiğini ve ne yapmanız gerektiğini adım adım söyler. Her değişikliğin kontrolü sizde kalır.

</details>

<details><summary><b>Hangi diller destekleniyor?</b></summary>

English, Türkçe, Deutsch, Español, Français, Português, Русский ve 简体中文. WhyCrash Windows dilinizi kullanır; değiştirmek için L tuşuna basın.

</details>

<details><summary><b>Pencere bozuk görünüyor. Ne yapabilirim?</b></summary>

En iyi sonuç için Windows Terminal kullanın. Eski konsol veya yazı tiplerinde --ascii ile başlatın.

</details>

## Kaynaktan derleme

[Rust](https://rustup.rs) 1.88 veya daha yenisi gerekir.

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

Testler ve demo her sistemde çalışır; gerçek günlükleri okumak için Windows gerekir. `cargo install --git https://github.com/hhasanguclu/whycrash`

## Çeviriye yardım edin

Tüm metinler [`locales/`](../locales) klasöründe, her dil için tek bir dosyada durur. `en.toml` dosyasını kopyalayın, değerleri çevirin, dili `src/i18n.rs` içindeki `LANGS` listesine ekleyin ve `cargo test` çalıştırın: testler her anahtarın ve yer tutucunun eksiksiz olduğunu denetler.

## Lisans

MIT. Bkz. [LICENSE](../LICENSE).

<sub>WhyCrash bağımsız bir projedir ve Microsoft ile bağlantılı değildir.</sub>
