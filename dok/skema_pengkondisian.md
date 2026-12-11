# Skema Pengkondisian Sinyal & Koneksi Perangkat Keras (Mode Live)

> **Status:** `[PERLU VERIFIKASI]` — sesuaikan nilai resistor beban ($R_L$), alamat I2C, dan pin GPIO dengan rangkaian fisik kelompok Anda, lalu ekspor ke `dok/skema_pengkondisian.pdf`.

## 1. Blok Rangkaian (Mode Live — ESP32-S3 + ADS1115 + Larik Sensor MOX)
```text
  +5V Catu Pemanas (Heater) --------+
                                    |
                          [ Sensor Gas MOX (Rs) ]
                                    |
                                    +-----> Kanal A0..A3 ADS1115 (0..3.3V)
                                    |
                               [ R_L (beban) ]
                                    |
  GND ------------------------------+
```

## 2. Pemetaan Pin & Bus I2C (Rencana Awal)
| Komponen | Pin ESP32-S3 | Keterangan |
|---|---|---|
| ADS1115 SDA | `[ISI GPIO SDA, mis. GPIO8]` | Pull-up 4,7 kΩ ke 3,3 V |
| ADS1115 SCL | `[ISI GPIO SCL, mis. GPIO9]` | Pull-up 4,7 kΩ ke 3,3 V |
| ADS1115 ADDR | `0x48` (`GND`), `0x49` (`VDD`), `0x4A` (`SDA`), `0x4B` (`SCL`) | Hingga 4 modul ADS1115 = 16 kanal |
| Laju cuplik ADC | `[ISI, mis. 100 SPS / mode kontinu]` | Diverifikasi dari lembar data ADS1115 |

## 3. Batas Tegangan Masukan ADC
Pastikan pembagi tegangan $V_{\text{out}} = V_c \cdot \frac{R_L}{R_s + R_L}$ **tidak pernah melampaui $V_{DD} + 0{,}3\text{ V}$** (3,6 V untuk catu 3,3 V) agar kanal ADS1115 tidak rusak saat konsentrasi gas tinggi ($R_s$ turun drastis).
