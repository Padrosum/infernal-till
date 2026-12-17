//! Dükkânın saf kuralları: ürünler, müşteri tipleri, gün ve kota.
//! Bevy'ye bağlı değil; birim testleri burada koşar.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Product {
    SoulJar,
    LavaPotion,
    CursedSkull,
}

impl Product {
    pub const ALL: [Product; 3] = [Product::SoulJar, Product::LavaPotion, Product::CursedSkull];

    /// Etiket fiyatı (ruh).
    pub fn price(self) -> u32 {
        match self {
            Product::SoulJar => 50,
            Product::LavaPotion => 20,
            Product::CursedSkull => 100,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomerKind {
    /// Acelesi var, sabrı kısa, hızlı öder.
    RedDemon,
    /// Konuşamaz, işaret eder; sabırlı.
    EyeBeast,
    /// Kukuletalı; az konuşur, pahalı şey ister.
    Hooded,
}

impl CustomerKind {
    pub const ALL: [CustomerKind; 3] = [CustomerKind::RedDemon, CustomerKind::EyeBeast, CustomerKind::Hooded];

    /// Tezgâhta bekleme süresi (sn).
    pub fn patience(self) -> f32 {
        match self {
            CustomerKind::RedDemon => 16.0,
            CustomerKind::EyeBeast => 30.0,
            CustomerKind::Hooded => 24.0,
        }
    }

    /// Bu tipin istek ağırlıkları: (ruh kavanozu, lav iksiri, lanetli kafatası).
    fn wants(self) -> [u32; 3] {
        match self {
            CustomerKind::RedDemon => [6, 3, 1],
            CustomerKind::EyeBeast => [1, 4, 5],
            CustomerKind::Hooded => [5, 0, 5],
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
}

impl DayReport {
    pub fn met(&self) -> bool {
        self.earned >= self.quota
    }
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
    /// Kota tutmayan günler; ceza kararı Faz 1'de.
    pub strikes: u32,
    rng: u64,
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
            rng: seed | 1,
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

    pub fn next_order(&mut self) -> Order {
        let kind = CustomerKind::ALL[self.pick(&[5, 3, 2])];
        let wants = Product::ALL[self.pick(&kind.wants())];
        Order { kind, wants, patience: kind.patience() }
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
        }
    }

    pub fn open(&self) -> bool {
        self.time_left > 0.0
    }

    pub fn start_next_day(&mut self) {
        if !self.report().met() {
            self.strikes += 1;
        }
        self.day += 1;
        self.earned = 0;
        self.served = 0;
        self.lost = 0;
        self.time_left = DAY_LENGTH;
    }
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
    fn orders_follow_weights() {
        let mut shop = Shop::new(7);
        for _ in 0..500 {
            let o = shop.next_order();
            // Kukuletalı asla lav iksiri istemez.
            assert!(!(o.kind == CustomerKind::Hooded && o.wants == Product::LavaPotion));
        }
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
        assert!(shop.tick(1.0).is_none());
        shop.start_next_day();
        assert_eq!((shop.day, shop.strikes, shop.earned), (2, 1, 0));
        assert!(shop.open());
    }
}
