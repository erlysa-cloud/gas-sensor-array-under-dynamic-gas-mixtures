# Sistem IoT Terintegrasi — Kelas 5A (Tugas P3: D3 Dynamic Gas Mixtures)

## 1. Identitas Kelompok & Pembagian Kerja
- **Kelas / Kelompok:** `5A` — Kelompok `[ISI NOMOR KELOMPOK]`
- **Tugas Pemodelan:** `P3` — Regresi Konsentrasi pada `D3` (*Gas Sensor Array Under Dynamic Gas Mixtures*)
- **Daftar Anggota & Pembagian Kerja Nyata:**
  1. `[ISI NAMA / NRP]` — `[ISI BAGIAN KERJA NYATA]`
  2. `[ISI NAMA / NRP]` — `[ISI BAGIAN KERJA NYATA]`

## 2. Perintah Tunggal Build, Pengujian, & Kompilasi Laporan
- **Menjalankan seluruh rantai Python (setelah arsip D3 tersedia di `data/raw/`):**
  ```powershell
  .\jalankan_semua.ps1
  ```
- **Menguji unit firmware Rust di host:**
  ```powershell
  cd firmware
  cargo test
  ```
- **Membangkitkan grafik gnuplot dan mengompilasi laporan LaTeX dari nol:**
  ```powershell
  gnuplot dok/gnuplot/skor_per_lipatan.gp
  gnuplot dok/gnuplot/residu_p3.gp
  cd dok
  pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
  bibtex laporan
  pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
  pdflatex -interaction=nonstopmode -no-shell-escape laporan.tex
  ```

## 3. Daftar Versi Alat & Pustaka
- **Python:** `3.14.2` (`.venv`, daftar lengkap pada `hasil/lingkungan.txt` setelah pelatihan dijalankan)
- **Rust / Cargo:** `rustc 1.98.1`, `cargo 1.98.1`, `espup 0.17.1`, `espflash 4.5.0`
- **Dependensi Rust:** tercatat pada `firmware/Cargo.toml` dan `firmware/Cargo.lock`
- **gnuplot / pdflatex:** `[PERLU VERIFIKASI]` — belum terpasang pada lingkungan penyusunan awal

## 4. Peta Berkas Keluaran ke Angka di Laporan (`dok/laporan.tex`)
| Bagian / Sajian di Laporan | Berkas Sumber Data |
|---|---|
| Kartu data & jumlah baris D3 | `data/kartu_data_D3.md`, `data/ringkasan_muat_D3.json`, `data/checksums.sha256` |
| Pembekuan himpunan uji | `hasil/manifes_uji.json`, `hasil/manifes_uji.json.sha256` |
| Metrik CV per lipatan & model beku | `hasil/metrik_P3_utama.json`, `hasil/ringkasan_evaluasi_P3.json`, `hasil/skor_per_lipatan.csv` |
| Gambar `skor_per_lipatan.pdf` | `dok/dat/skor_per_lipatan.dat`, `dok/gnuplot/skor_per_lipatan.gp` |
| Gambar `residu_p3.pdf` | `dok/dat/residu_p3.dat`, `dok/gnuplot/residu_p3.gp` |
| Makro angka LaTeX | `dok/nilai.tex` (dibangkitkan `tools/bangkit_nilai_laporan.py`; fallback: `dok/nilai_contoh.tex`) |
| Uji logika firmware & OTA di host | Keluaran `cargo test` pada `firmware/src/*.rs` |

## 5. Daftar Butir yang Belum Selesai (Status Terbuka)
1. **Unduhan & eksekusi penuh D3 di Python:** skrip `src/muat.py`, `src/praproses.py`, `src/latih.py`, `src/evaluasi.py`, `tools/ekspor_bobot.py`, dan `tools/buat_vektor_acuan.py` telah disiapkan dan menunggu selesainya unduhan arsip D3 (351,9 MB) dari UCI.
2. **Eksekusi pada papan fisik ESP32-S3:** kompilasi target `xtensa-esp32s3-espidf`, *flash* ke papan, `hasil/uji_acuan_papan.csv`, `hasil/waktu_inferensi.csv`, dan akuisisi sensor `hasil/live_rekaman.csv`.
3. **Integrasi lintas kelas dengan 5C:** pembekuan resmi M2, pengujian broker bersama (`T-MQTT-01..06`), uji OTA nyata (`T-OTA-01..07`), dan berita acara `I1..I6`.
4. **Kompilasi visual grafik `gnuplot` dan PDF `pdflatex`.**

## 6. Daftar Pernyataan Bertanda `[PERLU VERIFIKASI]`
- Keluaran visual `dok/gnuplot/*.gp` — `gnuplot` belum terpasang di mesin penyusunan.
- Kompilasi `dok/laporan.pdf` — distribusi `TeX`/`pdflatex` belum terpasang di mesin penyusunan.
- Pengukuran `Papan int8` (`uji_acuan_papan.csv`, `waktu_inferensi.csv`) dan `mode live` (`live_rekaman.csv`) — perangkat keras ESP32-S3 dan larik sensor fisik belum terhubung.
- Pengujian broker & server OTA bersama Kelas 5C (`I1..I6`) — menunggu pasangan kelompok Kelas 5C.

## 7. Pernyataan Bebas Kredensial
Arsip dan repositori ini **tidak memuat kredensial, kata sandi, token, sertifikat klien, maupun kunci privat**. Berkas konfigurasi yang disertakan hanya `.env.contoh` dan `konfigurasi.contoh.yaml` bernilai kosong, sedangkan berkas rahasia lokal dikecualikan melalui `.gitignore`.
