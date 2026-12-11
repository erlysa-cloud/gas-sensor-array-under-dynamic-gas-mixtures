"""
src/evaluasi.py — Ringkasan metrik per lipatan (mean, std, min, max),
verifikasi reproduktibilitas dua jalan (T-VAL-04), dan pembangkit berkas .dat untuk gnuplot.
"""

from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path
from typing import Any

import numpy as np


def rangkum_metrik(jalur_json: Path) -> dict[str, Any]:
    data = json.loads(jalur_json.read_text(encoding="utf-8"))
    ringkasan: dict[str, Any] = {}
    for nama, kamp in data["hasil"].items():
        gp = kamp["gas_pendamping"]
        lipatan = kamp["lipatan_cv"]
        ringkasan[nama] = {"cv_luar": {}, "uji_beku": kamp["uji_beku"]}
        for model_key in ("ridge", "mlp"):
            ringkasan[nama]["cv_luar"][model_key] = {}
            for gas in (gp, "etilena"):
                ringkasan[nama]["cv_luar"][model_key][gas] = {}
                for metrik in ("mae", "rmse", "bias", "r2"):
                    vals = [f[model_key][gas][metrik] for f in lipatan]
                    ringkasan[nama]["cv_luar"][model_key][gas][metrik] = {
                        "mean": float(np.mean(vals)),
                        "std": float(np.std(vals, ddof=0)),
                        "min": float(np.min(vals)),
                        "max": float(np.max(vals)),
                        "per_lipatan": vals,
                    }
    return ringkasan


def ekspor_dat_gnuplot(
    jalur_skor_csv: Path,
    jalur_residu_csv: Path,
    dir_dat: Path,
    kampanye_utama: str,
) -> None:
    """Mengubah keluaran CSV menjadi berkas .dat tanpa angka tertanam di skrip .gp."""
    dir_dat.mkdir(parents=True, exist_ok=True)

    # 1. dok/dat/skor_per_lipatan.dat (kolom whitespace untuk gnuplot)
    baris_dat_skor = [
        "# lipatan ridge_mae_p mlp_mae_p ridge_mae_e mlp_mae_e ridge_rmse_p mlp_rmse_p ridge_rmse_e mlp_rmse_e"
    ]
    with jalur_skor_csv.open("r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for row in reader:
            if row["kampanye"] != kampanye_utama:
                continue
            baris_dat_skor.append(
                f"{row['lipatan']} "
                f"{row['ridge_mae_pendamping']} {row['mlp_mae_pendamping']} "
                f"{row['ridge_mae_etilena']} {row['mlp_mae_etilena']} "
                f"{row['ridge_rmse_pendamping']} {row['mlp_rmse_pendamping']} "
                f"{row['ridge_rmse_etilena']} {row['mlp_rmse_etilena']}"
            )
    (dir_dat / "skor_per_lipatan.dat").write_text(
        "\n".join(baris_dat_skor) + "\n", encoding="utf-8"
    )

    # 2. dok/dat/residu_p3.dat (sampel merata maksimum 2000 titik agar PDF gnuplot tetap ringan)
    baris_semua = []
    with jalur_residu_csv.open("r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for row in reader:
            if row["kampanye"] == kampanye_utama:
                baris_semua.append(row)

    langkah = max(1, len(baris_semua) // 2000)
    baris_dat_res = [
        "# indeks_sampel pendamping_acuan_ppm pendamping_pred_ppm pendamping_residu_ppm "
        "etilena_acuan_ppm etilena_pred_ppm etilena_residu_ppm"
    ]
    for row in baris_semua[::langkah]:
        baris_dat_res.append(
            f"{row['indeks_sampel']} {row['pendamping_acuan_ppm']} {row['pendamping_pred_ppm']} "
            f"{row['pendamping_residu_ppm']} {row['etilena_acuan_ppm']} {row['etilena_pred_ppm']} "
            f"{row['etilena_residu_ppm']}"
        )
    (dir_dat / "residu_p3.dat").write_text("\n".join(baris_dat_res) + "\n", encoding="utf-8")


def cek_reproduktibilitas(jalur_1: Path, jalur_2: Path) -> bool:
    """Memeriksa apakah dua jalan pelatihan dengan seed sama menghasilkan metrik identik (T-VAL-04)."""
    d1 = json.loads(jalur_1.read_text(encoding="utf-8"))["hasil"]
    d2 = json.loads(jalur_2.read_text(encoding="utf-8"))["hasil"]
    for nama in d1:
        for f1, f2 in zip(d1[nama]["lipatan_cv"], d2[nama]["lipatan_cv"]):
            gp = d1[nama]["gas_pendamping"]
            for m in ("ridge", "mlp"):
                for g in (gp, "etilena"):
                    for k in ("mae", "rmse", "bias", "r2"):
                        if abs(f1[m][g][k] - f2[m][g][k]) > 1e-6:
                            return False
    return True


def main() -> None:
    parser = argparse.ArgumentParser(description="Evaluasi dan ekspor .dat gnuplot P3")
    parser.add_argument("--metrik", default="hasil/metrik_P3_utama.json")
    parser.add_argument("--metrik-pembanding", default="")
    parser.add_argument("--kampanye-utama", default="ethylene_CO")
    args = parser.parse_args()

    jalur_metrik = Path(args.metrik)
    ringkasan = rangkum_metrik(jalur_metrik)
    Path("hasil/ringkasan_evaluasi_P3.json").write_text(
        json.dumps(ringkasan, indent=2), encoding="utf-8"
    )

    ekspor_dat_gnuplot(
        Path("hasil/skor_per_lipatan.csv"),
        Path("hasil/residu_P3.csv"),
        Path("dok/dat"),
        args.kampanye_utama,
    )

    if args.metrik_pembanding:
        identik = cek_reproduktibilitas(jalur_metrik, Path(args.metrik_pembanding))
        print(f"[evaluasi] Reproduktibilitas dua jalan (T-VAL-04): {'LULUS' if identik else 'GAGAL'}")
        if not identik:
            raise SystemExit(1)

    print("[evaluasi] Selesai menulis hasil/ringkasan_evaluasi_P3.json dan dok/dat/*.dat")


if __name__ == "__main__":
    main()
