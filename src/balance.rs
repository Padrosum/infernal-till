//! Denge benzetimi: oyunun gerçek kurallarıyla (`Shop`) oynayan bot.
//!
//! Zamanlamalar oyundan alınmıştır: müşteri girişten tezgâha 3.9 sn yürür,
//! tezgâhta aynı anda tek müşteri olur; sonraki müşteri, öncekinin
//! tezgâhtan ayrılmasından `next_gap` sonra yola çıkar.
//!
//! `cargo test denge -- --ignored --nocapture` tabloyu basar; normal testler
//! yalnız hedef bantlarını sınar.

use crate::rules::*;

const WALK_IN: f32 = 3.9;

/// Oyuncu becerisi.
#[derive(Clone, Copy, Debug)]
pub struct Skill {
    pub name: &'static str,
    /// Siparişi duyup ürünü verene kadar (ön raf; arka raf +1.5 sn).
    pub serve: f32,
    /// Yanlış ürün verme olasılığı.
    pub mistake: f32,
    /// Sahte küreyi yakalama olasılığı (muayene ederse).
    pub spot_fake: f32,
    /// Hırsızı kovma olasılığı.
    pub shoo: f32,
    /// Zam ister mi: tolerans bu eşiğin üstündeki müşteriye %25.
    pub haggle_above: f32,
}

pub const NOVICE: Skill = Skill {
    name: "acemi",
    serve: 6.5,
    mistake: 0.15,
    spot_fake: 0.5,
    shoo: 0.4,
    haggle_above: 2.0,
};
pub const AVERAGE: Skill = Skill {
    name: "orta",
    serve: 4.5,
    mistake: 0.07,
    spot_fake: 0.8,
    shoo: 0.7,
    haggle_above: 0.75,
};
pub const EXPERT: Skill = Skill {
    name: "usta",
    serve: 3.0,
    mistake: 0.02,
    spot_fake: 0.95,
    shoo: 0.95,
    haggle_above: 0.55,
};

/// Benzetimin kendi zarı; dükkânın dizisini bozmamak için ayrı.
struct Dice(u64);

impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn back_shelf(p: Product) -> bool {
    matches!(
        p,
        Product::BrimstoneMatches | Product::CurseScroll | Product::DevilPepper
    )
}

/// Bir günü oynar; raporu döner.
fn play_day(shop: &mut Shop, skill: Skill, dice: &mut Dice) -> DayReport {
    let thief = shop.thief_at();
    let mut thief_done = false;
    let mut gap = 1.5;
    loop {
        // sonraki müşteri yola çıkana kadar
        if let Some(r) = shop.tick(gap) {
            return r;
        }
        let order = shop.next_order();
        if let Some(r) = shop.tick(WALK_IN) {
            return r;
        }
        // hırsız bu müşteri sırasında gelirse oyuncu oyalanır
        if !thief_done && thief.is_some_and(|at| shop.time_left <= at) {
            thief_done = true;
            if dice.unit() < skill.shoo {
                if let Some(r) = shop.tick(1.5) {
                    return r;
                }
            } else {
                let full: Vec<Product> = Product::ALL
                    .into_iter()
                    .filter(|p| !back_shelf(*p) && shop.stock[p.index()] > 0)
                    .collect();
                if !full.is_empty() {
                    let p = full[(dice.unit() * full.len() as f32) as usize % full.len()];
                    shop.steal(p);
                }
            }
        }
        let mut left = order.patience;
        let reach = skill.serve + if back_shelf(order.wants) { 1.5 } else { 0.0 };
        let mut spent = reach;
        if dice.unit() < skill.mistake {
            // yanlış ürün: sabır 4 sn yanar, düzeltmek bir tur daha
            left -= 4.0;
            spent += reach;
        }
        let in_stock = shop.stock[order.wants.index()] > 0;
        if !in_stock || spent >= left {
            let wait = left.max(0.0).min(spent.max(2.0));
            if let Some(r) = shop.tick(wait) {
                return r;
            }
            shop.lose_customer();
        } else {
            if let Some(r) = shop.tick(spent) {
                return r;
            }
            left -= spent;
            shop.take(order.wants);
            let markup = if order.kind.haggle_tolerance() > skill.haggle_above {
                25
            } else {
                0
            };
            let mut deal = shop.offer(&order, left, markup);
            if deal == Haggle::Refuse {
                left -= 5.0;
                deal = shop.offer(&order, left, 0);
            }
            match deal {
                Haggle::Accept(sale) => match shop.payment(order.kind) {
                    Payment::Coins => shop.credit(sale, false),
                    Payment::Orb { fake } => {
                        if let Some(r) = shop.tick(2.0) {
                            return r;
                        }
                        match fake {
                            Some(_) if dice.unit() < skill.spot_fake => shop.catch_fake(),
                            Some(_) => shop.credit(sale, true),
                            None if dice.unit() < 0.03 => shop.lose_customer(),
                            None => shop.credit(sale, false),
                        }
                    }
                },
                Haggle::StormOff => {}
                Haggle::Refuse => shop.put_back(order.wants),
            }
        }
        // müşteri çıkışa yürürken sıradaki yola çıkar
        gap = shop.next_gap();
    }
}

/// Gece toptancısı: tükenenleri, kasadakiyle, önce ucuzdan tamamlar.
fn restock(shop: &mut Shop, target: u32) {
    let mut order: Vec<Product> = Product::ALL.to_vec();
    order.sort_by_key(|p| p.wholesale());
    loop {
        let mut bought = false;
        for p in &order {
            if shop.stock[p.index()] < target && shop.buy(*p, 1) {
                bought = true;
            }
        }
        if !bought {
            break;
        }
    }
}

/// Bir kariyer: kovulana ya da `max_days`'e kadar. Dayanılan gün ve gün raporları.
pub fn career(seed: u64, skill: Skill, max_days: u32) -> (u32, Vec<DayReport>) {
    let mut shop = Shop::new(seed);
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut reports = Vec::new();
    loop {
        let r = play_day(&mut shop, skill, &mut dice);
        reports.push(r);
        if r.fired() || shop.day >= max_days {
            return (shop.day, reports);
        }
        restock(&mut shop, START_STOCK + 1);
        shop.start_next_day();
    }
}

#[derive(Debug)]
pub struct Summary {
    /// Ortalama dayanılan gün.
    pub mean_days: f32,
    /// `max_days`'i kovulmadan bitirenlerin oranı.
    pub survived: f32,
    /// Hikâyeyi (8 gün) kovulmadan bitirenlerin oranı.
    pub story: f32,
    /// Gün başına ortalama kazanç.
    pub earned: Vec<f32>,
}

pub fn summarize(skill: Skill, runs: u64, max_days: u32) -> Summary {
    let mut days = 0u32;
    let mut alive = 0u32;
    let mut story = 0u32;
    let mut earned = vec![0f32; max_days as usize];
    let mut counts = vec![0u32; max_days as usize];
    for seed in 1..=runs {
        let (d, reports) = career(seed * 7919, skill, max_days);
        days += d;
        let fired = reports.last().is_some_and(|r| r.fired());
        if !fired {
            alive += 1;
        }
        if !fired || d > STORY_DAYS {
            story += 1;
        }
        for r in reports {
            let i = (r.day - 1) as usize;
            earned[i] += r.earned as f32;
            counts[i] += 1;
        }
    }
    Summary {
        mean_days: days as f32 / runs as f32,
        survived: alive as f32 / runs as f32,
        story: story as f32 / runs as f32,
        earned: earned
            .iter()
            .zip(&counts)
            .map(|(e, c)| if *c > 0 { e / *c as f32 } else { 0.0 })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hedef: acemi hikâyenin ortasına gelir ama çoğu bitiremez, orta oyuncu
    /// çoğunlukla bitirir, usta neredeyse hep; hikâye sonrası kimse sonsuza
    /// dayanamaz.
    #[test]
    fn difficulty_bands() {
        let novice = summarize(NOVICE, 300, 12);
        let average = summarize(AVERAGE, 300, 12);
        let expert = summarize(EXPERT, 300, 12);
        assert!(novice.mean_days > 5.0, "acemi çok erken kovuluyor: {novice:?}");
        assert!(novice.story < 0.5, "acemi için fazla kolay: {novice:?}");
        assert!(average.story > 0.6, "orta oyuncu için fazla zor: {average:?}");
        assert!(expert.story > 0.9, "usta için fazla zor: {expert:?}");
        assert!(expert.survived < 0.3, "sonsuz kip fazla kolay: {expert:?}");
    }

    #[test]
    #[ignore]
    fn denge_tablosu() {
        let max = 12;
        print!("gün      ");
        for d in 1..=max {
            print!("{d:>6}");
        }
        println!();
        print!("kota     ");
        for d in 1..=max {
            print!("{:>6}", quota_for(d));
        }
        println!();
        for skill in [NOVICE, AVERAGE, EXPERT] {
            let s = summarize(skill, 400, max);
            print!("{:<9}", skill.name);
            for e in &s.earned {
                print!("{:>6.0}", e);
            }
            println!(
                "   ort. {:.1} gün · hikâyeyi bitiren %{:.0} · {} günü bitiren %{:.0}",
                s.mean_days,
                s.story * 100.0,
                max,
                s.survived * 100.0
            );
        }
    }
}
