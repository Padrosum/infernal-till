//! Arayüz metinleri. Türkçe varsayılan; `INFERNAL_LANG=en` İngilizce.
//! Metinler koda dağılmasın diye hepsi burada.

use bevy::prelude::Resource;

use crate::rules::{CustomerKind, Product};

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    pub fn from_env() -> Self {
        match std::env::var("INFERNAL_LANG").ok().as_deref() {
            Some("en") | Some("EN") => Lang::En,
            _ => Lang::Tr,
        }
    }

    pub fn product(self, p: Product) -> &'static str {
        match (self, p) {
            (Lang::Tr, Product::SoulJar) => "Ruh Kavanozu",
            (Lang::Tr, Product::LavaPotion) => "Lav İksiri",
            (Lang::Tr, Product::CursedSkull) => "Lanetli Kafatası",
            (Lang::En, Product::SoulJar) => "Soul Jar",
            (Lang::En, Product::LavaPotion) => "Lava Potion",
            (Lang::En, Product::CursedSkull) => "Cursed Skull",
        }
    }

    pub fn customer(self, k: CustomerKind) -> &'static str {
        match (self, k) {
            (Lang::Tr, CustomerKind::RedDemon) => "KIZIL İBLİS",
            (Lang::Tr, CustomerKind::EyeBeast) => "ÇOK GÖZLÜ",
            (Lang::Tr, CustomerKind::Hooded) => "KUKULETALI",
            (Lang::En, CustomerKind::RedDemon) => "RED DEMON",
            (Lang::En, CustomerKind::EyeBeast) => "MANY-EYES",
            (Lang::En, CustomerKind::Hooded) => "THE HOODED",
        }
    }

    /// Müşterinin isteği. Çok gözlü konuşamaz, ürünü işaret eder.
    pub fn ask(self, k: CustomerKind, p: Product) -> String {
        let item = self.product(p);
        match (self, k) {
            (Lang::Tr, CustomerKind::RedDemon) => format!("\"Bir {item}, dükkâncı. Çabuk, ceza nöbetine geç kalıyorum.\""),
            (Lang::Tr, CustomerKind::EyeBeast) => format!("*{item} tarafını gösterip hırıldıyor*"),
            (Lang::Tr, CustomerKind::Hooded) => format!("\"...{item}.\""),
            (Lang::En, CustomerKind::RedDemon) => format!("\"One {item}, shopkeep. Quick, I'm late for punishment duty.\""),
            (Lang::En, CustomerKind::EyeBeast) => format!("*points at the {item} and gurgles*"),
            (Lang::En, CustomerKind::Hooded) => format!("\"...{item}.\""),
        }
    }

    pub fn wrong(self, k: CustomerKind) -> &'static str {
        match (self, k) {
            (Lang::Tr, CustomerKind::RedDemon) => "\"Bu değil! Gözün mü kör, ölümlü?\"",
            (Lang::Tr, CustomerKind::EyeBeast) => "*bütün gözlerini aynı anda deviriyor*",
            (Lang::Tr, CustomerKind::Hooded) => "\"...Hayır.\"",
            (Lang::En, CustomerKind::RedDemon) => "\"Not that! Are you blind, mortal?\"",
            (Lang::En, CustomerKind::EyeBeast) => "*rolls every single eye at once*",
            (Lang::En, CustomerKind::Hooded) => "\"...No.\"",
        }
    }

    pub fn thanks(self, k: CustomerKind) -> &'static str {
        match (self, k) {
            (Lang::Tr, CustomerKind::RedDemon) => "\"Hah. Üstü kalsın.\"",
            (Lang::Tr, CustomerKind::EyeBeast) => "*memnun bir şapırtı*",
            (Lang::Tr, CustomerKind::Hooded) => "\"...Güzel.\"",
            (Lang::En, CustomerKind::RedDemon) => "\"Hah. Keep the change.\"",
            (Lang::En, CustomerKind::EyeBeast) => "*a satisfied squelch*",
            (Lang::En, CustomerKind::Hooded) => "\"...Good.\"",
        }
    }

    pub fn walked_out(self, k: CustomerKind) -> &'static str {
        match (self, k) {
            (Lang::Tr, CustomerKind::RedDemon) => "\"Yöneticine şikâyet edeceğim!\"",
            (Lang::Tr, CustomerKind::EyeBeast) => "*hırlayarak sürünüp gidiyor*",
            (Lang::Tr, CustomerKind::Hooded) => "*sessizce karanlığa karışıyor*",
            (Lang::En, CustomerKind::RedDemon) => "\"I'm telling your manager!\"",
            (Lang::En, CustomerKind::EyeBeast) => "*slithers off, growling*",
            (Lang::En, CustomerKind::Hooded) => "*fades silently into the dark*",
        }
    }

    pub fn day(self) -> &'static str {
        match self {
            Lang::Tr => "GÜN",
            Lang::En => "DAY",
        }
    }

    pub fn quota(self) -> &'static str {
        match self {
            Lang::Tr => "KOTA",
            Lang::En => "QUOTA",
        }
    }

    pub fn souls(self) -> &'static str {
        match self {
            Lang::Tr => "RUH",
            Lang::En => "SOULS",
        }
    }

    pub fn closing(self) -> &'static str {
        match self {
            Lang::Tr => "KAPANIŞ",
            Lang::En => "CLOSING",
        }
    }

    pub fn holding(self) -> &'static str {
        match self {
            Lang::Tr => "ELİNDE",
            Lang::En => "HOLDING",
        }
    }

    pub fn nothing(self) -> &'static str {
        match self {
            Lang::Tr => "boş",
            Lang::En => "nothing",
        }
    }

    pub fn hint(self, holding: bool) -> &'static str {
        match (self, holding) {
            (Lang::Tr, false) => "[Sol tık] Ürünü al    [Esc] Fareyi bırak",
            (Lang::Tr, true) => "[Sol tık] Müşteriye ver    [Sağ tık] Rafa koy",
            (Lang::En, false) => "[LMB] Take item    [Esc] Release mouse",
            (Lang::En, true) => "[LMB] Hand to customer    [RMB] Put back",
        }
    }

    pub fn sold(self, price: u32, tip: u32) -> String {
        match (self, tip) {
            (Lang::Tr, 0) => format!("+{price} ruh"),
            (Lang::Tr, t) => format!("+{price} ruh  (+{t} bahşiş)"),
            (Lang::En, 0) => format!("+{price} souls"),
            (Lang::En, t) => format!("+{price} souls  (+{t} tip)"),
        }
    }

    pub fn day_over(self, day: u32, earned: u32, quota: u32, served: u32, lost: u32, met: bool) -> String {
        match self {
            Lang::Tr => format!(
                "GÜN {day:02} BİTTİ\n\nKazanç: {earned} / {quota} ruh\nHizmet: {served}   Kaçan: {lost}\n\n{}\n\n[Enter] Sonraki gün",
                if met { "Yönetim memnun. Bu gece kimse kazana atılmıyor." } else { "Kota tutmadı. Yönetim bunu not etti." }
            ),
            Lang::En => format!(
                "DAY {day:02} IS OVER\n\nEarned: {earned} / {quota} souls\nServed: {served}   Lost: {lost}\n\n{}\n\n[Enter] Next day",
                if met { "Management is pleased. Nobody gets the cauldron tonight." } else { "Quota missed. Management has taken note." }
            ),
        }
    }
}
