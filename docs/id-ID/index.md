---
title: ARGVUS Viewer
description: Menampilkan gambar dan dokumen PDF, satu folder setiap kali, dengan zoom, rotasi, gambar mini, pencarian, salindia, pencetakan, dan papan ketik.
---

# ARGVUS Viewer

ARGVUS Viewer membuka gambar dan dokumen PDF. Ia juga menampilkan gambar dan dokumen lain dalam folder yang sama, sehingga Anda dapat berpindah di antaranya dengan papan ketik atau mouse. Ia hanya berjalan di komputer Anda. Ia tidak memiliki akses jaringan dan tidak mengirim telemetri.

ARGVUS Viewer juga bekerja tanpa desktop ARGVUS. Dengan paket `argvus`, ia memakai tema dan bahasa ARGVUS, dan `argvus viewer` menjalankan perintah yang sama dengan argumen yang sama.

```bash
argvus-viewer                     # halaman awal dengan tombol buka
argvus-viewer photo.jpg           # satu gambar, dengan gambar lain di folder-nya
argvus-viewer report.pdf          # satu dokumen PDF
argvus-viewer ~/Pictures          # sebuah folder, mulai dari berkas pertamanya
```

## Buka berkas

Berikan berkas, folder, atau beberapa berkas di baris perintah, seret ke jendela, atau gunakan bilah alat dan **Ctrl+O** (berkas) atau **Ctrl+Shift+O** (folder).

- Satu berkas dibuka bersama berkas gambar dan dokumen lain yang didukung di folder-nya, sesuai urutan nama. Subfolder dan berkas tersembunyi tidak didaftarkan.
- Folder dibuka pada berkas pertamanya.
- Beberapa berkas hanya menampilkan berkas-berkas itu, sesuai urutan saat diberikan.
- Setiap kali dijalankan, jendela sendiri dibuka, dan judulnya adalah nama berkas.
- Daftar mengikuti folder. Berkas baru, yang dihapus, dan yang diganti nama muncul dengan sendirinya.
- Berkas dalam folder dikenali dari ekstensinya. Berkas yang Anda sebutkan namanya juga dikenali sebagai PDF dari isinya.

Format yang didukung: PNG, JPEG, WebP, GIF (termasuk yang beranimasi), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC dan HEIF (memerlukan `libheif`), serta PDF. Gambar lain yang dapat dibaca GdkPixbuf dibuka jika Anda menyebutkan namanya secara langsung.

## Berpindah antara berkas dan halaman

- **Right** dan **Left** (atau **L** dan **H**) menggerakkan gambar atau halaman yang lebih besar dari jendela. Jika muat, keduanya berpindah ke halaman berikutnya atau sebelumnya, atau ke berkas berikutnya atau sebelumnya jika hanya ada satu halaman.
- **Down** dan **Up** menggulir gambar atau halaman yang lebih besar.
- **N** dan **P** berpindah ke berkas berikutnya dan sebelumnya. **Page Down** dan **Page Up** berpindah ke halaman berikutnya dan sebelumnya.
- **Space** menggulir sisa halaman, lalu berlanjut ke halaman atau berkas berikutnya. **Backspace** kembali.
- **Home** dan **End** berpindah ke halaman atau berkas pertama dan terakhir.
- **G** (atau **Ctrl+G**) meminta sebuah angka: halaman PDF atau berkas dalam folder.

## Zoom dan putar

- **+** dan **-** memperbesar dan memperkecil secara bertahap. **0** menyesuaikan gambar dengan jendela, **W** menyesuaikan lebarnya, dan **1** menampilkan ukuran asli.
- Gambar vektor (SVG) dan halaman PDF digambar ulang pada setiap zoom, sehingga tetap tajam.
- **R** memutar ke kanan, dan **Shift+R** memutar ke kiri. **M** dan **Shift+M** mencerminkan kiri-kanan atau atas-bawah.
- Foto diputar sesuai orientasi EXIF-nya saat dibuka.
- Rotasi dan pencerminan hanya mengubah tampilan di layar. Penampil tidak pernah mengubah berkas.

## Gambar mini dan informasi

- **T** menampilkan atau menyembunyikan deret gambar kecil. Deret ini menampilkan berkas dalam folder, atau halaman saat PDF yang memiliki beberapa halaman dibuka.
- **I** menampilkan panel informasi: nama, folder, jenis, judul, penulis, halaman atau dimensi, ukuran, dan tanggal diubah. Judul dan penulis hanya muncul untuk dokumen PDF.

## Salindia dan layar penuh

- **S** (atau **F5**) memulai salindia dalam layar penuh. Setiap berkas atau halaman tampil selama 5 detik secara default. **[** mempercepat salindia dan **]** memperlambatnya, dari 1 sampai 60 detik.
- Selama salindia berjalan, layar tidak masuk mode tidur. PDF yang dilindungi kata sandi dilewati.
- **F** (atau **F11**) mengganti layar penuh. Dalam layar penuh, bilah alat muncul selama penunjuk bergerak.
- **A** menjeda atau memutar gambar beranimasi.

## Dokumen PDF

- PDF ditampilkan satu halaman setiap kali. **Page Up** dan **Page Down** mengganti halaman, dan roda mouse menggulir halaman.
- **Ctrl+F** (atau **/**) mencari teks dalam dokumen. **Enter** ke hasil berikutnya dan **Shift+Enter** ke hasil sebelumnya. Hasil yang cocok disorot.
- PDF yang dilindungi kata sandi meminta kata sandinya. Kata sandi hanya disimpan di memori selama dokumen terbuka.
- **Ctrl+C** menyalin teks halaman.

## Salin, cetak, dan tempat sampah

- **Ctrl+C** menyalin gambar, atau teks halaman untuk PDF.
- **Ctrl+Shift+C** menyalin lokasi berkas.
- **Ctrl+P** membuka dialog cetak sistem. Gambar disesuaikan dengan halaman dan diputar seperti di layar. Untuk PDF, dialog cetak dimulai dari halaman yang sedang tampil di layar. Pencetakan memerlukan CUPS.
- **E** membuka berkas di aplikasi lain yang Anda pilih.
- **Delete** memindahkan berkas ke tempat sampah desktop. Penampil bertanya dulu, dan **Batal** yang difokuskan.

## Papan ketik

Tombol pertama setiap baris ditampilkan di halaman bantuan. Tombol lainnya juga berfungsi. Ctrl+Q dan Q menutup jendela.

| Tombol | Juga | Tindakan |
|---|---|---|
| → | L | Berikutnya, atau geser ke kanan |
| ← | H | Sebelumnya, atau geser ke kiri |
| ↓ | J | Geser ke bawah |
| ↑ | K | Geser ke atas |
| N | | Berkas berikutnya |
| P | | Berkas sebelumnya |
| Page Down | | Halaman berikutnya |
| Page Up | | Halaman sebelumnya |
| Space | | Lanjutkan |
| Backspace | Shift+Space | Kembali |
| Home | | Halaman atau berkas pertama |
| End | | Halaman atau berkas terakhir |
| G | Ctrl+G | Ke halaman atau berkas |
| Ctrl+F | / | Cari dalam dokumen |
| + | =, Ctrl++, Ctrl+= | Perbesar |
| - | Ctrl+- | Perkecil |
| 0 | Ctrl+0 | Paskan ke jendela |
| 1 | | Ukuran asli |
| W | | Paskan lebarnya |
| R | | Putar ke kanan |
| Shift+R | | Putar ke kiri |
| M | | Cerminkan mendatar |
| Shift+M | | Cerminkan tegak |
| F | F11 | Layar penuh |
| S | F5 | Salindia |
| [ | | Salindia lebih cepat |
| ] | | Salindia lebih lambat |
| A | | Jeda atau putar animasi |
| T | | Gambar mini |
| I | | Informasi |
| O | | Urutkan menurut nama atau terbaru |
| Ctrl+O | | Buka berkas |
| Ctrl+Shift+O | | Buka folder |
| E | | Buka dengan aplikasi lain |
| Ctrl+R | | Baca ulang |
| Ctrl+C | | Salin gambar atau teks halaman |
| Ctrl+Shift+C | | Salin lokasi |
| Ctrl+P | | Cetak |
| Delete | | Pindahkan ke tempat sampah |
| ? | F1 | Pintasan |
| Q | Ctrl+Q | Tutup |

**Escape** keluar dari hal terdalam yang sedang terbuka: halaman pintasan, pertanyaan, salindia, atau layar penuh. Escape tidak menutup jendela.

## Mouse

| Tindakan | Efek |
|---|---|
| Roda | Memperbesar gambar. Menggulir PDF. |
| Ctrl+roda | Memperbesar |
| Gulir touchpad | Menggerakkan gambar atau halaman |
| Cubit (touchpad) | Memperbesar |
| Seret | Menggerakkan gambar atau halaman |
| Klik ganda | Layar penuh |
| Tombol samping | Berkas sebelumnya dan berikutnya |
| Klik gambar mini | Membuka berkas atau halaman itu |
| Jatuhkan berkas atau folder | Membukanya |

## Pengaturan

Jendela menyimpan preferensinya ke `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (bawaan `~/.config/argvus/viewer/config.toml`) saat Anda mengubahnya.

| Pengaturan | Kunci | Nilai | Bawaan | Diubah dengan |
|---|---|---|---|---|
| Gambar mini | `thumbnails` | `true`, `false` | `true` | T |
| Urutan | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Waktu salindia | `slideshow_seconds` | 1 sampai 60 | `5` | [ dan ] |

Berkas yang tidak valid diabaikan, dan nilai bawaan digunakan.

## Baris perintah

```text
argvus-viewer [PATH]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMBER]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `PATH` adalah berkas atau folder. Alamat `file://` dari pengelola berkas diterima.
- `-f` membuka dalam layar penuh. `-s` memulai salindia dalam layar penuh.
- `-p NUMBER` membuka dokumen pada halaman tersebut. Halaman dihitung mulai dari 1.
- `--completions SHELL` mencetak skrip pelengkapan untuk `bash`, `elvish`, `fish`, `powershell`, atau `zsh`.

## Aplikasi bawaan

Di desktop ARGVUS, ARGVUS Viewer adalah penampil gambar dan penampil PDF bawaan. Pilihan bawaan yang sudah disimpan sebelumnya tetap dipertahankan. Untuk memilihnya, buka ARGVUS Control Center, pilih **Preferensi > Aplikasi Bawaan**, lalu pilih **ARGVUS Viewer** untuk **Penampil Gambar** dan **Penampil PDF**. Di luar ARGVUS, memasang paket tidak mengubah aplikasi bawaan.

## Pemecahan masalah

- **Berkas AVIF, HEIC, atau HEIF tidak terbuka.** Pasang `libheif`. Tanpanya, jendela menyatakan berkas tidak dapat dibuka dan menampilkan alasan dari pemuat.
- **Pencetakan tidak berfungsi.** Pasang `cups`. Printer ditambahkan di ARGVUS Control Center, pada **Perangkat Keras & Konektivitas > Printer**.
- **Gambar berputar ke arah yang salah.** Penampil mengikuti orientasi yang tersimpan di foto. Gunakan **R** atau **Shift+R** untuk memutarnya di layar; berkas tidak berubah.
