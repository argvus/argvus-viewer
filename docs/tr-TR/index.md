---
title: ARGVUS Viewer
description: Görüntüleri ve PDF belgelerini klasör klasör gösterir; yakınlaştırma, döndürme, küçük resimler, arama, slayt gösterisi, yazdırma ve klavye desteği sunar.
---

# ARGVUS Viewer

ARGVUS Viewer görüntüleri ve PDF belgelerini açar. Aynı klasördeki diğer görüntüleri ve belgeleri de gösterir; böylece bunlar arasında klavye veya fare ile gezinebilirsiniz. Yalnızca bilgisayarınızda çalışır. Ağ erişimi yoktur ve telemetri göndermez.

ARGVUS Viewer, ARGVUS masaüstü olmadan da çalışır. `argvus` paketiyle birlikte ARGVUS temasını ve dilini kullanır; `argvus viewer` aynı komutu aynı argümanlarla çalıştırır.

```bash
argvus-viewer                     # açma düğmelerinin bulunduğu başlangıç sayfası
argvus-viewer photo.jpg           # bir görüntü, klasöründeki diğer görüntülerle birlikte
argvus-viewer report.pdf          # bir PDF belgesi
argvus-viewer ~/Pictures          # bir klasör, ilk dosyasından
```

## Dosya açma

Komut satırında bir dosya, bir klasör veya birden çok dosya verin, bunları pencereye sürükleyin ya da araç çubuğunu ve **Ctrl+O** (dosyalar) ya da **Ctrl+Shift+O** (klasör) kısayollarını kullanın.

- Bir dosya, klasöründeki desteklenen diğer görüntü ve belgelerle birlikte, adlarının sırasına göre açılır. Alt klasörler ve gizli dosyalar listelenmez.
- Bir klasör, ilk dosyasında açılır.
- Birden çok dosya verildiğinde yalnızca bu dosyalar gösterilir ve verildikleri sırayla listelenir.
- Her başlatma kendi penceresini açar ve pencere başlığı dosya adıdır.
- Liste klasörü izler. Yeni, silinen ve yeniden adlandırılan dosyalar kendiliğinden görünür veya kaybolur.
- Klasördeki dosyalar uzantılarına göre tanınır. Adını verdiğiniz bir dosya ayrıca içeriğine göre PDF olarak da tanınır.

Desteklenen biçimler: PNG, JPEG, WebP, GIF (animasyonlu olanlar dahil), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC ve HEIF (bunlar için `libheif` gerekir) ile PDF. GdkPixbuf'un çözebildiği diğer görüntüler, adları doğrudan verildiğinde açılır.

## Dosyalar ve sayfalar arasında gezinme

- **Right** ve **Left** (veya **L** ve **H**) pencereden büyük bir görüntüyü veya sayfayı hareket ettirir. Sığdığında bir sonraki veya önceki sayfaya geçer; tek sayfa varsa bir sonraki veya önceki dosyaya geçer.
- **Down** ve **Up** büyük bir görüntüyü veya sayfayı kaydırır.
- **N** ve **P** bir sonraki ve önceki dosyaya geçer. **Page Down** ve **Page Up** bir sonraki ve önceki sayfaya geçer.
- **Space** sayfanın kalanını kaydırır, sonra bir sonraki sayfaya veya dosyaya geçer. **Backspace** geri döner.
- **Home** ve **End** ilk ve son sayfaya veya dosyaya gider.
- **G** (veya **Ctrl+G**) bir sayı sorar: PDF'in bir sayfası ya da klasörün bir dosyası.

## Yakınlaştırma ve döndürme

- **+** ve **-** adım adım yakınlaştırır ve uzaklaştırır. **0** görüntüyü pencereye sığdırır, **W** genişliğine sığdırır ve **1** gerçek boyutunu gösterir.
- Çizimler (SVG) ve PDF sayfaları her yakınlaştırmada yeniden çizilir; böylece keskin kalırlar.
- **R** sağa, **Shift+R** sola döndürür. **M** ve **Shift+M** sırasıyla sağdan sola ve yukarıdan aşağıya yansıtır.
- Fotoğraflar açıldıklarında EXIF yönlerine göre döndürülür.
- Döndürme ve yansıtma yalnızca ekranda görünenleri değiştirir. Görüntüleyici bir dosyayı asla değiştirmez.

## Küçük resimler ve bilgiler

- **T** küçük görüntü şeridini gösterir veya gizler. Klasördeki dosyaları gösterir; birden çok sayfası olan bir PDF açıksa o PDF'in sayfalarını gösterir.
- **I** bilgi panelini gösterir: ad, klasör, tür, başlık, yazar, sayfalar veya boyutlar, dosya boyutu ve değiştirilme tarihi. Başlık ve yazar yalnızca PDF belgelerinde görünür.

## Slayt gösterisi ve tam ekran

- **S** (veya **F5**) tam ekranda bir slayt gösterisi başlatır. Her dosya veya sayfa varsayılan olarak 5 saniye kalır. **[** her slaytı daha hızlı, **]** daha yavaş yapar; süre 1 ile 60 saniye arasında değişir.
- Slayt gösterisi çalışırken ekran uyku moduna geçmez. Parola korumalı PDF'ler atlanır.
- **F** (veya **F11**) tam ekranı açar ya da kapatır. Tam ekranda araç çubuğu, imleç hareket ettikçe görünür.
- **A** hareketli bir görüntüyü duraklatır veya oynatır.

## PDF belgeleri

- Bir PDF her seferinde bir sayfa gösterir. **Page Up** ve **Page Down** sayfayı değiştirir; fare tekerleği sayfayı kaydırır.
- **Ctrl+F** (veya **/**) belgede metin arar. **Enter** bir sonraki eşleşmeye, **Shift+Enter** bir önceki eşleşmeye gider. Eşleşmeler vurgulanır.
- Parola korumalı bir PDF parola ister. Parola, belge açık olduğu sürece yalnızca bellekte tutulur.
- **Ctrl+C** sayfanın metnini kopyalar.

## Kopyalama, yazdırma ve çöp kutusu

- **Ctrl+C** görüntüyü kopyalar; PDF'lerde sayfanın metnini kopyalar.
- **Ctrl+Shift+C** dosyanın yolunu kopyalar.
- **Ctrl+P** sistemin yazdırma penceresini açar. Görüntüler sayfaya sığdırılır ve ekranda göründükleri gibi döndürülür. PDF'lerde yazdırma penceresi ekranda görünen sayfadan başlar. Yazdırma için CUPS gerekir.
- **E** dosyayı, sizin seçeceğiniz başka bir uygulamada açar.
- **Delete** dosyayı masaüstü çöp kutusuna taşır. Görüntüleyici önce sorar ve odak **İptal** üzerindedir.

## Klavye

Her satırın ilk tuşu yardım sayfasında gösterilir. Diğer tuşlar da çalışır. Ctrl+Q ve Q pencereyi kapatır.

| Tuş | Ayrıca | Eylem |
|---|---|---|
| → | L | Sonraki veya sağa git |
| ← | H | Önceki veya sola git |
| ↓ | J | Aşağı git |
| ↑ | K | Yukarı git |
| N | | Sonraki dosya |
| P | | Önceki dosya |
| Page Down | | Sonraki sayfa |
| Page Up | | Önceki sayfa |
| Space | | Devam et |
| Backspace | Shift+Space | Geri dön |
| Home | | İlk sayfa veya dosya |
| End | | Son sayfa veya dosya |
| G | Ctrl+G | Sayfaya veya dosyaya git |
| Ctrl+F | / | Belgede bul |
| + | =, Ctrl++, Ctrl+= | Yakınlaştır |
| - | Ctrl+- | Uzaklaştır |
| 0 | Ctrl+0 | Pencereye sığdır |
| 1 | | Gerçek boyut |
| W | | Genişliğe sığdır |
| R | | Sağa döndür |
| Shift+R | | Sola döndür |
| M | | Yatay yansıt |
| Shift+M | | Dikey yansıt |
| F | F11 | Tam ekran |
| S | F5 | Slayt gösterisi |
| [ | | Daha hızlı slayt gösterisi |
| ] | | Daha yavaş slayt gösterisi |
| A | | Animasyonu duraklat veya oynat |
| T | | Küçük resimler |
| I | | Bilgiler |
| O | | Ada veya yeniliğe göre sırala |
| Ctrl+O | | Dosya aç |
| Ctrl+Shift+O | | Klasör aç |
| E | | Başka uygulamayla aç |
| Ctrl+R | | Yeniden oku |
| Ctrl+C | | Resmi veya sayfa metnini kopyala |
| Ctrl+Shift+C | | Yolu kopyala |
| Ctrl+P | | Yazdır |
| Delete | | Çöp kutusuna taşı |
| ? | F1 | Kısayollar |
| Q | Ctrl+Q | Kapat |

**Escape** açık olan en içteki öğeden çıkar: kısayollar sayfasından, bir sorudan, slayt gösterisinden veya tam ekrandan. Pencereyi kapatmaz.

## Fare

| Eylem | Etki |
|---|---|
| Tekerlek | Görüntüyü yakınlaştırır. PDF'i kaydırır. |
| Ctrl+tekerlek | Yakınlaştırır |
| Dokunmatik yüzey kaydırma | Görüntüyü veya sayfayı hareket ettirir |
| Dokunmatik yüzeyde çimdikleme | Yakınlaştırır |
| Sürükle | Görüntüyü veya sayfayı hareket ettirir |
| Çift tıklama | Tam ekran |
| Yan düğmeler | Önceki ve sonraki dosya |
| Küçük resme tıklama | O dosyayı veya sayfayı açar |
| Dosyaları veya klasörü bırakma | Onları açar |

## Ayarlar

Pencere, siz değiştirdiğinizde tercihlerini `$XDG_CONFIG_HOME/argvus/viewer/config.toml` dosyasına kaydeder (varsayılan `~/.config/argvus/viewer/config.toml`).

| Ayar | Anahtar | Değerler | Varsayılan | Değiştirme tuşu |
|---|---|---|---|---|
| Küçük resimler | `thumbnails` | `true`, `false` | `true` | T |
| Sıralama | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Slayt süresi | `slideshow_seconds` | 1 ile 60 | `5` | [ ve ] |

Geçersiz bir dosya yok sayılır ve varsayılan değerler kullanılır.

## Komut satırı

```text
argvus-viewer [PATH]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMBER]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `PATH` bir dosya veya klasördür. Bir dosya yöneticisinden gelen `file://` adresleri kabul edilir.
- `-f` tam ekranda açar. `-s` tam ekranda bir slayt gösterisi başlatır.
- `-p NUMBER` belgeyi bu sayfada açar. Sayfalar 1'den başlayarak sayılır.
- `--completions SHELL`, `bash`, `elvish`, `fish`, `powershell` veya `zsh` için tamamlama betiğini yazdırır.

## Varsayılan uygulama

ARGVUS masaüstünde ARGVUS Viewer, varsayılan resim görüntüleyici ve PDF görüntüleyicidir. Daha önce kaydedilmiş varsayılanlar korunur. Seçmek için ARGVUS Control Center'ı açın, **Tercihler > Varsayılan Uygulamalar** bölümüne gidin ve **Resim Görüntüleyici** ile **PDF Görüntüleyici** için **ARGVUS Viewer** seçin. ARGVUS dışında paketi kurmak varsayılan uygulamaları değiştirmez.

## Sorun giderme

- **AVIF, HEIC veya HEIF dosyaları açılmıyor.** `libheif` paketini kurun. Bu olmadan pencere dosyanın açılamadığını bildirir ve yükleyicinin nedenini gösterir.
- **Yazdırma çalışmıyor.** `cups` paketini kurun. Yazıcılar ARGVUS Control Center'da **Donanım ve Bağlantı > Yazıcılar** altında eklenir.
- **Bir görüntü ters dönmüş.** Görüntüleyici, fotoğrafa kaydedilmiş yönü izler. Ekranda döndürmek için **R** veya **Shift+R** kullanın; dosya değişmez.
