//! Dükkânın saf kuralları: ürünler, müşteri tipleri, gün ve kota.
//! Bevy'ye bağlı değil; birim testleri burada koşar.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Product {
    SoulJar,
    LavaPotion,
    CursedSkull,
    /// Arka raf
    BrimstoneMatches,
    CurseScroll,
    DevilPepper,
}

impl Product {
    pub const ALL: [Product; 6] = [
        Product::SoulJar,
        Product::LavaPotion,
        Product::CursedSkull,
        Product::BrimstoneMatches,
        Product::CurseScroll,
        Product::DevilPepper,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }

    /// Etiket fiyatı (ruh).
    /// Toptancının gece fiyatı: etiketin %40'ı.
    pub fn wholesale(self) -> u32 {
        (self.price() * 2).div_ceil(5)
    }

    pub fn price(self) -> u32 {
        match self {
            Product::SoulJar => 50,
            Product::LavaPotion => 20,
            Product::CursedSkull => 100,
            Product::BrimstoneMatches => 15,
            Product::CurseScroll => 70,
            Product::DevilPepper => 35,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CustomerKind {
    /// Asker iblis: acelesi var, sabrı kısa.
    RedDemon,
    /// Konuşamaz, işaret eder; sabırlı.
    EyeBeast,
    /// Kukuletalı; az konuşur.
    Hooded,
    /// Küçük, hiperaktif, kanatlarıyla havada durur; en sabırsızı.
    Imp,
    /// Takım elbiseli muhasebeci iblis: form, damga, prosedür.
    Accountant,
    /// Lanetli iskelet: sonsuz vakti var.
    Skeleton,
    /// Obur: her şeyi yer.
    Glutton,
}

impl CustomerKind {
    pub const ALL: [CustomerKind; 7] = [
        CustomerKind::RedDemon,
        CustomerKind::EyeBeast,
        CustomerKind::Hooded,
        CustomerKind::Imp,
        CustomerKind::Accountant,
        CustomerKind::Skeleton,
        CustomerKind::Glutton,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }

    /// Tezgâhta bekleme süresi (sn).
    pub fn patience(self) -> f32 {
        match self {
            CustomerKind::RedDemon => 16.0,
            CustomerKind::EyeBeast => 28.0,
            CustomerKind::Hooded => 24.0,
            CustomerKind::Imp => 12.0,
            CustomerKind::Accountant => 26.0,
            CustomerKind::Skeleton => 34.0,
            CustomerKind::Glutton => 20.0,
        }
    }

    /// Pazarlığa yatkınlık: %25 zammı kabul etme olasılığı. Her %25 basamakta
    /// olasılık bu değerle bir kez daha çarpılır (%50 → t², %100 → t⁴).
    pub fn haggle_tolerance(self) -> f32 {
        match self {
            CustomerKind::RedDemon => 0.6,
            CustomerKind::EyeBeast => 0.7, // itiraz edecek dili yok
            CustomerKind::Hooded => 0.5,
            CustomerKind::Imp => 0.15, // harçlığı sayılı
            CustomerKind::Accountant => 0.85, // "bütçede var"
            CustomerKind::Skeleton => 0.4, // parası yok, vakti var
            CustomerKind::Glutton => 0.8, // açlık pazarlık bilmez
        }
    }

    /// Ruh küresiyle ödediğinde sahte çıkma olasılığı (1. gün).
    fn shadiness(self) -> f32 {
        match self {
            CustomerKind::Hooded => 0.55,
            CustomerKind::Imp => 0.5,
            CustomerKind::RedDemon => 0.35,
            CustomerKind::Glutton | CustomerKind::Skeleton => 0.3,
            CustomerKind::EyeBeast => 0.25,
            CustomerKind::Accountant => 0.1, // her şeyin makbuzu var
        }
    }

    /// Bu tipin sevdiği ürün: diğerlerinden biraz daha sık ister ama her şeyi
    /// isteyebilir.
    fn favorite(self) -> Product {
        match self {
            CustomerKind::RedDemon => Product::SoulJar,
            CustomerKind::EyeBeast => Product::CursedSkull,
            CustomerKind::Hooded => Product::CurseScroll,
            CustomerKind::Imp => Product::BrimstoneMatches,
            CustomerKind::Accountant => Product::CurseScroll,
            CustomerKind::Skeleton => Product::LavaPotion,
            CustomerKind::Glutton => Product::DevilPepper,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub kind: CustomerKind,
    pub wants: Product,
    /// Çoklu siparişte ikinci ürün (3. günden itibaren).
    pub extra: Option<Product>,
    pub patience: f32,
}

impl Order {
    pub fn single(kind: CustomerKind, wants: Product, patience: f32) -> Self {
        Order { kind, wants, extra: None, patience }
    }

    /// Etiket fiyatlarının toplamı.
    pub fn price(&self) -> u32 {
        self.wants.price() + self.extra.map_or(0, Product::price)
    }

    /// Bu ürün siparişte henüz verilmemiş bir kalem mi. `given`: önceden
    /// verilen kalem (çoklu siparişte ilk teslim).
    pub fn accepts(&self, p: Product, given: Option<Product>) -> bool {
        match (self.extra, given) {
            (None, _) => p == self.wants,
            (Some(x), None) => p == self.wants || p == x,
            (Some(x), Some(g)) => p == if g == self.wants { x } else { self.wants },
        }
    }

    /// Henüz verilmemiş (ya da tek) kalem.
    pub fn remaining(&self, given: Option<Product>) -> Product {
        match (self.extra, given) {
            (Some(x), Some(g)) if g == self.wants => x,
            _ => self.wants,
        }
    }

    pub fn items(&self) -> u32 {
        1 + u32::from(self.extra.is_some())
    }
}

/// Dükkân yükseltmeleri: gece toptancısından bir kez alınır, kalıcıdır.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Upgrade {
    /// Muayenede sahte kürenin kusuru yazıyla görünür.
    Magnifier,
    /// Kapı zili: hırsız imp tezgâhta daha uzun oyalanır.
    Bell,
    /// Sabır tütsüsü: müşterilerin sabrı artar.
    Incense,
    /// Kapı feneri: müşteriler daha sık gelir.
    Lantern,
}

impl Upgrade {
    pub const ALL: [Upgrade; 4] = [Upgrade::Magnifier, Upgrade::Bell, Upgrade::Incense, Upgrade::Lantern];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|u| *u == self).unwrap_or(0)
    }

    pub fn cost(self) -> u32 {
        match self {
            Upgrade::Magnifier => UPGRADE_COST[0],
            Upgrade::Bell => UPGRADE_COST[1],
            Upgrade::Incense => UPGRADE_COST[2],
            Upgrade::Lantern => UPGRADE_COST[3],
        }
    }
}

/// Yükseltme fiyatları (`Upgrade::ALL` sırası).
pub const UPGRADE_COST: [u32; 4] = [120, 90, 180, 220];
/// Tütsünün sabır çarpanı.
pub const INCENSE_PATIENCE: f32 = 1.25;
/// Fenerle müşteri arası bekleme çarpanı.
pub const LANTERN_GAP: f32 = 0.55;
/// Hırsızın tezgâhta oyalanması: zilsiz ve zilli.
pub const THIEF_GRAB: [f32; 2] = [4.0, 7.0];
/// Çoklu sipariş olasılığı (3. günden itibaren; obur iki katı ister).
pub const MULTI_CHANCE: f32 = 0.18;
/// Yabancı'nın gözünde dürüst kalmanın sınırı (son ziyaretinden beri).
pub const HONEST_MARKUPS: u32 = 6;
pub const HONEST_FAKES: u32 = 3;

/// Yabancı'nın geldiği sabahlar: hikâyenin ertesi günü ve sonra her 8 günde bir.
pub fn stranger_day(day: u32) -> bool {
    day > STORY_DAYS && (day - 1).is_multiple_of(STORY_DAYS)
}

/// Kuyrukta beklerken sabır bu hızla azalır.
pub const QUEUE_PATIENCE_RATE: f32 = 0.5;

/// Bir satışın sonucu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sale {
    pub price: u32,
    pub tip: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayReport {
    pub day: u32,
    pub earned: u32,
    pub quota: u32,
    pub served: u32,
    pub lost: u32,
    /// Bu günle birlikte toplam ihtar.
    pub strikes: u32,
    /// Gün sonu sayımında çıkan sahte ruhlar (kazançtan düşüldü).
    pub counterfeit: u32,
    /// Yönetime ödenen haraç (kotanın `TRIBUTE_PCT` yüzdesi, kasada ne varsa).
    pub tribute: u32,
    /// Hırsız impin kaptığı ürün sayısı.
    pub stolen: u32,
    /// Yakalanan sahteler için ödül.
    pub bounty: u32,
}

impl DayReport {
    pub fn met(&self) -> bool {
        self.earned >= self.quota
    }

    pub fn fired(&self) -> bool {
        self.strikes >= MAX_STRIKES
    }
}

/// Sorulabilecek zamlar (%). R tuşu bunlar arasında döner.
pub const MARKUPS: [u32; 4] = [0, 25, 50, 100];

/// Bu kadar kota kaçıran dükkâncı kovulur.
pub const MAX_STRIKES: u32 = 3;

/// Zamlı fiyat.
pub fn marked_up(price: u32, markup: u32) -> u32 {
    price * (100 + markup) / 100
}

/// Zamlı teklifin sonucu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haggle {
    /// Ödedi (zamsız teklifte bahşiş de olabilir).
    Accept(Sale),
    /// Reddetti, bekliyor ama sabrı azaldı.
    Refuse,
    /// Hakarete uğradı, çekip gitti.
    StormOff,
}

/// Sahte ruh küresinin ele veren kusuru; muayenede görülür.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    /// Yeşilimsi, bayat ışık.
    Color,
    /// Çatlak kabuk.
    Crack,
    /// "LİMBO" damgası.
    Stamp,
    /// Işığı titriyor.
    Flicker,
}

impl Flaw {
    pub const ALL: [Flaw; 4] = [Flaw::Color, Flaw::Crack, Flaw::Stamp, Flaw::Flicker];
}

/// Müşteri nasıl ödedi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payment {
    /// Sayılı ruh: doğrudan kasaya.
    Coins,
    /// Tezgâha bir ruh küresi bırakır; muayene edilip kabul ya da red.
    Orb { fake: Option<Flaw> },
}

/// Ödemelerin bu kadarı küreyle gelir.
pub const ORB_CHANCE: f32 = 0.4;
/// Sahte yakalayınca yönetimin ödülü.
pub const BOUNTY: u32 = 10;
/// İlk gün raftaki her üründen.
pub const START_STOCK: u32 = 5;
/// Hırsız imp bir seferde en çok bu kadar kapar.
pub const THEFT: u32 = 2;

/// Kızıl Ay olasılığı (3. günden itibaren, her sabah).
pub const BLOOD_MOON_CHANCE: f32 = 0.25;
/// Kızıl Ay'da sabır çarpanı.
pub const BLOOD_MOON_PATIENCE: f32 = 0.75;
/// Kızıl Ay'da zam toleransına eklenen.
pub const BLOOD_MOON_HAGGLE: f32 = 0.2;
/// Kızıl Ay'da sahte ruh olasılığına eklenen.
pub const BLOOD_MOON_FAKES: f32 = 0.1;

/// Gün uzunluğu (sn).
pub const DAY_LENGTH: f32 = 150.0;

/// Hikâye günleri (1–8) yumuşak artar, sonrası sertleşir.
pub fn quota_for(day: u32) -> u32 {
    let d = day.saturating_sub(1);
    let late = day.saturating_sub(STORY_DAYS);
    QUOTA_BASE + QUOTA_STEP * d + QUOTA_LATE * late
}

/// İlk günün kotası.
pub const QUOTA_BASE: u32 = 260;
/// Her gün kotaya eklenen.
pub const QUOTA_STEP: u32 = 85;
/// Hikâye bittikten sonra her gün ayrıca eklenen.
pub const QUOTA_LATE: u32 = 80;
/// Hikâyenin gün başı konuşmaları bu güne kadar.
pub const STORY_DAYS: u32 = 8;
/// Yönetimin haracı: kotanın yüzdesi (kasada ne varsa).
pub const TRIBUTE_PCT: u32 = 50;

#[derive(Clone, Debug)]
pub struct Shop {
    pub day: u32,
    pub wallet: u32,
    pub earned: u32,
    pub served: u32,
    pub lost: u32,
    pub time_left: f32,
    /// Kota tutmayan günler; `MAX_STRIKES`'ta kovulursun.
    pub strikes: u32,
    /// Raftaki stok, `Product::ALL` sırasıyla.
    pub stock: [u32; 6],
    /// Bugün kabul edilen sahte ruhların değeri (gün sonu sayımında düşülür).
    pub counterfeit: u32,
    pub stolen: u32,
    pub bounty: u32,
    /// Kızıl Ay günü: müşteriler telaşlı (sabır az), zamma kolay razı, sahte ruh bol.
    pub blood_moon: bool,
    /// Alınan yükseltmeler (`Upgrade::ALL` sırası).
    pub upgrades: [bool; 4],
    /// Yabancı'nın son ziyaretinden beri zamlı satışlar ("kimseyi kandırma").
    pub markups_sold: u32,
    /// Aynı sürede kabul edilen sahte ruhlar ("kimseye kanma").
    pub fakes_taken: u32,
    rng: u64,
    last: Option<(CustomerKind, Product)>,
}

impl Shop {
    pub fn new(seed: u64) -> Self {
        Self {
            day: 1,
            wallet: 0,
            earned: 0,
            served: 0,
            lost: 0,
            time_left: DAY_LENGTH,
            strikes: 0,
            stock: [START_STOCK; 6],
            counterfeit: 0,
            stolen: 0,
            bounty: 0,
            blood_moon: false,
            upgrades: [false; 4],
            markups_sold: 0,
            fakes_taken: 0,
            rng: splitmix(seed) | 1,
            last: None,
        }
    }

    pub fn quota(&self) -> u32 {
        quota_for(self.day)
    }

    fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn pick(&mut self, weights: &[u32]) -> usize {
        let total: u32 = weights.iter().sum();
        let mut roll = (self.next() % total as u64) as u32;
        for (i, w) in weights.iter().enumerate() {
            if roll < *w {
                return i;
            }
            roll -= w;
        }
        weights.len() - 1
    }

    /// Rastgele müşteri ve istek. Arka arkaya aynı tip ya da aynı ürün gelmez.
    pub fn next_order(&mut self) -> Order {
        let (last_kind, last_product) = self.last.map_or((None, None), |(k, p)| (Some(k), Some(p)));
        let kinds: Vec<u32> = CustomerKind::ALL.iter().map(|k| if Some(*k) == last_kind { 0 } else { 1 }).collect();
        let kind = CustomerKind::ALL[self.pick(&kinds)];
        let fav = kind.favorite();
        let weights: Vec<u32> = Product::ALL
            .iter()
            .map(|p| if Some(*p) == last_product { 0 } else if *p == fav { 4 } else { 3 })
            .collect();
        let wants = Product::ALL[self.pick(&weights)];
        self.last = Some((kind, wants));
        let mut patience = kind.patience();
        if self.blood_moon {
            patience *= BLOOD_MOON_PATIENCE;
        }
        if self.has(Upgrade::Incense) {
            patience *= INCENSE_PATIENCE;
        }
        let chance = if kind == CustomerKind::Glutton { MULTI_CHANCE * 2.0 } else { MULTI_CHANCE };
        let extra = (self.day >= 3 && self.unit() < chance).then(|| {
            let w: Vec<u32> = Product::ALL.iter().map(|p| if *p == wants { 1 } else { 3 }).collect();
            Product::ALL[self.pick(&w)]
        });
        if extra.is_some() {
            // iki ürün: biraz daha bekler
            patience += 6.0;
        }
        Order { kind, wants, extra, patience }
    }

    /// 0..n arası rastgele sayı (replik seçimi gibi işler için).
    pub fn roll(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    /// Bir sonraki müşteriye kadar bekleme (sn), 2–6 arası (fenerle daha kısa).
    pub fn next_gap(&mut self) -> f32 {
        let gap = 2.0 + (self.next() % 400) as f32 / 100.0;
        if self.has(Upgrade::Lantern) { gap * LANTERN_GAP } else { gap }
    }

    /// Yabancı'nın ölçüsü: az zam, az sahte.
    pub fn honest(&self) -> bool {
        self.markups_sold <= HONEST_MARKUPS && self.fakes_taken <= HONEST_FAKES
    }

    /// Yabancı geldi ve baktı: defter yeni dönem için sıfırlanır.
    pub fn reset_deeds(&mut self) {
        self.markups_sold = 0;
        self.fakes_taken = 0;
    }

    pub fn has(&self, u: Upgrade) -> bool {
        self.upgrades[u.index()]
    }

    /// Yükseltme satın al; zaten varsa ya da para yetmezse `false`.
    pub fn buy_upgrade(&mut self, u: Upgrade) -> bool {
        if self.has(u) || self.wallet < u.cost() {
            return false;
        }
        self.wallet -= u.cost();
        self.upgrades[u.index()] = true;
        true
    }

    /// Hırsızın tezgâhta oyalanma süresi.
    pub fn thief_grab(&self) -> f32 {
        THIEF_GRAB[usize::from(self.has(Upgrade::Bell))]
    }

    /// Doğru ürün verildi. Sabrın yarısı dolmadan teslimde %20 bahşiş.
    pub fn sell(&mut self, order: &Order, left: f32) -> Sale {
        let sale = Self::list_sale(order, left);
        self.credit(sale, false);
        sale
    }

    fn list_sale(order: &Order, left: f32) -> Sale {
        let price = order.price();
        let tip = if left > order.patience * 0.5 { price / 5 } else { 0 };
        Sale { price, tip }
    }

    /// Satış kasaya girer. Sahteyse gün sonu sayımında geri düşülür.
    pub fn credit(&mut self, sale: Sale, fake: bool) {
        let total = sale.price + sale.tip;
        self.wallet += total;
        self.earned += total;
        self.served += 1;
        if fake {
            self.counterfeit += total;
            self.fakes_taken += 1;
        }
    }

    /// Ödeme şekli: çoğu sayılı ruh, bazıları küre; küre tipine ve güne göre
    /// sahte olabilir (her gün +%3, en çok %80).
    pub fn payment(&mut self, kind: CustomerKind) -> Payment {
        if self.unit() >= ORB_CHANCE {
            return Payment::Coins;
        }
        let moon = if self.blood_moon { BLOOD_MOON_FAKES } else { 0.0 };
        let chance = (kind.shadiness() + 0.03 * (self.day - 1) as f32 + moon).min(0.8);
        let fake = (self.unit() < chance).then(|| Flaw::ALL[self.roll(Flaw::ALL.len())]);
        Payment::Orb { fake }
    }

    /// Sahteyi yakaladın: ödül kasaya.
    pub fn catch_fake(&mut self) {
        self.wallet += BOUNTY;
        self.earned += BOUNTY;
        self.bounty += BOUNTY;
    }

    /// Raftan bir tane al; stok yoksa `false`.
    pub fn take(&mut self, p: Product) -> bool {
        let s = &mut self.stock[p.index()];
        if *s == 0 {
            return false;
        }
        *s -= 1;
        true
    }

    pub fn put_back(&mut self, p: Product) {
        self.stock[p.index()] += 1;
    }

    /// Toptancıdan `n` tane al; kasada yetmezse `false`.
    pub fn buy(&mut self, p: Product, n: u32) -> bool {
        let cost = p.wholesale() * n;
        if self.wallet < cost {
            return false;
        }
        self.wallet -= cost;
        self.stock[p.index()] += n;
        true
    }

    /// Hırsız imp raftan kapar; kapılan sayıyı döner.
    pub fn steal(&mut self, p: Product) -> u32 {
        let s = &mut self.stock[p.index()];
        let n = (*s).min(THEFT);
        *s -= n;
        self.stolen += n;
        n
    }

    /// Bugün hırsız gelir mi, gelirse kaçıncı saniyede (kalan süre). 2. günden itibaren.
    pub fn thief_at(&mut self) -> Option<f32> {
        let chance = (0.35 + 0.15 * self.day as f32).min(0.95);
        (self.day >= 2 && self.unit() < chance).then(|| 30.0 + self.unit() * (DAY_LENGTH - 60.0))
    }

    /// Doğru ürün, `markup` yüzde zamla teklif edildi. Zamsız teklif hep kabul
    /// edilir; zamlı teklifi müşteri tipine göre kabul eder, reddeder ya da
    /// (%100 zamda) çekip gider.
    ///
    /// Kabulde para henüz kasaya girmez: ödeme şekline göre `credit` çağrılır.
    pub fn offer(&mut self, order: &Order, left: f32, markup: u32) -> Haggle {
        if markup == 0 {
            return Haggle::Accept(Self::list_sale(order, left));
        }
        let steps = (markup / 25) as i32;
        let chance = self.tolerance(order.kind).powi(steps);
        if self.unit() < chance {
            self.markups_sold += 1;
            return Haggle::Accept(Sale { price: marked_up(order.price(), markup), tip: 0 });
        }
        if markup >= 100 && self.unit() < 0.5 {
            self.lose_customer();
            Haggle::StormOff
        } else {
            Haggle::Refuse
        }
    }

    /// Bugün bu tipin %25 zamma razı olma olasılığı (Kızıl Ay'da artar).
    pub fn tolerance(&self, kind: CustomerKind) -> f32 {
        let t = kind.haggle_tolerance();
        if self.blood_moon { (t + BLOOD_MOON_HAGGLE).min(0.95) } else { t }
    }

    /// 0..1 arası rastgele sayı.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn fired(&self) -> bool {
        self.strikes >= MAX_STRIKES
    }

    pub fn lose_customer(&mut self) {
        self.lost += 1;
    }

    /// Saati ilerletir; gün bittiyse rapor döner.
    pub fn tick(&mut self, dt: f32) -> Option<DayReport> {
        if self.time_left <= 0.0 {
            return None;
        }
        self.time_left -= dt;
        (self.time_left <= 0.0).then(|| self.close_day())
    }

    /// Kepenk iner: sahteler sayılır, kota bakılır, haraç ödenir.
    fn close_day(&mut self) -> DayReport {
        self.time_left = 0.0;
        self.earned = self.earned.saturating_sub(self.counterfeit);
        self.wallet = self.wallet.saturating_sub(self.counterfeit);
        if self.earned < self.quota() {
            self.strikes += 1;
        }
        let tribute = self.wallet.min(self.quota() * TRIBUTE_PCT / 100);
        self.wallet -= tribute;
        DayReport { tribute, ..self.report() }
    }

    pub fn report(&self) -> DayReport {
        DayReport {
            day: self.day,
            earned: self.earned,
            quota: self.quota(),
            served: self.served,
            lost: self.lost,
            strikes: self.strikes,
            counterfeit: self.counterfeit,
            tribute: 0,
            stolen: self.stolen,
            bounty: self.bounty,
        }
    }

    pub fn open(&self) -> bool {
        self.time_left > 0.0
    }

    pub fn start_next_day(&mut self) {
        self.day += 1;
        self.counterfeit = 0;
        self.stolen = 0;
        self.bounty = 0;
        self.earned = 0;
        self.served = 0;
        self.lost = 0;
        self.time_left = DAY_LENGTH;
        // Kızıl Ay: 3. günden itibaren, arka arkaya iki gün olmaz
        let was = self.blood_moon;
        self.blood_moon = self.day >= 3 && !was && self.unit() < BLOOD_MOON_CHANCE;
    }
}

/// Kaydın hangi anda alındığı.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavePhase {
    /// Gün başı: dükkân açılmak üzere.
    Morning,
    /// Gün kapandı, haraç ödendi; gece toptancısı açık.
    Night,
}

const SAVE_MAGIC: &str = "infernal-till-kayit 1";

impl Shop {
    /// Kaydı düz metin (anahtar=değer) olarak yazar. Gün ortası kaydedilmez:
    /// yalnız sabah ve gece, sahnede müşteri yokken.
    pub fn to_save(&self, phase: SavePhase) -> String {
        let stock: Vec<String> = self.stock.iter().map(u32::to_string).collect();
        let last = self
            .last
            .map_or("-".to_string(), |(k, p)| format!("{},{}", k.index(), p.index()));
        format!(
            "{SAVE_MAGIC}\nphase={}\nday={}\nwallet={}\nstrikes={}\nstock={}\nmoon={}\nupgrades={}\ndeeds={},{}\nrng={}\nlast={last}\n",
            match phase {
                SavePhase::Morning => "morning",
                SavePhase::Night => "night",
            },
            self.day,
            self.wallet,
            self.strikes,
            stock.join(","),
            u8::from(self.blood_moon),
            self.upgrades.iter().map(|u| if *u { '1' } else { '0' }).collect::<String>(),
            self.markups_sold,
            self.fakes_taken,
            self.rng,
        )
    }

    /// Kaydı okur; bozuk ya da başka sürümün kaydıysa `None`.
    pub fn from_save(text: &str) -> Option<(Shop, SavePhase)> {
        let mut lines = text.lines();
        if lines.next()?.trim() != SAVE_MAGIC {
            return None;
        }
        let mut shop = Shop::new(1);
        let mut phase = None;
        for line in lines {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "phase" => {
                    phase = match value {
                        "morning" => Some(SavePhase::Morning),
                        "night" => Some(SavePhase::Night),
                        _ => return None,
                    }
                }
                "day" => shop.day = value.parse().ok().filter(|d| *d >= 1)?,
                "wallet" => shop.wallet = value.parse().ok()?,
                "strikes" => shop.strikes = value.parse().ok().filter(|s| *s < MAX_STRIKES)?,
                "stock" => {
                    let v: Vec<u32> = value.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
                    shop.stock = v.try_into().ok()?;
                }
                "moon" => shop.blood_moon = value == "1",
                "deeds" => {
                    let (m, f) = value.split_once(',')?;
                    shop.markups_sold = m.parse().ok()?;
                    shop.fakes_taken = f.parse().ok()?;
                }
                "upgrades" => {
                    if value.len() != 4 || !value.chars().all(|c| c == '0' || c == '1') {
                        return None;
                    }
                    for (i, c) in value.chars().enumerate() {
                        shop.upgrades[i] = c == '1';
                    }
                }
                "rng" => shop.rng = value.parse().ok().filter(|r| *r != 0)?,
                "last" if value != "-" => {
                    let (k, p) = value.split_once(',')?;
                    let k = *CustomerKind::ALL.get(k.parse::<usize>().ok()?)?;
                    let p = *Product::ALL.get(p.parse::<usize>().ok()?)?;
                    shop.last = Some((k, p));
                }
                _ => {}
            }
        }
        let phase = phase?;
        if phase == SavePhase::Night {
            // dükkân kapalı: gece toptancısı açılır
            shop.time_left = 0.0;
        }
        Some((shop, phase))
    }
}

/// Tohumu karıştırır: yakın saat değerleri bile farklı diziler versin.
fn splitmix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quota_grows() {
        assert_eq!(quota_for(1), QUOTA_BASE);
        assert_eq!(quota_for(3), QUOTA_BASE + 2 * QUOTA_STEP);
        // hikâyeden sonra her gün daha sert artar
        assert_eq!(quota_for(STORY_DAYS + 1) - quota_for(STORY_DAYS), QUOTA_STEP + QUOTA_LATE);
    }

    #[test]
    fn orders_vary_and_never_repeat() {
        for seed in [1, 7, 1_765_983_000_000_000_000] {
            let mut shop = Shop::new(seed);
            let mut kinds = std::collections::HashSet::new();
            let mut products = std::collections::HashSet::new();
            let mut prev: Option<Order> = None;
            for _ in 0..80 {
                let o = shop.next_order();
                if let Some(p) = prev {
                    assert_ne!(p.kind, o.kind, "aynı tip arka arkaya geldi");
                    assert_ne!(p.wants, o.wants, "aynı ürün arka arkaya istendi");
                }
                kinds.insert(o.kind);
                products.insert(o.wants);
                prev = Some(o);
            }
            assert_eq!(kinds.len(), CustomerKind::ALL.len());
            assert_eq!(products.len(), Product::ALL.len());
        }
    }

    #[test]
    fn every_kind_asks_for_everything() {
        let mut shop = Shop::new(99);
        let mut pairs = std::collections::HashSet::new();
        for _ in 0..4000 {
            let o = shop.next_order();
            pairs.insert((o.kind, o.wants));
        }
        assert_eq!(pairs.len(), CustomerKind::ALL.len() * Product::ALL.len());
    }

    #[test]
    fn fast_service_tips() {
        let mut shop = Shop::new(1);
        let order = Order::single(CustomerKind::RedDemon, Product::SoulJar, 16.0);
        assert_eq!(shop.sell(&order, 15.0), Sale { price: 50, tip: 10 });
        assert_eq!(shop.sell(&order, 2.0), Sale { price: 50, tip: 0 });
        assert_eq!(shop.wallet, 110);
        assert_eq!(shop.served, 2);
    }

    #[test]
    fn day_ends_once_and_strikes_on_miss() {
        let mut shop = Shop::new(3);
        assert!(shop.tick(DAY_LENGTH - 1.0).is_none());
        let report = shop.tick(2.0).expect("gün bitmeli");
        assert!(!report.met());
        assert_eq!(report.strikes, 1);
        assert!(!report.fired());
        assert!(shop.tick(1.0).is_none());
        shop.start_next_day();
        assert_eq!((shop.day, shop.strikes, shop.earned), (2, 1, 0));
        assert!(shop.open());
    }

    #[test]
    fn fired_after_three_missed_quotas() {
        let mut shop = Shop::new(5);
        for day in 1..=3 {
            let r = shop.tick(DAY_LENGTH + 1.0).expect("gün bitmeli");
            assert_eq!(r.strikes, day);
            assert_eq!(r.fired(), day == MAX_STRIKES);
            shop.start_next_day();
        }
        assert!(shop.fired());
    }

    #[test]
    fn met_quota_gives_no_strike() {
        let mut shop = Shop::new(5);
        shop.earned = shop.quota();
        let r = shop.tick(DAY_LENGTH + 1.0).unwrap();
        assert_eq!(r.strikes, 0);
    }

    #[test]
    fn haggling_depends_on_kind_and_markup() {
        let rate = |kind: CustomerKind, markup: u32| {
            let mut shop = Shop::new(11);
            let order = Order::single(kind, Product::CursedSkull, 20.0);
            let mut paid = 0;
            let mut stormed = 0;
            for _ in 0..2000 {
                match shop.offer(&order, 1.0, markup) {
                    Haggle::Accept(sale) => {
                        assert_eq!(sale.price, marked_up(100, markup));
                        paid += 1;
                    }
                    Haggle::StormOff => stormed += 1,
                    Haggle::Refuse => {}
                }
            }
            (paid as f32 / 2000.0, stormed)
        };
        // zamsız hep satılır
        assert_eq!(rate(CustomerKind::Imp, 0).0, 1.0);
        // muhasebeci %25'i çoğunlukla öder, imp nadiren
        assert!(rate(CustomerKind::Accountant, 25).0 > 0.75);
        assert!(rate(CustomerKind::Imp, 25).0 < 0.25);
        // zam büyüdükçe kabul düşer
        assert!(rate(CustomerKind::RedDemon, 100).0 < rate(CustomerKind::RedDemon, 25).0);
        // yalnız %100 zam müşteri kaçırır
        assert_eq!(rate(CustomerKind::RedDemon, 50).1, 0);
        assert!(rate(CustomerKind::RedDemon, 100).1 > 0);
    }

    #[test]
    fn counterfeit_is_deducted_and_tribute_paid() {
        let q = quota_for(1);
        let tribute = q * TRIBUTE_PCT / 100;
        let mut shop = Shop::new(2);
        shop.credit(Sale { price: q + 40, tip: 0 }, false);
        shop.credit(Sale { price: 100, tip: 0 }, true);
        let r = shop.tick(DAY_LENGTH + 1.0).unwrap();
        assert_eq!((r.earned, r.counterfeit), (q + 40, 100));
        assert!(r.met());
        assert_eq!(r.tribute, tribute);
        assert_eq!(shop.wallet, q + 40 - tribute);
        // sahte sayılmasaydı kota tutardı, sayılınca tutmaz
        let mut shop = Shop::new(2);
        shop.credit(Sale { price: q - 50, tip: 0 }, false);
        shop.credit(Sale { price: 100, tip: 0 }, true);
        let r = shop.tick(DAY_LENGTH + 1.0).unwrap();
        assert!(!r.met());
        assert_eq!((r.strikes, r.tribute, shop.wallet), (1, tribute, q - 50 - tribute));
    }

    #[test]
    fn stock_take_buy_and_theft() {
        let mut shop = Shop::new(4);
        let p = Product::CursedSkull;
        for _ in 0..START_STOCK {
            assert!(shop.take(p));
        }
        assert!(!shop.take(p));
        shop.put_back(p);
        assert_eq!(shop.stock[p.index()], 1);
        assert!(!shop.buy(p, 1));
        shop.wallet = 100;
        assert!(shop.buy(p, 2));
        assert_eq!((shop.stock[p.index()], shop.wallet), (3, 20));
        assert_eq!(shop.steal(p), THEFT);
        assert_eq!(shop.steal(p), 1);
        assert_eq!(shop.stolen, 3);
    }

    #[test]
    fn orbs_and_fakes_follow_kind() {
        let fake_rate = |kind: CustomerKind| {
            let mut shop = Shop::new(8);
            let (mut orbs, mut fakes) = (0, 0);
            for _ in 0..4000 {
                if let Payment::Orb { fake } = shop.payment(kind) {
                    orbs += 1;
                    fakes += fake.is_some() as u32;
                }
            }
            (orbs as f32 / 4000.0, fakes as f32 / orbs as f32)
        };
        let (orbs, hooded) = fake_rate(CustomerKind::Hooded);
        assert!((orbs - ORB_CHANCE).abs() < 0.05);
        let (_, accountant) = fake_rate(CustomerKind::Accountant);
        assert!(hooded > 0.45 && accountant < 0.2);
    }

    #[test]
    fn blood_moon_days() {
        let mut moons = 0;
        for seed in 0..400 {
            let mut shop = Shop::new(seed);
            let mut prev = false;
            for _ in 0..20 {
                shop.start_next_day();
                if shop.blood_moon {
                    assert!(shop.day >= 3, "Kızıl Ay erken geldi");
                    assert!(!prev, "arka arkaya Kızıl Ay");
                    moons += 1;
                }
                prev = shop.blood_moon;
            }
        }
        // 3.–21. günlerde kabaca beşte bir
        let rate = moons as f32 / (400.0 * 19.0);
        assert!((0.12..0.28).contains(&rate), "oran {rate}");

        let mut shop = Shop::new(1);
        shop.blood_moon = true;
        let o = shop.next_order();
        assert!((o.patience - o.kind.patience() * BLOOD_MOON_PATIENCE).abs() < 1e-4);
        assert!(shop.tolerance(CustomerKind::Imp) > CustomerKind::Imp.haggle_tolerance());
        assert!(shop.tolerance(CustomerKind::Accountant) <= 0.95);
    }

    #[test]
    fn multi_orders_and_upgrades() {
        let mut shop = Shop::new(12);
        // ilk iki gün tek ürün
        assert!((0..200).all(|_| shop.next_order().extra.is_none()));
        shop.day = 3;
        let multi: Vec<Order> = (0..400).map(|_| shop.next_order()).filter(|o| o.extra.is_some()).collect();
        let rate = multi.len() as f32 / 400.0;
        assert!((0.12..0.35).contains(&rate), "oran {rate}");
        let o = multi[0];
        assert_eq!(o.price(), o.wants.price() + o.extra.unwrap().price());
        assert!(o.accepts(o.wants, None) && o.accepts(o.extra.unwrap(), None));
        assert!(o.accepts(o.extra.unwrap(), Some(o.wants)));
        assert!(!o.accepts(o.wants, Some(o.wants)) || o.wants == o.extra.unwrap());
        // iki kalemin fiyatı birlikte ödenir
        let sale = shop.sell(&o, 0.0);
        assert_eq!(sale.price, o.price());

        // yükseltmeler: bir kez, parayla
        let mut shop = Shop::new(1);
        assert!(!shop.buy_upgrade(Upgrade::Bell));
        shop.wallet = 500;
        assert!(shop.buy_upgrade(Upgrade::Bell));
        assert!(!shop.buy_upgrade(Upgrade::Bell));
        assert_eq!(shop.wallet, 500 - Upgrade::Bell.cost());
        assert_eq!(shop.thief_grab(), THIEF_GRAB[1]);
        let calm = shop.next_order();
        assert!(shop.buy_upgrade(Upgrade::Incense));
        let o = shop.next_order();
        assert!((o.patience / o.kind.patience() - INCENSE_PATIENCE).abs() < 1e-4, "{calm:?} {o:?}");
        let gaps: f32 = (0..100).map(|_| shop.next_gap()).sum();
        assert!(shop.buy_upgrade(Upgrade::Lantern));
        let lit: f32 = (0..100).map(|_| shop.next_gap()).sum();
        assert!(lit < gaps * 0.7);
    }

    #[test]
    fn stranger_counts_deeds() {
        assert!(!stranger_day(STORY_DAYS));
        assert!(stranger_day(STORY_DAYS + 1));
        assert!(stranger_day(2 * STORY_DAYS + 1));
        assert!(!stranger_day(STORY_DAYS + 2));
        let mut shop = Shop::new(3);
        assert!(shop.honest());
        // zamlı satışlar sayılır
        let o = Order::single(CustomerKind::Accountant, Product::SoulJar, 20.0);
        let mut sold = 0;
        while sold <= HONEST_MARKUPS {
            if let Haggle::Accept(_) = shop.offer(&o, 10.0, 25) {
                sold += 1;
            }
        }
        assert!(!shop.honest());
        shop.reset_deeds();
        assert!(shop.honest());
        for _ in 0..=HONEST_FAKES {
            shop.credit(Sale { price: 10, tip: 0 }, true);
        }
        assert!(!shop.honest());
    }

    #[test]
    fn save_round_trip() {
        let mut shop = Shop::new(42);
        for _ in 0..5 {
            shop.next_order();
        }
        shop.day = 4;
        shop.wallet = 123;
        shop.strikes = 2;
        shop.stock = [1, 0, 7, 3, 9, 2];
        shop.blood_moon = true;
        shop.upgrades = [true, false, true, false];
        shop.markups_sold = 4;
        shop.fakes_taken = 2;
        for phase in [SavePhase::Morning, SavePhase::Night] {
            let (mut back, p) = Shop::from_save(&shop.to_save(phase)).expect("kayıt okunmalı");
            assert_eq!(p, phase);
            assert_eq!((back.day, back.wallet, back.strikes, back.stock), (4, 123, 2, shop.stock));
            assert!(back.blood_moon);
            assert_eq!(back.upgrades, [true, false, true, false]);
            assert_eq!((back.markups_sold, back.fakes_taken), (4, 2));
            assert_eq!(back.open(), phase == SavePhase::Morning);
            // aynı zar dizisi: yüklenen oyun kaydedilenle aynı müşterileri getirir
            let mut orig = shop.clone();
            for _ in 0..20 {
                assert_eq!(back.next_order(), orig.next_order());
            }
        }
    }

    #[test]
    fn broken_saves_are_rejected() {
        let good = Shop::new(3).to_save(SavePhase::Morning);
        assert!(Shop::from_save(&good).is_some());
        assert!(Shop::from_save("").is_none());
        assert!(Shop::from_save(&good.replace("kayit 1", "kayit 9")).is_none());
        assert!(Shop::from_save(&good.replace("phase=morning", "phase=noon")).is_none());
        assert!(Shop::from_save(&good.replace("day=1", "day=x")).is_none());
        assert!(Shop::from_save(&good.replace("stock=5,5,5,5,5,5", "stock=5,5")).is_none());
        // kovulmuş dükkâncının kaydı geçersiz
        assert!(Shop::from_save(&good.replace("strikes=0", "strikes=3")).is_none());
    }

    #[test]
    fn thief_only_from_day_two() {
        let mut shop = Shop::new(6);
        assert!((0..50).all(|_| shop.thief_at().is_none()));
        shop.day = 3;
        let at: Vec<f32> = (0..200).filter_map(|_| shop.thief_at()).collect();
        assert!(!at.is_empty());
        assert!(at.iter().all(|t| (30.0..=DAY_LENGTH - 30.0).contains(t)));
    }
}
