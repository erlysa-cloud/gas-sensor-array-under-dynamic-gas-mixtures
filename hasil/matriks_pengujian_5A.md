# Matriks Pengujian Kelas 5A (Lampiran C.1)

> Status diisi jujur (`LULUS`, `GAGAL`, atau `BELUM`) sesuai kondisi pengujian aktual.

| Kode | Yang Diuji | Bukti | Status |
|---|---|---|---|
| `T-DAT-01` | Hash setiap berkas unduhan cocok pada dua kali pemeriksaan | `data/checksums.sha256` | BELUM |
| `T-DAT-02` | Jumlah baris hasil hitungan sendiri dan selisihnya terhadap laman UCI | `data/kartu_data_D3.md` | BELUM |
| `T-DAT-03` | Sebaran target per gas | `data/kartu_data_D3.md` | BELUM |
| `T-VAL-01` | Pembagian blok waktu berjeda tidak menempatkan jendela lintas sisi | `hasil/manifes_uji.json` | BELUM |
| `T-VAL-02` | Manifes uji di-*commit* sebelum *commit* penyetelan pertama | `riwayat commit` | BELUM |
| `T-VAL-03` | Parameter penskalaan dihitung hanya dari lipatan latih | `src/praproses.py` | BELUM |
| `T-VAL-04` | Hasil dapat diulang dengan *seed* yang sama | `hasil/metrik_P3_*.json` | BELUM |
| `T-MOD-01` | Garis dasar Ridge dilatih dan dibandingkan | `hasil/skor_per_lipatan.csv` | BELUM |
| `T-MOD-02` | Metrik per lipatan tersimpan, bukan hanya rata-rata | `hasil/skor_per_lipatan.csv` | BELUM |
| `T-MOD-03` | Ukuran bobot dan penyangga kerja di bawah anggaran | `tools/ekspor_bobot.py` | BELUM |
| `T-INF-01` | $\ge 100$ vektor acuan, selisih papan terhadap Python di bawah ambang | `hasil/uji_acuan_papan.csv` | BELUM (host Rust lolos `cargo test`) |
| `T-INF-02` | Kasus batas disertakan (nilai ekstrem & nol) | `hasil/vektor_acuan.csv` | BELUM |
| `T-INF-03` | Waktu inferensi dari $\ge 1000$ pengulangan: median, p95, maksimum | `hasil/waktu_inferensi.csv` | BELUM (host Rust lolos `cargo test`) |
| `T-MQTT-01` | Muatan terbit lolos validasi skema platform tanpa penolakan | `hasil/penghitung_penerimaan.csv` (5C) | BELUM |
| `T-MQTT-02` | Pembatasan laju ditegakkan di perangkat | `firmware/src/telemetri.rs` (`cargo test`) | BELUM (di papan fisik) |
| `T-MQTT-03` | Pesan wasiat terbit saat sambungan terputus paksa | `rekaman broker` | BELUM |
| `T-MQTT-05` | Perangkat menandai `ts_sync: false` bila jam belum sinkron | `firmware/src/telemetri.rs` | BELUM (di papan fisik) |
| `T-MQTT-06` | Sesi telemetri kontinu $\ge 30$ menit tanpa putus tak terjelaskan | `rekaman sesi I2` | BELUM |
| `T-OTA-01..07` | 7 skenario OTA termasuk `T-OTA-04` dan `T-OTA-05` (*rollback*) | `firmware/src/ota.rs` (`cargo test` LULUS di host; log papan fisik `hasil/ota_status_T-OTA-0*.log` BELUM) | BELUM (di papan fisik) |
| `T-RPL-01` | Mode `replay` berjalan penuh atas cuplikan berlabel | `hasil/replay_hasil.csv` | BELUM |
| `T-LIV-01` | Mode `live` membaca sensor; garis dasar dan hanyutan terekam | `hasil/live_rekaman.csv` | BELUM |
