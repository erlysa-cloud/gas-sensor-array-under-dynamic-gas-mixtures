//! Modul telemetri MQTT: menyusun muatan JSON sesuai kontrak v1.0
//! dan menegakkan pembatasan laju terbit di sisi perangkat (Aturan M6).

use crate::akuisisi::ModeOperasi;
use crate::model::{MODEL_ID, MODEL_SHA256};
use crate::ota::OtaStatusPayload;

pub const SCHEMA_VERSION: &str = "1.0";
pub const FW_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pembatas laju sederhana berbasis waktu monoton (milidetik).
pub struct PembatasLaju {
    interval_min_ms: u64,
    terakhir_terbit_ms: Option<u64>,
}

impl PembatasLaju {
    pub fn baru(interval_min_ms: u64) -> Self {
        Self {
            interval_min_ms,
            terakhir_terbit_ms: None,
        }
    }

    pub fn boleh_terbit(&mut self, sekarang_ms: u64) -> bool {
        match self.terakhir_terbit_ms {
            None => {
                self.terakhir_terbit_ms = Some(sekarang_ms);
                true
            }
            Some(prev) if sekarang_ms.saturating_sub(prev) >= self.interval_min_ms => {
                self.terakhir_terbit_ms = Some(sekarang_ms);
                true
            }
            _ => false,
        }
    }
}

pub struct PenghitungPesan {
    pub device_id: String,
    urut: u64,
}

impl PenghitungPesan {
    pub fn baru(device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            urut: 0,
        }
    }

    pub fn berikutnya(&mut self) -> String {
        self.urut += 1;
        format!("{}-{:09}", self.device_id, self.urut)
    }
}

pub fn susun_muatan_inferensi_p3(
    penghitung: &mut PenghitungPesan,
    ts_utc: &str,
    ts_sync: bool,
    uptime_ms: u64,
    mode: ModeOperasi,
    gas_pendamping: &str,
    nilai_pendamping_ppm: f32,
    nilai_etilena_ppm: f32,
    latensi_us: u64,
    sumber_cuplikan: &str,
) -> String {
    let msg_id = penghitung.berikutnya();
    format!(
        concat!(
            "{{\"schema_version\":\"{}\",\"device_id\":\"{}\",\"msg_id\":\"{}\",",
            "\"ts\":\"{}\",\"ts_sync\":{},\"uptime_ms\":{},\"fw_version\":\"{}\",",
            "\"mode\":\"{}\",\"synthetic\":false,",
            "\"model_id\":\"{}\",\"model_sha256\":\"{}\",\"tugas\":\"regresi\",",
            "\"label\":null,\"label_idx\":null,\"skor\":null,",
            "\"nilai\":{{\"{}\":{:.3},\"etilena\":{:.3}}},\"nilai_satuan\":\"ppm\",",
            "\"latensi_inferensi_us\":{},\"sumber_cuplikan\":\"{}\"}}"
        ),
        SCHEMA_VERSION,
        penghitung.device_id,
        msg_id,
        ts_utc,
        ts_sync,
        uptime_ms,
        FW_VERSION,
        mode.as_str(),
        MODEL_ID,
        MODEL_SHA256,
        gas_pendamping,
        nilai_pendamping_ppm,
        nilai_etilena_ppm,
        latensi_us,
        sumber_cuplikan,
    )
}

pub fn susun_muatan_raw(
    penghitung: &mut PenghitungPesan,
    ts_utc: &str,
    ts_sync: bool,
    uptime_ms: u64,
    mode: ModeOperasi,
    adc: &[i32; 16],
    kohm: &[f32; 16],
) -> String {
    let msg_id = penghitung.berikutnya();
    let kanal = "[\"s00\",\"s01\",\"s02\",\"s03\",\"s04\",\"s05\",\"s06\",\"s07\",\"s08\",\"s09\",\"s10\",\"s11\",\"s12\",\"s13\",\"s14\",\"s15\"]";
    let adc_str = adc.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
    let kohm_str = kohm
        .iter()
        .map(|v| format!("{:.3}", v))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        concat!(
            "{{\"schema_version\":\"{}\",\"device_id\":\"{}\",\"msg_id\":\"{}\",",
            "\"ts\":\"{}\",\"ts_sync\":{},\"uptime_ms\":{},\"fw_version\":\"{}\",",
            "\"mode\":\"{}\",\"synthetic\":false,",
            "\"kanal\":{},\"nilai_adc\":[{}],\"nilai_satuan\":\"LSB\",",
            "\"resistansi_kohm\":[{}],\"suhu_c\":null,\"kelembapan_rh\":null,",
            "\"catatan\":\"Daftar kanal tetap selama satu sesi.\"}}"
        ),
        SCHEMA_VERSION,
        penghitung.device_id,
        msg_id,
        ts_utc,
        ts_sync,
        uptime_ms,
        FW_VERSION,
        mode.as_str(),
        kanal,
        adc_str,
        kohm_str,
    )
}

pub fn susun_muatan_state_online(
    penghitung: &mut PenghitungPesan,
    ts_utc: &str,
    ts_sync: bool,
    uptime_ms: u64,
    mode: ModeOperasi,
    status: &str,
    alasan: &str,
    slot_aktif: &str,
) -> String {
    let msg_id = penghitung.berikutnya();
    format!(
        concat!(
            "{{\"schema_version\":\"{}\",\"device_id\":\"{}\",\"msg_id\":\"{}\",",
            "\"ts\":\"{}\",\"ts_sync\":{},\"uptime_ms\":{},\"fw_version\":\"{}\",",
            "\"mode\":\"{}\",\"synthetic\":false,",
            "\"status\":\"{}\",\"alasan\":\"{}\",\"slot_aktif\":\"{}\"}}"
        ),
        SCHEMA_VERSION,
        penghitung.device_id,
        msg_id,
        ts_utc,
        ts_sync,
        uptime_ms,
        FW_VERSION,
        mode.as_str(),
        status,
        alasan,
        slot_aktif,
    )
}

pub fn susun_muatan_ota_status(
    penghitung: &mut PenghitungPesan,
    ts_utc: &str,
    ts_sync: bool,
    uptime_ms: u64,
    s: &OtaStatusPayload,
) -> String {
    let msg_id = penghitung.berikutnya();
    let alasan_json = match &s.alasan {
        Some(a) => format!("\"{}\"", a),
        None => "null".to_string(),
    };
    format!(
        concat!(
            "{{\"schema_version\":\"{}\",\"device_id\":\"{}\",\"msg_id\":\"{}\",",
            "\"ts\":\"{}\",\"ts_sync\":{},\"uptime_ms\":{},\"campaign_id\":\"{}\",",
            "\"state\":\"{}\",\"state_sebelumnya\":\"{}\",\"alasan\":{},",
            "\"chunk_diterima\":{},\"chunk_total\":{},",
            "\"fw_version_berjalan\":\"{}\",\"fw_version_sasaran\":\"{}\",",
            "\"slot_aktif\":\"{}\",\"slot_sasaran\":\"{}\"}}"
        ),
        SCHEMA_VERSION,
        penghitung.device_id,
        msg_id,
        ts_utc,
        ts_sync,
        uptime_ms,
        s.campaign_id,
        s.state.as_str(),
        s.state_sebelumnya.as_str(),
        alasan_json,
        s.chunk_diterima,
        s.chunk_total,
        s.fw_version_berjalan,
        s.fw_version_sasaran,
        s.slot_aktif,
        s.slot_sasaran,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uji_pembatas_laju_dan_muatan_p3() {
        let mut pl = PembatasLaju::baru(100);
        assert!(pl.boleh_terbit(0));
        assert!(!pl.boleh_terbit(50));
        assert!(pl.boleh_terbit(100));

        let mut p = PenghitungPesan::baru("g01-b01");
        let j = susun_muatan_inferensi_p3(
            &mut p,
            "2026-12-11T10:30:00Z",
            true,
            1500,
            ModeOperasi::Replay,
            "CO",
            125.5,
            3.25,
            420,
            "D3:ethylene_CO:j0001",
        );
        assert!(j.contains("\"tugas\":\"regresi\""));
        assert!(j.contains("\"label\":null"));
        assert!(j.contains("\"synthetic\":false"));

        let raw = susun_muatan_raw(
            &mut p,
            "2026-12-11T10:30:01Z",
            true,
            1600,
            ModeOperasi::Live,
            &[1000; 16],
            &[40.0; 16],
        );
        assert!(raw.contains("\"mode\":\"live\""));
        assert!(raw.contains("\"nilai_satuan\":\"LSB\""));

        let st = susun_muatan_state_online(
            &mut p,
            "2026-12-11T10:30:02Z",
            true,
            1700,
            ModeOperasi::Live,
            "online",
            "boot",
            "A",
        );
        assert!(st.contains("\"status\":\"online\""));

        let ota_p = OtaStatusPayload {
            campaign_id: "ota-01".to_string(),
            state: crate::ota::OtaState::Downloading,
            state_sebelumnya: crate::ota::OtaState::Offered,
            alasan: None,
            chunk_diterima: 1,
            chunk_total: 4,
            fw_version_berjalan: "0.1.0".to_string(),
            fw_version_sasaran: "0.2.0".to_string(),
            slot_aktif: "A".to_string(),
            slot_sasaran: "B".to_string(),
        };
        let ota_j = susun_muatan_ota_status(&mut p, "2026-12-11T10:30:03Z", true, 1800, &ota_p);
        assert!(ota_j.contains("\"state\":\"DOWNLOADING\""));
    }
}
