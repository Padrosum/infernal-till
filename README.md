# Infernal Till

Cehennemde tezgâh arkasında dükkâncılık. PS2 görünümlü, birinci şahıs bir
dükkân oyunu: iblisler gelir, istediklerini söyler; rafa uzanır, ürünü alır,
uzatırsın. Gün sonunda yönetimin kotası bekler.

Rust + Bevy 0.20. Linux ve Windows.

![Oyun içi](docs/ekran.png)

## Oynanış (Faz 0)

- **Fare**: bak (tıklayınca fare kilitlenir, `Esc` bırakır)
- **WASD**: kulübe içinde yürü (tezgâhı geçemezsin)
- **Sol tık**: nişangâhtaki ürünü al / elindekini müşteriye ver
- **Sağ tık**: elindekini rafa geri koy
- **Enter**: gün sonu raporundan sonraki güne geç

Ürünler: Ruh Kavanozu (50), Lav İksiri (20), Lanetli Kafatası (100).
Müşteriler: Kızıl İblis (acelesi var), Çok Gözlü (konuşamaz, işaret eder),
Kukuletalı (az konuşur). Hızlı servis %20 bahşiş getirir; yanlış ürün sabrı
keser.

## Çalıştırma

```bash
cargo run
```

Ortam değişkenleri:

| Değişken | Anlamı |
|---|---|
| `INFERNAL_LANG=en` | İngilizce arayüz (varsayılan Türkçe) |
| `INFERNAL_SHOT=dosya.png` | Kendi kendine oynar, 7. saniyede ekran görüntüsü alır, kapanır |
| `INFERNAL_RES=480x360` | PS2 tuval çözünürlüğünü zorlar |
| `INFERNAL_FPS=1` | Beş saniyede bir kare hızı |
| `INFERNAL_NOFX=1` | PS2 son işlemini kapatır |
| `INFERNAL_NOVSYNC=1` | Dikey eşitlemeyi kapatır |
| `INFERNAL_MUTE=1` | Sesi kapatır |

## Varlıklar

Modeller elle tutulan `.blend` dosyası olmadan, Blender 5 başsız çalışarak
üretilir; çıktı `assets/models/` altındadır:

```bash
./build-assets.sh
```

- `blender/shop.py`: kulübe, tabela, kasa, mağara, eller, ürünler
- `blender/customers.py`: kızıl iblis, çok gözlü, kukuletalı
- `blender/ps2.py`, `blender/lib.py`, `blender/rigkit.py`: Necrom'dan gelen
  PS2 doku ve az poligon yardımcıları

Sesler de üretilir, örnek dosya yoktur: `python3 tools/sfx.py` →
`assets/sfx/` (lav ambiyansı, tahta adım, cam, kasa zili, müşteri sesleri,
gong, saat tıkırtısı).

PS2 görüntü hattı (`src/ps2.rs`, `assets/shaders/ps2.wesl`) Necrom'dan
alındı: sahne ≈400 satırlık tuvale çizilir, 15 bit renk, Bayer dither, tane ve
vinyetle pencereye keskin büyütülür.

## Yol haritası

- **Faz 0 · İskelet** ✅ tezgâh, FPS bakış, PS2 hattı, al-ver, 3 müşteri, gün/kota
- **Faz 1 · Çekirdek döngü**: kota cezası kararı, pazarlık düğmesi, 10 dakikalık eğlence testi
- **Faz 2 · Derinlik**: sahte ruh muayenesi, hırsız imp, gece stok ve toptancı
- **Faz 3 · Atmosfer**: ses, müşteri animasyonları, daha fazla diyalog
- **Faz 4 · İçerik**: 10–15 günlük kampanya, olaylar, son
- **Faz 5 · Yayın**: ayarlar, kayıt, gamepad, itch.io demosu

Fontlar: Noto (SIL OFL, `assets/fonts/OFL.txt`).
