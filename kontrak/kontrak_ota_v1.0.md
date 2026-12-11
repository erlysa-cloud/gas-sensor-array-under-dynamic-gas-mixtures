# Kontrak Manifes dan Protokol OTA v1.0

- **Status:** Draf siap dibekukan pada Milestone M2 (menunggu tanda tangan perwakilan Kelas 5A dan 5C)
- **Versi Skema (`schema_version`):** `"1.0"`

## 1. Prinsip & Tata Letak Slot A/B
1. Dua slot OTA (`ota_0` = A, `ota_1` = B) dengan `otadata`; slot aktif tidak pernah ditimpa.
2. Verifikasi SHA-256 seluruh biner dilakukan **sebelum boot** (keadaan `VERIFYING`).
3. Setelah boot pertama dari slot baru (`SELF_TEST`), firmware wajib lulus 3 uji mandiri sebelum mengirim `CONFIRMED`:
   - Pembacaan ADC / perangkat keras berhasil dalam rentang wajar.
   - Inferensi pada 1 vektor acuan tersemat cocok dengan keluaran acuan.
   - Sambungan Wi-Fi & MQTT terbentuk dan menerbitkan minimal 1 pesan.
4. Bila uji mandiri gagal atau tenggat (`timeout_self_test_s`) / *watchdog* habis, perangkat kembali ke slot lama dan menerbitkan `ROLLED_BACK`.

## 2. Manifes OTA (`ota/offer`, diterbitkan 5C)
```json
{
  "schema_version": "1.0",
  "campaign_id": "ota-0001-01",
  "device_id": "g01-b01",
  "ts": "2026-12-11T10:30:00Z",

  "fw_version": "0.2.0",
  "fw_version_code": 2,
  "fw_sha256": "<sha256 biner firmware>",
  "fw_size_byte": 1048576,

  "chunk_size_byte": 1024,
  "chunk_count": 1024,
  "chunk_encoding": "base64",

  "min_fw_version_code": 1,
  "allow_downgrade": false,

  "timeout_unduh_s": 180,
  "timeout_self_test_s": 45,

  "catatan": "Contoh nilai ukuran/timeout bersifat ilustratif; disepakati final pada M2."
}
```

## 3. Muatan Potongan (`ota/chunk`, diterbitkan 5C, QoS 1)
- Medan: `schema_version`, `campaign_id`, `device_id`, `seq` (0-based), `total`, `data` (base64), `chunk_sha256`.
- **Idempotensi wajib:** perangkat menulis potongan ke offset `seq * chunk_size_byte` pada slot pasif (bukan penulisan berurutan buta) dan menandai bitmask `seq` yang telah diterima agar potongan duplikat atau tidak berurutan tetap menghasilkan hash akhir identik (`T-OTA-07`).

## 4. Kesepuluh Keadaan Wajib (`ota/status`)
1. `IDLE` (`null`, `kampanye_selesai`, `kampanye_dibatalkan`)
2. `OFFERED` (`null`)
3. `DOWNLOADING` (`null`)
4. `VERIFYING` (`null`)
5. `READY_TO_BOOT` (`null`)
6. `REBOOTING` (`null`)
7. `SELF_TEST` (`null`)
8. `CONFIRMED` (`null`, `rollback_selesai`)
9. `FAILED` (`manifes_tidak_sah`, `versi_turun`, `ukuran_melebihi_slot`, `unduh_tidak_lengkap`, `hash_tidak_cocok`, `tulis_flash_gagal`)
10. `ROLLED_BACK` (`self_test_gagal`, `self_test_timeout`, `boot_gagal_watchdog`)

## 5. Konfirmasi Potongan (`ota/ack`)
- Medan: `schema_version`, `campaign_id`, `device_id`, `seq`, `diterima` (bool), `chunk_hash_cocok` (bool).
- Dikirim per potongan (atau per 8 potongan bila disepakati; baku awal: per potongan).

## 6. Riwayat Versi Kontrak
| Versi | Tanggal | Disetujui oleh | Perubahan |
|---|---|---|---|
| 1.0 | `[ISI TANGGAL M2]` | `[Perwakilan 5A]` / `[Perwakilan 5C]` | Versi awal, dibekukan pada M2 |
