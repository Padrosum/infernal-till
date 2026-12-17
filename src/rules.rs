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
    pub patience: f32,
}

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

/// Gün uzunluğu (sn).
pub const DAY_LENGTH: f32 = 150.0;

pub fn quota_for(day: u32) -> u32 {
    200 + 150 * day.saturating_sub(1)
}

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
        Order { kind, wants, patience: kind.patience() }
    }

    /// 0..n arası rastgele sayı (replik seçimi gibi işler için).
    pub fn roll(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    /// Bir sonraki müşteriye kadar bekleme (sn), 2–6 arası.
    pub fn next_gap(&mut self) -> f32 {
        2.0 + (self.next() % 400) as f32 / 100.0
    }

    /// Doğru ürün verildi. Sabrın yarısı dolmadan teslimde %20 bahşiş.
    pub fn sell(&mut self, order: &Order, left: f32) -> Sale {
        let price = order.wants.price();
        let tip = if left > order.patience * 0.5 { price / 5 } else { 0 };
        self.wallet += price + tip;
        self.earned += price + tip;
        self.served += 1;
        Sale { price, tip }
    }

    /// Doğru ürün, `markup` yüzde zamla teklif edildi. Zamsız teklif hep kabul
    /// edilir; zamlı teklifi müşteri tipine göre kabul eder, reddeder ya da
    /// (%100 zamda) çekip gider.
    pub fn offer(&mut self, order: &Order, left: f32, markup: u32) -> Haggle {
        if markup == 0 {
            return Haggle::Accept(self.sell(order, left));
        }
        let steps = (markup / 25) as i32;
        let chance = order.kind.haggle_tolerance().powi(steps);
        if self.unit() < chance {
            let price = marked_up(order.wants.price(), markup);
            self.wallet += price;
            self.earned += price;
            self.served += 1;
            return Haggle::Accept(Sale { price, tip: 0 });
        }
        if markup >= 100 && self.unit() < 0.5 {
            self.lose_customer();
            Haggle::StormOff
        } else {
            Haggle::Refuse
        }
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
        (self.time_left <= 0.0).then(|| {
            self.time_left = 0.0;
            if self.earned < self.quota() {
                self.strikes += 1;
            }
            self.report()
        })
    }

    pub fn report(&self) -> DayReport {
        DayReport {
            day: self.day,
            earned: self.earned,
            quota: self.quota(),
            served: self.served,
            lost: self.lost,
            strikes: self.strikes,
        }
    }

    pub fn open(&self) -> bool {
        self.time_left > 0.0
    }

    pub fn start_next_day(&mut self) {
        self.day += 1;
        self.earned = 0;
        self.served = 0;
        self.lost = 0;
        self.time_left = DAY_LENGTH;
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
        assert_eq!(quota_for(1), 200);
        assert_eq!(quota_for(3), 500);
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
        let order = Order { kind: CustomerKind::RedDemon, wants: Product::SoulJar, patience: 16.0 };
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
            let order = Order { kind, wants: Product::CursedSkull, patience: 20.0 };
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
}
