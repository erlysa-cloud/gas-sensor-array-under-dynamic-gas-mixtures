//! Modul jaringan (Wi-Fi, MQTT, TLS, SNTP) untuk Jalur B (ESP-IDF).
//! Kredensial disuntikkan saat build dari variabel lingkungan; TIDAK ADA rahasia di sumber kode.

pub struct KonfigJaringan {
    pub wifi_ssid: &'static str,
    pub wifi_pass: &'static str,
    pub mqtt_uri: &'static str,
    pub tenant: &'static str,
    pub device_id: &'static str,
}

impl KonfigJaringan {
    /// Membaca konfigurasi dari variabel lingkungan waktu kompilasi (atau fallback placeholder non-rahasia).
    pub fn dari_env_kompilasi() -> Self {
        Self {
            wifi_ssid: option_env!("WIFI_SSID").unwrap_or("UNCONFIGURED_SSID"),
            wifi_pass: option_env!("WIFI_PASSWORD").unwrap_or(""),
            mqtt_uri: option_env!("MQTT_BROKER_URI").unwrap_or("mqtt://localhost:1883"),
            tenant: option_env!("IOT5_TENANT").unwrap_or("g01"),
            device_id: option_env!("IOT5_DEVICE_ID").unwrap_or("g01-b01"),
        }
    }

    pub fn awalan_topik(&self) -> String {
        format!("iot5/{}/{}", self.tenant, self.device_id)
    }
}

#[cfg(feature = "espidf")]
pub mod esp_transport {
    // Rujukan API ESP-IDF (esp-idf-svc):
    // Pada papan fisik ESP32-S3, inisialisasi EspWifi, EspSntp, dan EspMqttClient
    // menggunakan kredensial dari KonfigJaringan serta mendaftarkan Last Will Testament (LWT)
    // pada `iot5/{tenant}/{device_id}/state/online` dengan QoS 1 retained.
}
