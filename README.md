# Sistem IoT Terintegrasi — Kelas 5A

**Tugas P3: Regresi Konsentrasi Gas pada Dataset D3 (*Gas Sensor Array Under Dynamic Gas Mixtures*)**

Repositori ini berisi rantai kerja lengkap untuk tugas P3: pemrosesan data dan pelatihan model di Python, inferensi di firmware Rust untuk ESP32-S3, serta laporan LaTeX beserta grafiknya.

---

## Daftar Isi

1. [Identitas Kelompok](#1-identitas-kelompok)
2. [Struktur Repositori](#2-struktur-repositori)
3. [Prasyarat & Versi Alat](#3-prasyarat--versi-alat)
4. [Cara Menjalankan](#4-cara-menjalankan)
5. [Peta Keluaran ke Angka di Laporan](#5-peta-keluaran-ke-angka-di-laporan)
6. [Status Pengerjaan](#6-status-pengerjaan)
7. [Butir yang Perlu Diverifikasi](#7-butir-yang-perlu-diverifikasi)
8. [Pernyataan Bebas Kredensial](#8-pernyataan-bebas-kredensial)

---

## 1. Identitas Kelompok

| Item | Keterangan |
|---|---|
| Kelas / Kelompok | `5A` — Kelompok `[ISI NOMOR KELOMPOK]` |
| Tugas Pemodelan | `P3` — Regresi konsentrasi pada dataset `D3` |

**Anggota & pembagian kerja**

| No | Nama / NRP | Bagian Kerja |
|---|---|---|
| 1 | `[ISI NAMA / NRP]` | `[ISI BAGIAN KERJA NYATA]` |
| 2 | `[ISI NAMA / NRP]` | `[ISI BAGIAN KERJA NYATA]` |

---

## 2. Struktur Repositori

| Folder / Berkas | Isi |
|---|---|
| `data/raw/` | Arsip D3 hasil unduhan dari UCI (351,9 MB) |
| `data/` | Kartu data, ringkasan muat, dan checksum |
| `src/` | Skrip Python: `muat.py`, `praproses.py`, `latih.py`, `evaluasi.py` |
| `tools/` | Skrip bantu: `ekspor_bobot.py`, `buat_vektor_acuan.py`, `bangkit_nilai_laporan.py` |
| `hasil/` | Keluaran pelatihan, evaluasi, dan pengukuran |
| `firmware/` | Firmware Rust untuk ESP32-S3 (juga bisa disimulasikan di PC) |
| `dok/` | Laporan LaTeX (`laporan.tex`), data grafik (`dat/`), dan skrip gnuplot (`gnuplot/`) |
| `jalankan_semua.ps1` | Skrip yang menjalankan seluruh rantai Python |

---

## 3. Prasyarat & Versi Alat

| Alat | Versi |
|---|---|
| Python | `3.14.2` (di `.venv`; daftar lengkap paket ada di `hasil/lingkungan.txt` setelah pelatihan dijalankan) |
| Rust / Cargo | `rustc 1.98.1`, `cargo 1.98.1` |
| espup / espflash | `espup 0.17.1`, `espflash 4.5.0` |
| gnuplot | `[PERLU VERIFIKASI]` — belum terpasang di lingkungan penyusunan awal |
| pdflatex (TeX) | `[PERLU VERIFIKASI]` — belum terpasang di lingkungan penyusunan awal |

Dependensi Rust tercatat di `firmware/Cargo.toml` dan `firmware/Cargo.lock`.

---

## 4. Cara Menjalankan

> Semua perintah di bawah dijalankan di **PowerShell** (Windows).

### 4.1 Rantai Python (data → pelatihan → evaluasi)

Pastikan arsip D3 sudah ada di `data/raw/`, lalu jalankan:

```powershell
.\jalankan_semua.ps1
```

### 4.2 Uji unit firmware Rust (di PC)

```powershell
cd firmware
cargo test
```

### 4.3 Kompilasi & flash ke ESP32-S3

Persiapan (cukup sekali):

```powershell
espup install
cargo install ldproxy espflash
```

Kompilasi dan flash (lalu buka serial monitor):

```powershell
cd firmware
cargo esp
```

> **Catatan penting**
> - `cargo run` biasa hanya menjalankan **simulasi di PC** (dipakai oleh `jalankan_semua.ps1`), **bukan** flash ke papan.
> - Semua perintah `cargo` harus dijalankan dari dalam folder `firmware/` agar `firmware/.cargo/config.toml` terbaca.

### 4.4 Membangkitkan grafik dan mengompilasi laporan

```powershell
gnuplot dok/gnuplot/skor_per_lipatan.gp
gnuplot dok/gnuplot/residu_p3.gp
cd dok
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
bibtex laporan
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
```

Hasilnya adalah `dok/laporan.pdf`.

---

## 5. Peta Keluaran ke Angka di Laporan

Setiap angka di `dok/laporan.tex` dapat ditelusuri ke berkas sumbernya:

| Bagian di Laporan | Berkas Sumber |
|---|---|
| Kartu data & jumlah baris D3 | `data/kartu_data_D3.md`, `data/ringkasan_muat_D3.json`, `data/checksums.sha256` |
| Pembekuan himpunan uji | `hasil/manifes_uji.json`, `hasil/manifes_uji.json.sha256` |
| Metrik CV per lipatan & model beku | `hasil/metrik_P3_utama.json`, `hasil/ringkasan_evaluasi_P3.json`, `hasil/skor_per_lipatan.csv` |
| Gambar `skor_per_lipatan.pdf` | `dok/dat/skor_per_lipatan.dat`, `dok/gnuplot/skor_per_lipatan.gp` |
| Gambar `residu_p3.pdf` | `dok/dat/residu_p3.dat`, `dok/gnuplot/residu_p3.gp` |
| Makro angka LaTeX | `dok/nilai.tex` (dibangkitkan oleh `tools/bangkit_nilai_laporan.py`; cadangan: `dok/nilai_contoh.tex`) |
| Uji logika firmware & OTA di host | Keluaran `cargo test` pada `firmware/src/*.rs` |

---

## 6. Status Pengerjaan

| # | Butir | Status | Keterangan |
|---|---|---|---|
| 1 | Unduhan & eksekusi penuh D3 di Python | ⏳ Menunggu | Skrip `src/muat.py`, `src/praproses.py`, `src/latih.py`, `src/evaluasi.py`, `tools/ekspor_bobot.py`, dan `tools/buat_vektor_acuan.py` sudah siap; menunggu arsip D3 (351,9 MB) dari UCI selesai diunduh |
| 2 | Eksekusi pada papan fisik ESP32-S3 | ⏳ Belum | Kompilasi target `xtensa-esp32s3-espidf`, flash ke papan, serta keluaran `hasil/uji_acuan_papan.csv`, `hasil/waktu_inferensi.csv`, dan `hasil/live_rekaman.csv` (akuisisi sensor) |
| 3 | Integrasi lintas kelas dengan 5C | ⏳ Belum | Pembekuan resmi M2, uji broker bersama (`T-MQTT-01..06`), uji OTA nyata (`T-OTA-01..07`), dan berita acara `I1..I6` |
| 4 | Kompilasi grafik `gnuplot` dan PDF `pdflatex` | ⏳ Belum | Menunggu gnuplot dan distribusi TeX terpasang |

---

## 7. Butir yang Perlu Diverifikasi

Pernyataan berikut ditandai `[PERLU VERIFIKASI]` karena belum dapat dibuktikan di lingkungan penyusunan:

- **Grafik:** keluaran visual `dok/gnuplot/*.gp` — gnuplot belum terpasang.
- **Laporan PDF:** kompilasi `dok/laporan.pdf` — distribusi TeX/pdflatex belum terpasang.
- **Perangkat keras:** pengukuran `Papan int8` (`uji_acuan_papan.csv`, `waktu_inferensi.csv`) dan `mode live` (`live_rekaman.csv`) — ESP32-S3 dan larik sensor fisik belum terhubung.
- **Integrasi 5C:** pengujian broker dan server OTA bersama (`I1..I6`) — menunggu pasangan kelompok dari Kelas 5C.

---

## 8. Pernyataan Bebas Kredensial

Repositori ini **tidak memuat** kredensial, kata sandi, token, sertifikat klien, maupun kunci privat.

- Berkas konfigurasi yang disertakan hanya `.env.contoh` dan `konfigurasi.contoh.yaml` dengan nilai kosong.
- Berkas rahasia lokal dikecualikan melalui `.gitignore`.
