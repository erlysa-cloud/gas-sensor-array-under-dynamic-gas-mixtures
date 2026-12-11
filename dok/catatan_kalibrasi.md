# Catatan Kalibrasi & Pengkondisian Sinyal (Mode Live)

- **Status:** `[PERLU VERIFIKASI]` — menunggu koneksi larik sensor gas fisik dan modul ADC (mis. ADS1115 via I2C) pada papan ESP32-S3.

## 1. Spesifikasi Perangkat Keras yang Wajib Diisi dari Lembar Data Resmi
| Parameter | Nilai | Sumber / Revisi Lembar Data |
|---|---|---|
| Varian modul ESP32-S3 | `[ISI VARIAN, mis. ESP32-S3-WROOM-1-N8R8]` | `[ISI REVISI & TANGGAL UNDUH]` |
| Kapasitas Flash & PSRAM | `[ISI, mis. 8 MB Flash, 8 MB PSRAM]` | `[ISI REVISI & TANGGAL UNDUH]` |
| Pengubah Analog-ke-Digital | `[ISI, mis. ADS1115 16-bit I2C 0x48..0x4B]` | `[ISI REVISI & TANGGAL UNDUH]` |
| Tipe & jumlah sensor gas fisik | `[ISI TIPE & JUMLAH SENSOR]` | `[ISI LEMBAR DATA SENSOR]` |

## 2. Prosedur Mode Live (Bagian 8.3)
1. **Waktu pemanasan (*warm-up*):** catat durasi pemanasan sensor sebelum pembacaan dianggap sah (umumnya $\ge 15$–$30$ menit untuk sensor MOX, sesuai lembar data sensor fisik yang dipakai).
2. **Rekaman garis dasar (*baseline*):** rekam `hasil/live_rekaman.csv` selama periode udara bersih tanpa paparan gas, lalu laporkan rata-rata, simpangan baku, dan laju hanyutan (*drift*) terhadap waktu serta suhu/kelembapan ruangan.
3. **Batas klaim:** D3 memakai 16 sensor Figaro TGS (4× TGS2600, 4× TGS2602, 4× TGS2610, 4× TGS2620) pada tegangan pemanas tetap 5 V dan kamar 60 ml aliran 300 ml/min. Pembacaan mode `live` di ruang kuliah **hanya dilaporkan sebagai pembacaan & bukti rantai akuisisi bekerja**, bukan sebagai klaim akurasi pengenalan gas D3.
