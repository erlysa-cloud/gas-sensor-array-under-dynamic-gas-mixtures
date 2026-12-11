"""
tools/bangkit_nilai_laporan.py — Membangkitkan dok/nilai.tex secara otomatis dari
data/ringkasan_muat_D3.json, hasil/ringkasan_evaluasi_P3.json, hasil/manifes_uji.json.sha256,
dan hasil/model_rs.sha256 agar tidak ada angka yang diketik manual di laporan.tex.
"""

from __future__ import annotations

import json
from datetime import datetime, timezone
from pathlib import Path


def fmt_id(val: float, dec: int = 2) -> str:
    return f"{val:.{dec}f}".replace(".", ",")


def main() -> None:
    muat = json.loads(Path("data/ringkasan_muat_D3.json").read_text(encoding="utf-8"))
    eval_p3 = json.loads(Path("hasil/ringkasan_evaluasi_P3.json").read_text(encoding="utf-8"))
    manifes = json.loads(Path("hasil/manifes_uji.json").read_text(encoding="utf-8"))

    sha_manifes = Path("hasil/manifes_uji.json.sha256").read_text(encoding="utf-8").split()[0][:12]
    sha_model_rs = (
        Path("hasil/model_rs.sha256").read_text(encoding="utf-8").split()[0][:12]
        if Path("hasil/model_rs.sha256").exists()
        else "belum_ekspor"
    )

    k_co = next(k for k in muat["kampanye"] if k["berkas"] == "ethylene_CO.txt")
    k_me = next(k for k in muat["kampanye"] if k["berkas"] == "ethylene_methane.txt")
    baris_co = k_co["baris_terbaca_valid"]
    baris_me = k_me["baris_terbaca_valid"]
    baris_total = baris_co + baris_me
    selisih = baris_total - 4178504

    co_cv = eval_p3["ethylene_CO"]["cv_luar"]
    co_beku = eval_p3["ethylene_CO"]["uji_beku"]
    kuant = co_beku["kuantisasi_info"]

    jendela_co = manifes["kampanye"]["ethylene_CO"]["total_jendela"]
    jendela_me = manifes["kampanye"]["ethylene_methane"]["total_jendela"]

    lines = [
        "% DIBANGKITKAN OLEH tools/bangkit_nilai_laporan.py -- JANGAN DIEDIT MANUAL.",
        f"\\newcommand{{\\tanggalLaporan}}{{{datetime.now(timezone.utc).strftime('%Y-%m-%d')}}}",
        f"\\newcommand{{\\barisTotalValid}}{{{baris_total:,}}}".replace(",", "."),
        f"\\newcommand{{\\barisCOValid}}{{{baris_co:,}}}".replace(",", "."),
        f"\\newcommand{{\\barisMethaneValid}}{{{baris_me:,}}}".replace(",", "."),
        f"\\newcommand{{\\selisihLaman}}{{{selisih:+,}}}".replace(",", "."),
        f"\\newcommand{{\\jendelaCO}}{{{jendela_co:,}}}".replace(",", "."),
        f"\\newcommand{{\\jendelaMethane}}{{{jendela_me:,}}}".replace(",", "."),
        f"\\newcommand{{\\jedaBaris}}{{{manifes['jeda_minimum_baris']}}}",
        f"\\newcommand{{\\ridgeCoMaeMean}}{{{fmt_id(co_cv['ridge']['CO']['mae']['mean'])}}}",
        f"\\newcommand{{\\ridgeCoMaeStd}}{{{fmt_id(co_cv['ridge']['CO']['mae']['std'])}}}",
        f"\\newcommand{{\\ridgeEtMaeMean}}{{{fmt_id(co_cv['ridge']['etilena']['mae']['mean'])}}}",
        f"\\newcommand{{\\ridgeEtMaeStd}}{{{fmt_id(co_cv['ridge']['etilena']['mae']['std'])}}}",
        f"\\newcommand{{\\mlpCoMaeMean}}{{{fmt_id(co_cv['mlp']['CO']['mae']['mean'])}}}",
        f"\\newcommand{{\\mlpCoMaeStd}}{{{fmt_id(co_cv['mlp']['CO']['mae']['std'])}}}",
        f"\\newcommand{{\\mlpEtMaeMean}}{{{fmt_id(co_cv['mlp']['etilena']['mae']['mean'])}}}",
        f"\\newcommand{{\\mlpEtMaeStd}}{{{fmt_id(co_cv['mlp']['etilena']['mae']['std'])}}}",
        f"\\newcommand{{\\mlpBekuCoMae}}{{{fmt_id(co_beku['mlp_f32']['CO']['mae'])}}}",
        f"\\newcommand{{\\mlpBekuCoRmse}}{{{fmt_id(co_beku['mlp_f32']['CO']['rmse'])}}}",
        f"\\newcommand{{\\mlpBekuCoBias}}{{{fmt_id(co_beku['mlp_f32']['CO']['bias'])}}}",
        f"\\newcommand{{\\mlpBekuCoRdua}}{{{fmt_id(co_beku['mlp_f32']['CO']['r2'], 3)}}}",
        f"\\newcommand{{\\mlpBekuEtMae}}{{{fmt_id(co_beku['mlp_f32']['etilena']['mae'])}}}",
        f"\\newcommand{{\\mlpBekuEtRmse}}{{{fmt_id(co_beku['mlp_f32']['etilena']['rmse'])}}}",
        f"\\newcommand{{\\mlpBekuEtBias}}{{{fmt_id(co_beku['mlp_f32']['etilena']['bias'])}}}",
        f"\\newcommand{{\\mlpBekuEtRdua}}{{{fmt_id(co_beku['mlp_f32']['etilena']['r2'], 3)}}}",
        f"\\newcommand{{\\simIntCoMae}}{{{fmt_id(co_beku['mlp_simulasi_int8']['CO']['mae'])}}}",
        f"\\newcommand{{\\simIntEtMae}}{{{fmt_id(co_beku['mlp_simulasi_int8']['etilena']['mae'])}}}",
        f"\\newcommand{{\\ukuranBobotByte}}{{{kuant['ukuran_bobot_byte']}}}",
        f"\\newcommand{{\\penyanggaKerjaByte}}{{{kuant['penyangga_kerja_byte']}}}",
        f"\\newcommand{{\\shaManifes}}{{{sha_manifes}}}",
        f"\\newcommand{{\\shaModelRs}}{{{sha_model_rs}}}",
    ]
    Path("dok/nilai.tex").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("[nilai] Selesai menulis dok/nilai.tex")


if __name__ == "__main__":
    main()
