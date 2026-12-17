# Infernal Till arayüz tasarım dili: "Kömür defteri"

Bu belge arayüzdeki her kararın gerekçesidir. Yeni bir ekran ya da öğe eklemeden
önce buraya bakılır; buradan sapan karar önce burada yazılır.

Dayandığı iki kaynak (ikisi de MIT, GPL-3.0-or-later ile uyumlu; metinleri
kopyalanmadı, yalnız kuralları uygulandı):

- **Anti-slop süzgeci:** [miqdadbadjuber/anti-slop](https://github.com/miqdadbadjuber/anti-slop)
  `antislop.md` (R-01..R-40, amaç testi, üç ayar düğmesi, teslim kapısı).
- **Oyun arayüzü kalıpları:** [hegemonart/get-design-done](https://github.com/hegemonart/get-design-done)
  `reference/domains/gaming-patterns.md` (diegetic / spatial / meta / non-diegetic
  ayrımı, Fagerholt ve Lorentzon "Beyond the HUD" 2009; hareket ve renk erişilebilirliği).

## Okuma

> Bunu şöyle okuyorum: PS2 dönemi, kara mizahlı, birinci şahıs dükkân oyununun
> HUD'u; oyuncu tek kişi, klavye ve fare; dil "cehennem esnafının kömür defteri";
> ayar **ENERGY 2 / RHYTHM 2 / MOTION 1**.

- **ENERGY 2:** Oyunun kendisi gürültülü (lav, iblisler, PS2 dither). Arayüz sahneyle
  yarışmaz, dükkânın eşyası gibi durur.
- **RHYTHM 2:** Köşelerde tutarlı levhalar; tek kırılma, alttaki konuşma fişi
  (parşömen, portreli). Rapor ve toptancı sayfası ikinci kırılma.
- **MOTION 1:** Arayüz kendiliğinden hareket etmez. Değişen sayı bir an parlamaz,
  zıplamaz; yalnız durum değişir. Kafa sallanması ve ekran efektleri oyun
  dünyasına aittir, arayüze değil.

## Malzemeler: her yüzey dükkânın bir eşyası

Oyun arayüzü taksonomisine göre öğelerin çoğu **non-diegetic**, çünkü nişan ve
sayaç her açıdan okunmalı. Ama görünüşleri dünyadan gelir (diegetic kökenli
malzeme), böylece "logo değişse de bu arayüz bu oyunun" olur:

| Yüzey | Malzeme | Neden |
|---|---|---|
| Köşe sayaçları (gün, kota, ruh, kapanış) | Kömürleşmiş tahta levha, köşelerde demir perçin | Tezgâh ve kulübe aynı tahtadan; sayaçlar dükkâna çakılmış gibi |
| Konuşma | Yanık kenarlı parşömen fiş, solda demir çerçeveli müşteri portresi | Müşteri sipariş fişi bırakır; portre kimin konuştuğunu adı okumadan söyler |
| Sabır göstergesi | Fitil: koyu ip, ucunda akkor | Sabır yanıp biten bir şeydir; azaldıkça kana döner ve yanına kum saati çıkar (renk tek kanal olmasın) |
| Gün sonu raporu | Büyük parşömen defter sayfası | Hesap defteri |
| Gece toptancısı | Başlık ve kasa, altı derzsiz kömür tahta kart (3×2): tuş numarası, stok, büyük ürün simgesi, ad, akkor birim fiyat | Mammon'un tezgâhı; satın alma bir bakışta okunur, metin yığını değil. Parası yetmeyen kart soluk, biten stok kan renginde, fare odağı kemik çerçeve |
| Tuş ipuçları | Kemik renkli tuş başlığı + kısa fiil | Ne yapılacağını söyler, süslemez |

## Renk

Dört renk, ikisi vurgu. Vurgular yalnız anlamlarına ayrılmıştır:

| Ad | Değer | Kullanım |
|---|---|---|
| Kömür | `#1d120d` | Levha ve panel zemini |
| Kemik | `#ecdcbc` | Koyu zemin üstündeki bütün yazı |
| Mürekkep | `#2a1710` | Parşömen üstündeki yazı |
| **Akkor** | `#f4a83a` | Yalnız para: ruh sayısı, fiyat, satış. Başka hiçbir şey turuncu değil |
| **Kan** | `#821610` (parşömende) / `#ff5a3c` (kömürde) | Yalnız tehdit: ihtar, son 20 saniye, azalan sabır, hırsız, konuşan müşterinin adı |

- Kontrast (R-25, `tools/ui_lint.py` dokuların ortalama tonuna göre ölçer): kemik/kömür
  12.5:1, akkor/kömür 8.5:1, kan/kömür 5.5:1, mürekkep/parşömen 8.3:1, kan/parşömen
  4.9:1, mürekkep/tuş 12.6:1. Hepsi AA üstü.
- Gradyan yok; ışıma yok (R-01, R-13). Yazı gölgesi yalnız levhasız yazıda (nişan
  etiketi, duyuru, tuş fiilleri), sahnenin üstünde okunsun diye.
- Gün sonu sayfasında tek odak: ilk satır kan renginde oyma serif başlık, gövde sans.

## Yazı

- **Noto Serif Display Black:** sayılar ve başlıklar. Neden: oyundaki fiyat
  tabelası oyma serif; sayaçlar aynı ustanın elinden çıkmış gibi durmalı.
- **Noto Sans Bold / Regular:** konuşma ve ipuçları. Neden: Türkçe karakterleri
  (ğ, ş, İ) eksiksiz, küçük boyda okunaklı.
- Büyük harf yalnız yerinde: levha etiketi ("GÜN"), müşteri adı. Aşırı harf
  aralığı yok (R-06). Uzun tire yok (R-02); ayraç "·".

## Simgeler

Hiçbir simge hazır bir kütüphaneden değil; hepsi oyunun kendi nesnelerinin Blender
çekimi, PS2 dither'ı ile (`blender/ui.py` → `tools/ui.py` → `assets/ui/`). R-04: her
simgenin içerikle bağı:

| Simge | Nesne | Bağ |
|---|---|---|
| Ruh | Ruh kavanozu alevi | Para birimi ruh; kavanoz dükkânın ilk ürünü |
| Gün | Erimiş mum | Cehennemde güneş yok; gün mumla sayılır |
| Kota | Mühürlü defter | Yönetimin istediği; haraç defteri |
| Kapanış | Lavlı kum saati | Kalan süre |
| İhtar | Çatlak kafatası (3 yuva) | Üçüncüsünde kovulma; sayı yerine dolan yuvalar |
| Elinde | Ürünün kendisi | Ne tuttuğunu yazıdan önce gösterir |
| Portreler | 7 müşterinin yüz çekimi | Konuşanı adı okumadan tanıt |

Simge her zaman yazıyla birlikte; yalnız simge, yalnız renk yok.

## Menüler ve hikâye

- **Giriş:** dükkân sahnesi arkada yaşamaya devam eder, üstünde kararmış perde; logo,
  tek cümlelik özet ("Öldün, cehenneme düştün. Cezan: ..."), "Bir tuşa bas". Yanıp
  sönme yok (MOTION 1).
- **Ana menü:** solda logo ve parşömen fiş; seçenek odaktayken kömür levhaya geçer ve
  kemik renge döner (aynı malzemeler, yeni renk yok). Klavye (W/S, oklar, Enter, Esc)
  ve fare eşit; "Devam" yalnız başlamış oyunda görünür, ölü seçenek yok (R-26).
- **Önsöz:** siyah sayfa, tek cümle, oyma serif; son kart damga gibi kan renginde.
  Boşluk ilerletir, Esc geçer.
- **Gün başı konuşması:** müşteri konuşma fişinin aynısı; Mammon, yabancı ve iç ses
  yüzsüzdür, portre gizlenir. Saat ve kapı durur; ipucu yalnız "[Boşluk] Devam".
- Esc oyunu menüyle durdurur; oyun sistemleri yalnız dükkân ekranında çalışır.

## Erişilebilirlik ve oyun kalıpları

- Kritik durum tek kanalda değil: azalan sabır = renk + kum saati simgesi + müşteri
  sesi; hırsız = uyarı yazısı + ses; ihtar = dolan kafatası yuvası + sayı.
- Önemli olay en az iki kanalda: satış = yazı + kasa sesi; sahte yakalama = yazı +
  ses; ürün alma = el modeli + ses.
- Arayüz öğeleri ekran kenarından en az %3 içeride (TV güvenli alan yaklaşık).
- Arayüz 1280×720 için ölçülür, `UiScale` pencere boyutuna göre orantılı büyütür.
- Açık: kafa sallanması için kapatma ayarı, tuş atama ve gamepad (Faz 5).

## Teslim kapısı

Her arayüz değişikliğinden sonra: `INFERNAL_SHOT` çekimleriyle (normal, muayene,
hırsız, toptancı, kovulma) bak; `tools/ui_lint.py` ile uzun tire, yasak renk ve
kontrast denetimi; README'deki çekimleri yenile.
