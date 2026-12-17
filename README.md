<p align="center"><img src="brand/banner.png" alt="Infernal Till"></p>

# Infernal Till

**İndir:** [son sürüm](https://github.com/Padrosum/infernal-till/releases/latest): Linux için AppImage, Windows için kurulum exe'si.

Cehennemde tezgâh arkasında dükkâncılık. PS2 görünümlü, birinci şahıs bir
dükkân oyunu: iblisler gelir, istediklerini söyler; rafa uzanır, ürünü alır,
uzatırsın. Gün sonunda yönetimin kotası bekler.

Rust + Bevy 0.20. Linux ve Windows.

![Oyun içi](docs/ekran.png)

![Müşteriler](docs/musteriler.png)

## Oynanış (Faz 0)

- **Fare**: bak (tıklayınca fare kilitlenir, `Esc` bırakır)
- **WASD**: kulübe içinde yürü (tezgâhı geçemezsin)
- **Sol tık**: nişangâhtaki ürünü al / elindekini müşteriye ver
- **R**: nişangâhtaki müşteriden zam iste (+%25 / +%50 / +%100); kabul ederse
  fazlasını öder, etmezse sabrı yanar, %100'de çekip gidebilir
- **F / E / Q**: müşteri ruh küresiyle öderse küreyi incele / kabul et / sahte diye reddet
- **Sol tık hırsız impe**: kovala
- **1–6, Shift+1–6**: gece toptancısında bir / beş tane stok al
- **Sağ tık**: elindekini rafa geri koy
- **Enter**: gün sonu raporundan sonraki güne geç

Ürünler: tezgâhta Ruh Kavanozu (50), Lav İksiri (20), Lanetli Kafatası (100);
arkadaki duvar rafında (arkanı dön) Kükürt Kibriti (15), Lanet Parşömeni (70),
Şeytan Biberi (35).

Müşteriler: Kızıl İblis (acelesi var), Çok Gözlü (konuşamaz, işaret eder),
Kukuletalı (az konuşur), İmp (en sabırsızı, havada kanat çırpar), Muhasebeci
İblis (form, damga, prosedür), İskelet (sonsuz vakti var), Obur (her şeyi yer).
Her müşteri her ürünü isteyebilir; arka arkaya aynı tip ya da aynı ürün gelmez.
Her tipin istek, teşekkür, yanlış ürün ve kaçış için birkaç rastgele repliği
var. Hızlı servis %20 bahşiş getirir; yanlış ürün sabrı keser.

### Stok, haraç ve sahte ruhlar

Raflar sınırlı: her üründen 5 taneyle açarsın, biten ürün satılamaz. Gün
bitince kasadan kota kadar haraç alınır; kalan ruhla gece Mammon Toptan'dan
etiket fiyatının %40'ına stok alırsın. Ödemelerin bir kısmı ruh küresiyle
gelir: **F** ile yakından bak, **E** kabul, **Q** red. Sahteyi yakalarsan 10 ruh
ödül; gerçeği reddedersen müşteri kırılıp gider; sahteyi kabul edersen gün sonu
sayımında kazançtan düşer. 2. günden itibaren hırsız imp tezgâhtaki yığınlara
dadanır; tıklamazsan iki ürün kapar.

## Çalıştırma

```bash
cargo run
```

Ortam değişkenleri:

| Değişken | Anlamı |
|---|---|
| `INFERNAL_LANG=en` | İngilizce arayüz (varsayılan Türkçe) |
| `INFERNAL_SHOT=dosya.png` | Kendi kendine oynar, 7. saniyede ekran görüntüsü alır, kapanır |
| `INFERNAL_SHOT_KIND=0..6` | Çekimde gelecek müşteri tipi (kızıl, göz, kukuleta, imp, muhasebeci, iskelet, obur) |
| `INFERNAL_SHOT_SCENE=orb\|thief\|wholesale` | Çekimde sahte küre muayenesi, hırsız imp ya da gece toptancısı |
| `INFERNAL_SHOT_FIRED=1` | Çekimde gün hemen biter, kovulma ekranı görünür |
| `INFERNAL_SHOT_YAW=3.14` | Çekimde arkaya, duvar rafına bak |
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

### Arayüz

Arayüzün tasarım dili [`DESIGN.md`](DESIGN.md): "Kömür defteri". Sayaçlar kömür
tahta levhalarda, konuşma portreli parşömen fişte, sabır yanan fitilde, gün
sonu hesabı defter sayfasında. Renkler sınırlı: akkor yalnız parayı, kan yalnız
tehdidi gösterir. Kurallar
[anti-slop](https://github.com/miqdadbadjuber/anti-slop) (MIT) ve
[get-design-done oyun kalıpları](https://github.com/hegemonart/get-design-done)
(MIT) üzerine kurulu. Simgeler ve 7 müşteri portresi oyunun kendi
modellerinden çekilir:

```bash
blender -b -P blender/ui.py   # ham çekimler → renders/ui/
python3 tools/ui.py           # PS2 dither, levha/parşömen dokuları → assets/ui/
python3 tools/ui_lint.py      # uzun tire, palet ve WCAG kontrast denetimi
```

## Yol haritası

- **Faz 0 · İskelet** ✅ tezgâh, FPS bakış, PS2 hattı, al-ver, 3 müşteri, gün/kota
- **Faz 0.5 · Çeşitlilik** ✅ 6 ürün, 7 müşteri tipi, rastgele replikler, arka raf
- **Faz 1 · Çekirdek döngü** 🔨 kota kaçınca ihtar, 3. ihtarda kovulma ✅; R ile zam/pazarlık
  (müşteri tipine göre kabul, ret, çekip gitme) ✅; 10 dakikalık eğlence testi ve denge ayarı
- **Faz 2 · Derinlik** ✅ sınırlı stok, gün sonu haracı, gece toptancısı (Mammon Toptan);
  ödemelerin %40'ı ruh küresiyle, sahtesinin kusuru muayenede görülür (yeşil ışık, çatlak,
  "LİMBO" damgası, titreme); 2. günden itibaren hırsız imp
- **Faz 3 · Atmosfer**: ses, müşteri animasyonları, daha fazla diyalog
- **Faz 4 · İçerik**: 10–15 günlük kampanya, olaylar, son
- **Faz 5 · Yayın**: ayarlar, kayıt, gamepad, itch.io demosu

Fontlar: Noto (SIL OFL, `assets/fonts/OFL.txt`).

## Paketleme

- `./packaging/appimage.sh`: `dist/InfernalTill-<sürüm>-x86_64.AppImage`
- Windows: `cargo build --profile dist`, sonra `iscc /DAppVersion=<sürüm> packaging\installer.iss`
  (Inno Setup 6): `dist/InfernalTill-<sürüm>-windows-x64-setup.exe`
- `v*` etiketi itilince `.github/workflows/release.yml` ikisini de üretir ve GitHub Release'e ekler.
- Logo, banner ve simgeler: `blender -b -P blender/brand.py && python3 tools/brand.py`
  (`brand/`, `packaging/*.ico`, `packaging/wizard*.bmp`).

## Lisans

GPL-3.0-or-later (PS2 hattı ve Blender yardımcıları Necrom'dan). Bkz. `LICENSE`.
