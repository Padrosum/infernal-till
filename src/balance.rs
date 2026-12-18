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

const DT: f32 = 0.05;
/// Girişten kuyruk yerine yürüyüş.
const QUEUE_WALK: f32 = 3.1;
/// Kuyruktan tezgâha bir adım.
const STEP_UP: f32 = 0.8;

struct Guest {
    order: Order,
    left: f32,
    /// Kalan yürüyüş (sn); 0 ise yerinde.
    walk: f32,
}

/// Bir günü oynar; raporu döner. Zaman adımlı: müşteriler yürür, tezgâhta
/// biri, arkasında en çok biri bekler; oyuncu tezgâhtakine hizmet eder.
fn play_day(shop: &mut Shop, skill: Skill, dice: &mut Dice) -> DayReport {
    let thief = shop.thief_at();
    let mut thief_done = false;
    let mut spawn = 1.5;
    let mut line: Vec<Guest> = Vec::new();
    // tezgâhtakine kalan hizmet süresi (None: henüz başlamadı)
    let mut service: Option<f32> = None;
    let mut busy = 0.0f32;
    let shoo = if shop.has(Upgrade::Bell) { skill.shoo + (1.0 - skill.shoo) * 0.6 } else { skill.shoo };
    let spot = if shop.has(Upgrade::Magnifier) { 1.0 - (1.0 - skill.spot_fake) * 0.3 } else { skill.spot_fake };
    loop {
        if let Some(r) = shop.tick(DT) {
            return r;
        }
        if !thief_done && thief.is_some_and(|at| shop.time_left <= at) {
            thief_done = true;
            if dice.unit() < shoo {
                busy += 1.5;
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
        if line.len() < 2 {
            spawn -= DT;
            if spawn <= 0.0 {
                let order = shop.next_order();
                let walk = if line.is_empty() { WALK_IN } else { QUEUE_WALK };
                line.push(Guest { order, left: order.patience, walk });
                spawn = shop.next_gap();
            }
        }
        for (i, g) in line.iter_mut().enumerate() {
            if g.walk > 0.0 {
                g.walk -= DT;
            } else {
                g.left -= DT * if i == 0 { 1.0 } else { QUEUE_PATIENCE_RATE };
            }
        }
        // sabrı biten gider
        let mut k = 0;
        while k < line.len() {
            if line[k].left <= 0.0 {
                shop.lose_customer();
                line.remove(k);
                if k == 0 {
                    service = None;
                    if let Some(g) = line.first_mut() {
                        g.walk = g.walk.max(0.0) + STEP_UP;
                    }
                }
            } else {
                k += 1;
            }
        }
        let Some(g) = line.first_mut() else { continue };
        if g.walk > 0.0 {
            continue;
        }
        if busy > 0.0 {
            busy -= DT;
            continue;
        }
        let o = g.order;
        let items = [Some(o.wants), o.extra];
        let in_stock = items.iter().flatten().all(|p| {
            let need = items.iter().flatten().filter(|q| *q == p).count() as u32;
            shop.stock[p.index()] >= need
        });
        if !in_stock {
            // veremeyeceği ürünü bekleyen müşteri sabrı bitince gider
            continue;
        }
        let left = match service {
            None => {
                let mut t = 0.0;
                for p in items.iter().flatten() {
                    let reach = skill.serve + if back_shelf(*p) { 1.5 } else { 0.0 };
                    t += reach;
                    if dice.unit() < skill.mistake {
                        g.left -= 4.0;
                        t += reach;
                    }
                }
                t
            }
            Some(t) => t - DT,
        };
        service = Some(left);
        if left > 0.0 {
            continue;
        }
        // teslim ve ödeme
        service = None;
        let g = line.remove(0);
        if let Some(next) = line.first_mut() {
            next.walk = next.walk.max(0.0) + STEP_UP;
        }
        for p in items.iter().flatten() {
            shop.take(*p);
        }
        let markup = if shop.tolerance(o.kind) > skill.haggle_above { 25 } else { 0 };
        let mut deal = shop.offer(&o, g.left, markup);
        if deal == Haggle::Refuse {
            deal = shop.offer(&o, g.left - 5.0, 0);
        }
        match deal {
            Haggle::Accept(sale) => match shop.payment(o.kind) {
                Payment::Coins => shop.credit(sale, false),
                Payment::Orb { fake } => {
                    busy += 2.0;
                    match fake {
                        Some(_) if dice.unit() < spot => shop.catch_fake(),
                        Some(_) => shop.credit(sale, true),
                        None if dice.unit() < 0.03 => shop.lose_customer(),
                        None => shop.credit(sale, false),
                    }
                }
            },
            Haggle::StormOff => {}
            Haggle::Refuse => {
                for p in items.iter().flatten() {
                    shop.put_back(*p);
                }
            }
        }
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
        // stok tamamlandıktan sonra artan parayla yükseltme
        for u in [Upgrade::Incense, Upgrade::Lantern, Upgrade::Magnifier, Upgrade::Bell] {
            if shop.wallet >= u.cost() + 60 {
                shop.buy_upgrade(u);
            }
        }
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
