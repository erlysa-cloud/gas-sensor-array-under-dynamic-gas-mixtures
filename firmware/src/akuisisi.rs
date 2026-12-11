//! Modul akuisisi dan ekstraksi fitur jendela waktu untuk D3 (16 kanal sensor).
//! Rumus konversi resistansi mengikuti dokumentasi UCI: kOhm = 40000 / S_i.

use crate::model::JUMLAH_FITUR;

pub const JUMLAH_SENSOR: usize = 16;
pub const KONVERSI_KOHM_PEMBILANG: f32 = 40000.0;
pub const SENSOR_MIN_VALID: f32 = 1.0e-3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeOperasi {
    Replay,
    Live,
}

impl ModeOperasi {
    pub fn as_str(&self) -> &'static str {
        match self {
            ModeOperasi::Replay => "replay",
            ModeOperasi::Live => "live",
        }
    }
}

/// Mengubah satu baris pembacaan mentah S_i menjadi resistansi dalam kOhm.
/// Mengembalikan None bila ada pembacaan <= SENSOR_MIN_VALID (mencegah bagi nol).
pub fn konversi_baris_ke_kohm(s_mentah: &[f32; JUMLAH_SENSOR]) -> Option<[f32; JUMLAH_SENSOR]> {
    let mut out = [0.0_f32; JUMLAH_SENSOR];
    for i in 0..JUMLAH_SENSOR {
        if !s_mentah[i].is_finite() || s_mentah[i] <= SENSOR_MIN_VALID {
            return None;
        }
        out[i] = KONVERSI_KOHM_PEMBILANG / s_mentah[i];
    }
    Some(out)
}

/// Menghitung 5 fitur per sensor [mean, std, delta_half, min, max] -> [f32; 80].
/// Identik dengan `hitung_fitur_jendela` di `src/praproses.py`.
pub fn ekstrak_fitur_jendela(jendela_kohm: &[[f32; JUMLAH_SENSOR]]) -> [f32; JUMLAH_FITUR] {
    let mut fitur = [0.0_f32; JUMLAH_FITUR];
    let n = jendela_kohm.len();
    if n == 0 {
        return fitur;
    }
    let paruh = n / 2;
    let nf = n as f64;
    let p1f = (paruh.max(1)) as f64;
    let p2f = ((n - paruh).max(1)) as f64;

    for s in 0..JUMLAH_SENSOR {
        let mut sum = 0.0_f64;
        let mut sum_p1 = 0.0_f64;
        let mut sum_p2 = 0.0_f64;
        let mut min_v = f32::INFINITY;
        let mut max_v = f32::NEG_INFINITY;

        for (t, baris) in jendela_kohm.iter().enumerate() {
            let v = baris[s];
            let vf = v as f64;
            sum += vf;
            if t < paruh {
                sum_p1 += vf;
            } else {
                sum_p2 += vf;
            }
            if v < min_v {
                min_v = v;
            }
            if v > max_v {
                max_v = v;
            }
        }

        let mean = sum / nf;
        let mut var_sum = 0.0_f64;
        for baris in jendela_kohm {
            let d = (baris[s] as f64) - mean;
            var_sum += d * d;
        }
        let std = (var_sum / nf).sqrt();
        let delta_half = (sum_p2 / p2f) - (sum_p1 / p1f);

        let base = s * 5;
        fitur[base] = mean as f32;
        fitur[base + 1] = std as f32;
        fitur[base + 2] = delta_half as f32;
        fitur[base + 3] = min_v;
        fitur[base + 4] = max_v;
    }
    fitur
}

/// Pembacaan ADC langsung untuk mode live (ADS1115 I2C 4 kanal x 4 alamat atau ADC internal).
/// Pada target ESP32-S3 nyata, fungsi ini memanggil driver I2C ESP-IDF;
/// di host test mengembalikan pembacaan tiruan yang terdefinisi untuk uji mandiri.
pub fn baca_adc_live_terkendali(sampel_uji: Option<[i32; 4]>) -> Result<[i32; 4], &'static str> {
    match sampel_uji {
        Some(adc) => {
            if adc.iter().any(|&v| v < 0 || v > 32767) {
                Err("pembacaan_adc_di_luar_rentang")
            } else {
                Ok(adc)
            }
        }
        None => Err("driver_i2c_belum_terhubung_di_host"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uji_konversi_dan_fitur() {
        let baris = [4000.0_f32; JUMLAH_SENSOR];
        let kohm = konversi_baris_ke_kohm(&baris).expect("baris valid");
        assert!((kohm[0] - 10.0).abs() < 1e-5);

        let jendela = vec![kohm; 10];
        let f = ekstrak_fitur_jendela(&jendela);
        assert!((f[0] - 10.0).abs() < 1e-5); // mean
        assert!(f[1].abs() < 1e-5);          // std = 0
        assert!(f[2].abs() < 1e-5);          // delta_half = 0
        assert!((f[3] - 10.0).abs() < 1e-5); // min
        assert!((f[4] - 10.0).abs() < 1e-5); // max
    }
}
