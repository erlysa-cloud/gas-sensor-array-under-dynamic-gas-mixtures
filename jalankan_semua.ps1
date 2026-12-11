# Skrip eksekusi rantai penuh Kelas 5A (P3/D3) setelah arsip D3 tersedia di data/raw/
$ErrorActionPreference = "Stop"

$py = ".\.venv\Scripts\python.exe"
if (-not (Test-Path $py)) {
    throw "Virtual environment .venv belum ada. Buat dengan: python -m venv .venv"
}

Write-Host "=== [1/7] Verifikasi SHA-256 & Kartu Data D3 (M1) ==="
& $py src/muat.py --config src/konfigurasi.yaml

Write-Host "=== [2/7] Uji unit anti-kebocoran & ekstraksi jendela bertahap ==="
& $py src/praproses.py --uji-unit
& $py src/praproses.py --config src/konfigurasi.yaml

Write-Host "=== [3/7] Bekukan manifes himpunan uji (commit terpisah sebelum tuning!) ==="
& $py src/latih.py --config src/konfigurasi.yaml --bekukan-manifes
if (Test-Path ".git") {
    git add hasil/manifes_uji.json hasil/manifes_uji.json.sha256
    git commit -m "chore(m3): bekukan manifes uji D3 sebelum penyetelan"
}

Write-Host "=== [4/7] Pelatihan dua jalan untuk bukti reproduktibilitas (T-VAL-04) ==="
& $py src/latih.py --config src/konfigurasi.yaml --jalankan-pelatihan --tag-keluaran utama
& $py src/latih.py --config src/konfigurasi.yaml --jalankan-pelatihan --tag-keluaran ulang

Write-Host "=== [5/7] Evaluasi, cek reproduktibilitas, & ekspor .dat gnuplot ==="
& $py src/evaluasi.py --metrik hasil/metrik_P3_utama.json --metrik-pembanding hasil/metrik_P3_ulang.json

Write-Host "=== [6/7] Ekspor bobot ke Rust & buat 100 vektor acuan ==="
& $py tools/ekspor_bobot.py --config src/konfigurasi.yaml
& $py tools/ekspor_bobot.py --config src/konfigurasi.yaml
& $py tools/buat_vektor_acuan.py --config src/konfigurasi.yaml
& $py tools/bangkit_nilai_laporan.py

Write-Host "=== [7/7] Uji unit Rust & kesetaraan vektor acuan di host ==="
Push-Location firmware
try {
    cargo test
    cargo run -- simulasi_host_csv
} finally {
    Pop-Location
}

Write-Host "=== Selesai! ==="
