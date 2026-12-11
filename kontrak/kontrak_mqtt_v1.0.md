# Kontrak Topik dan Muatan MQTT v1.0

- **Status:** Draf siap dibekukan pada Milestone M2 (menunggu tanda tangan perwakilan Kelas 5A dan 5C)
- **Versi Skema (`schema_version`):** `"1.0"`
- **Tugas Kelas 5A terkait:** P3 — Regresi Konsentrasi pada D3 (*Dynamic Gas Mixtures*)

## 1. Pola Topik
```text
iot5/{tenant}/{device_id}/{kategori}/{subtopik}
```
* `{tenant}`: pengenal pasangan kelompok (huruf kecil, angka, tanda hubung; mis. `g01`).
* `{device_id}`: unik per papan ESP32-S3, panjang tetap, tidak dipakai ulang (mis. `g01-b01`).
* `{kategori}`: `telemetry`, `event`, `ota`, atau `state`.

## 2. Daftar Topik dan Batas Laju yang Disepakati
| Subtopik | Penerbit | QoS | Retained | Laju Maksimum | Catatan |
|---|---|---:|---|---|---|
| `telemetry/inference` | 5A | 1 | tidak | `1/detik` | Wajib deduplikasi via `(device_id, msg_id)` |
| `telemetry/raw` | 5A | 0 | tidak | `10/detik` | Dibatasi di sisi perangkat; kehilangan paket ditoleransi |
| `telemetry/health` | 5A | 1 | tidak | `1/menit` | Kesehatan heap, RSSI, `slot_aktif` |
| `event/alarm` | 5A | 1 | tidak | Jeda min. `10 detik` | Jenis yang diizinkan: `konsentrasi_tinggi`, `sensor_jenuh`, `kalibrasi_hanyut` |
| `ota/status` | 5A | 1 | tidak | per transisi keadaan | 10 keadaan baku sesuai `kontrak_ota_v1.0.md` |
| `ota/ack` | 5A | 1 | tidak | 1 per potongan (atau batch 8) | Konfirmasi penerimaan & hash potongan |
| `ota/offer` | 5C | 1 | tidak | per kampanye | Hak terbit HANYA untuk server OTA 5C |
| `ota/chunk` | 5C | 1 | tidak | `20/detik` | Hak terbit HANYA untuk server OTA 5C |
| `state/online` | 5A | 1 | **ya** | saat sambung & putus | LWT `will` (`status: offline, alasan: will`) vs `shutdown` terkendali |

## 3. Medan Wajib Bersama (Semua Muatan JSON UTF-8)
- `schema_version` (string): `"1.0"`
- `device_id` (string): wajib sama dengan `{device_id}` pada topik
- `msg_id` (string): unik per perangkat (format disarankan: `{device_id}-{urut:09d}`)
- `ts` (string): UTC ISO 8601 dengan zona eksplisit (`YYYY-MM-DDTHH:MM:SSZ`)
- `ts_sync` (boolean): `false` bila RTC/NTP belum sinkron (platform 5C memakai waktu terima)
- `uptime_ms` (integer): lama hidup perangkat dalam milidetik
- `fw_version` (string): versi semantik firmware yang sedang berjalan
- `mode` (string): `"replay"` atau `"live"`
- `synthetic` (boolean): `true` hanya untuk penerbit tiruan & uji beban; `false` untuk perangkat/replay nyata

## 4. Muatan Khusus P3 (Regresi) pada `telemetry/inference`
```json
{
  "schema_version": "1.0",
  "device_id": "g01-b01",
  "msg_id": "g01-b01-000000001",
  "ts": "2026-12-11T10:30:00Z",
  "ts_sync": true,
  "uptime_ms": 12500,
  "fw_version": "0.1.0",
  "mode": "replay",
  "synthetic": false,

  "model_id": "P3-ethylene_CO-v1",
  "model_sha256": "<sha256 model>",
  "tugas": "regresi",
  "label": null,
  "label_idx": null,
  "skor": null,
  "nilai": {
    "CO": 0.0,
    "etilena": 0.0
  },
  "nilai_satuan": "ppm",
  "latensi_inferensi_us": 0,
  "sumber_cuplikan": "D3:ethylene_CO:jendela00000"
}
```
*(Angka `0.0` / `0` pada contoh di atas bersifat **ilustratif**).*

## 5. Aturan Validasi Sisi Platform (5C)
- Ukuran maksimum muatan: `4096 byte` (`terlalu_besar` jika melampaui).
- Muatan gagal validasi (`json_tidak_sah`, `versi_tidak_dikenal`, `medan_hilang`, `tipe_salah`, `id_tidak_cocok`, `terlalu_besar`) wajib masuk ke **tabel surat mati** beserta muatan utuh dan alasannya.
- Nilai numerik di luar rentang wajar (mis. `< -50` atau `> 5000` ppm) disimpan dengan penanda `di_luar_rentang` agar tidak mencemari statistik.

## 6. Riwayat Versi Kontrak
| Versi | Tanggal | Disetujui oleh | Perubahan |
|---|---|---|---|
| 1.0 | `[ISI TANGGAL M2]` | `[Perwakilan 5A]` / `[Perwakilan 5C]` | Versi awal untuk tugas P3/D3, dibekukan pada M2 |
