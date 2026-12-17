//! Arayüz metinleri. Türkçe varsayılan; `INFERNAL_LANG=en` İngilizce.
//! Metinler koda dağılmasın diye hepsi burada.

use bevy::prelude::Resource;

use crate::rules::{CustomerKind, Product};

/// Bir müşteri tipinin adı ve replikleri. `{}` ürün adıyla değişir.
struct Voice {
    name: &'static str,
    ask: &'static [&'static str],
    thanks: &'static [&'static str],
    wrong: &'static [&'static str],
    leave: &'static [&'static str],
}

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
            (Lang::Tr, Product::BrimstoneMatches) => "Kükürt Kibriti",
            (Lang::Tr, Product::CurseScroll) => "Lanet Parşömeni",
            (Lang::Tr, Product::DevilPepper) => "Şeytan Biberi",
            (Lang::En, Product::SoulJar) => "Soul Jar",
            (Lang::En, Product::LavaPotion) => "Lava Potion",
            (Lang::En, Product::CursedSkull) => "Cursed Skull",
            (Lang::En, Product::BrimstoneMatches) => "Brimstone Matches",
            (Lang::En, Product::CurseScroll) => "Curse Scroll",
            (Lang::En, Product::DevilPepper) => "Devil's Pepper",
        }
    }

    fn voice(self, k: CustomerKind) -> &'static Voice {
        match self {
            Lang::Tr => &TR[k.index()],
            Lang::En => &EN[k.index()],
        }
    }

    pub fn customer(self, k: CustomerKind) -> &'static str {
        self.voice(k).name
    }

    /// Repliklerden biri; `roll` rastgele sayı, `{}` istenen ürünün adı olur.
    fn line(self, lines: &[&str], roll: usize, p: Product) -> String {
        lines[roll % lines.len()].replace("{}", self.product(p))
    }

    pub fn ask(self, k: CustomerKind, p: Product, roll: usize) -> String {
        self.line(self.voice(k).ask, roll, p)
    }

    pub fn thanks(self, k: CustomerKind, p: Product, roll: usize) -> String {
        self.line(self.voice(k).thanks, roll, p)
    }

    /// Yanlış ürün; `{}` müşterinin asıl istediği.
    pub fn wrong(self, k: CustomerKind, wanted: Product, roll: usize) -> String {
        self.line(self.voice(k).wrong, roll, wanted)
    }

    pub fn walked_out(self, k: CustomerKind, p: Product, roll: usize) -> String {
        self.line(self.voice(k).leave, roll, p)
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

// Sıra `CustomerKind::ALL` ile aynı.
const TR: [Voice; 7] = [
    Voice {
        name: "KIZIL İBLİS",
        ask: &[
            "\"Bir {}, dükkâncı. Çabuk, ceza nöbetine geç kalıyorum.\"",
            "\"{} var mı? Patron bugün yine kırbaç denetimi yapacak.\"",
            "\"Bana bir {} lazım. Sorma neden. Gerçekten sorma.\"",
            "\"Bir {} ver de şu vardiya bitsin. Sekiz bin yıldır aynı vardiya.\"",
            "\"{}. Hediye paketi yapma, ruh emicilerle doğum günü kutlamıyoruz.\"",
        ],
        thanks: &[
            "\"Hah. Üstü kalsın.\"",
            "\"İşte bu. Seni ateşe atmamaya karar verdim. Bugünlük.\"",
            "\"Hızlısın, ölümlü. Terfi listeme yazıyorum.\"",
            "\"Güzel. Kanatlarımı da yıkatsam mı acaba? Yok, vakit yok.\"",
        ],
        wrong: &[
            "\"Bu değil! Gözün mü kör, ölümlü?\"",
            "\"{} dedim! Cehennemde bile kulak çubuğu satıyorlar.\"",
            "\"Bunu kendine sakla. Bir {} istiyorum, bir {}!\"",
        ],
        leave: &[
            "\"Yöneticine şikâyet edeceğim!\"",
            "\"Bir yıldız. Kazanın dibinden bir yıldız!\"",
            "\"Karşıdaki dükkân en azından dikenli çay ikram ediyor.\"",
        ],
    },
    Voice {
        name: "ÇOK GÖZLÜ",
        ask: &[
            "*{} tarafını gösterip hırıldıyor*",
            "*dokuz gözüyle aynı anda {} yığınına bakıyor*",
            "*tezgâha salya damlatarak \"{}\" diye guruldar*",
            "*bir gözü sana, sekizi {} yığınına bakıyor. Mesaj net.*",
        ],
        thanks: &[
            "*memnun bir şapırtı*",
            "*bütün gözlerini aynı anda kırpıyor. Sevimli. Galiba.*",
            "*sana göz kırpıyor. Hangisiyle olduğu belli değil.*",
        ],
        wrong: &[
            "*bütün gözlerini aynı anda deviriyor*",
            "*bir gözü seğiriyor. Sonra ikincisi. Sonra hepsi.*",
            "*{} yığınını pençesiyle hırsla dürtüyor*",
        ],
        leave: &[
            "*hırlayarak sürünüp gidiyor*",
            "*tezgâha küçük, ıslak bir şikâyet bırakıp gidiyor*",
            "*giderken bir gözü sende kalıyor. Hâlâ bakıyor.*",
        ],
    },
    Voice {
        name: "KUKULETALI",
        ask: &[
            "\"...{}.\"",
            "\"{}. Ve hiçbir şey sorma.\"",
            "\"Kader bana bir {} alacağımı söyledi. Kader hep haklı.\"",
            "\"Bir {}. Fişe adımı yazma. Adım yok.\"",
        ],
        thanks: &[
            "\"...Güzel.\"",
            "\"Seni hatırlayacağım. Öldüğünde.\"",
            "\"Kum saatin biraz daha akabilir.\"",
        ],
        wrong: &[
            "\"...Hayır.\"",
            "\"Bunu görmemiş sayacağım. Bir kereliğine.\"",
            "\"Yanlış. Tıpkı hayat seçimlerin gibi.\"",
        ],
        leave: &[
            "*sessizce karanlığa karışıyor*",
            "\"Saatin geldiğinde konuşuruz.\"",
            "*gitti. Ama sanki hâlâ arkanda.*",
        ],
    },
    Voice {
        name: "İMP",
        ask: &[
            "\"Hihihi! Bir {}! Bir {}! Bir {}!\"",
            "\"Abi abi abi! Bir {} lazım, para annemden!\"",
            "\"{} ver, yoksa kasanın üstüne çıkıp tepinirim!\"",
            "\"Bir {} lütfen. Lütfen lütfen lütfen lütfen lütfen.\"",
        ],
        thanks: &[
            "\"Yaşasın! Gidip birinin ayakkabısına koyacağım!\"",
            "\"Hihihi! Bu sefer çalmadım, gördün mü? Gördün mü?\"",
            "\"Sen en iyi dükkâncısın! İkinci en iyi. Üçüncü.\"",
        ],
        wrong: &[
            "\"Bu ne yaa! Bu {} değil ki!\"",
            "\"Ağlarım bak! Lav gibi ağlarım!\"",
            "\"Annem bunu görse seni kazana atar!\"",
        ],
        leave: &[
            "\"Sıkıldım! Gidip lavda zıplayacağım!\"",
            "\"Seni cehennem kaymakamına söyleyeceğim!\"",
            "*kasanın bütün tuşlarına basıp kaçıyor*",
        ],
    },
    Voice {
        name: "MUHASEBECİ İBLİS",
        ask: &[
            "\"İyi günler. Form 66-B uyarınca bir {} talep ediyorum.\"",
            "\"Bir {}. Faturası üç nüsha olsun, kanla imzalı.\"",
            "\"Bütçede bir {} kalemi açtık. Lütfen acele edin, saat ücretim ruh cinsinden.\"",
            "\"{} lazım. Lütfen 'yarın gel' demeyin. Burada yarın diye bir şey yok.\"",
        ],
        thanks: &[
            "\"Teşekkürler. Bunu üç yerde damgalıyorum.\"",
            "\"Teslim alındı. Bir kopyası arşive, bir kopyası ateşe.\"",
            "\"Verimli. Raporuma 'katlanılabilir' yazacağım.\"",
        ],
        wrong: &[
            "\"Bu bir {} değil. Bu bir prosedür ihlali.\"",
            "\"Tutanak tutalım lütfen. Yanlış ürün, saat şimdi.\"",
            "\"Hata kaydı açıyorum. Numarası 666-0042.\"",
        ],
        leave: &[
            "\"Bekleme süresi aşıldı. Dilekçemi yazacağım.\"",
            "\"Bu deneyimi on üzerinden eksi üç olarak puanlıyorum.\"",
            "\"Müdürünüzle görüşeceğim. Sonra onun müdürüyle.\"",
        ],
    },
    Voice {
        name: "İSKELET",
        ask: &[
            "\"Bir {} lütfen. Kemiklerim sızlıyor. Yani... sadece kemiklerim var.\"",
            "\"Bir {} istiyorum. Param yok ama sonsuz vaktim var.\"",
            "\"Pardon, {} var mı? İçim boş. Gerçekten boş, bak.\"",
            "\"{} alabilir miyim? Kaburgalarımın arasında taşırım.\"",
        ],
        thanks: &[
            "\"Teşekkürler! Bunu kafatasımın içine koyacağım. Yer çok.\"",
            "\"Harika. Bunu iliğimde hissettim. Yani olsaydı hissederdim.\"",
            "*sevinçle takırdıyor*",
        ],
        wrong: &[
            "\"Bu {} değil. Gözüm yok ama o kadar da değil.\"",
            "\"Hayır hayır... Kafam karıştı. Kafam düştü. Dur bir dakika.\"",
            "*hayal kırıklığından çene kemiği düşüyor*",
        ],
        leave: &[
            "\"Neyse. Zamanım bol. Bin yıl sonra uğrarım.\"",
            "*kemiklerini toplayıp küsüyor*",
            "\"Sinirlendim. Ama göremezsin, yüzüm yok.\"",
        ],
    },
    Voice {
        name: "OBUR",
        ask: &[
            "\"Bir {}. Yenir mi? Yenmese de yerim.\"",
            "\"{} ver. Sonra bir tane daha. Sonra hepsini.\"",
            "\"Bana bir {}... Bu arada tezgâhın da çok iştah açıcı duruyor.\"",
            "\"{} var mı? Diyetteyim, sadece lanetli şeyler yiyorum.\"",
        ],
        thanks: &[
            "*tek lokmada yutuyor* \"Ambalajı en güzel kısmıydı.\"",
            "*geğiriyor; mağara titriyor*",
            "\"Mmm! Bir porsiyon daha olsa fena olmazdı. Ya da on.\"",
        ],
        wrong: &[
            "\"Bu {} değil ama... yine de yiyebilirim. Hayır, odaklan!\"",
            "\"Bu yenmez! Ben de yenmezi yerim ama ilke meselesi.\"",
            "*midesi öfkeyle gurulduyor*",
        ],
        leave: &[
            "\"Açlıktan ölüyorum! Zaten ölüyüm ama yine de!\"",
            "\"Karşıdaki kazanda çorba var, oraya gidiyorum.\"",
            "*giderken bir sarkıtı ısırıp gidiyor*",
        ],
    },
];

const EN: [Voice; 7] = [
    Voice {
        name: "RED DEMON",
        ask: &[
            "\"One {}, shopkeep. Quick, I'm late for punishment duty.\"",
            "\"Got any {}? The boss is doing whip inspections again.\"",
            "\"I need a {}. Don't ask why. Seriously, don't.\"",
            "\"A {}, so this shift can end. Same shift for eight thousand years.\"",
            "\"{}. No gift wrap. We don't do birthdays down here.\"",
        ],
        thanks: &[
            "\"Hah. Keep the change.\"",
            "\"Good. I've decided not to throw you in the fire. For today.\"",
            "\"Fast, mortal. Putting you on my promotion list.\"",
            "\"Nice. Should I get my wings washed too? Nah, no time.\"",
        ],
        wrong: &[
            "\"Not that! Are you blind, mortal?\"",
            "\"I said {}! They sell ear trumpets even in hell.\"",
            "\"Keep it. I want a {}, a {}!\"",
        ],
        leave: &[
            "\"I'm telling your manager!\"",
            "\"One star. One star from the bottom of the cauldron!\"",
            "\"The shop across the pit at least serves thorn tea.\"",
        ],
    },
    Voice {
        name: "MANY-EYES",
        ask: &[
            "*points at the {} and gurgles*",
            "*stares at the {} with all nine eyes at once*",
            "*drools on the counter and gurgles \"{}\"*",
            "*one eye on you, eight on the {}. Message received.*",
        ],
        thanks: &[
            "*a satisfied squelch*",
            "*blinks every eye at once. Cute. Probably.*",
            "*winks at you. Unclear which eye.*",
        ],
        wrong: &[
            "*rolls every single eye at once*",
            "*one eye twitches. Then another. Then all of them.*",
            "*angrily pokes the {} pile with a claw*",
        ],
        leave: &[
            "*slithers off, growling*",
            "*leaves a small, wet complaint on the counter*",
            "*one eye stays behind. Still watching.*",
        ],
    },
    Voice {
        name: "THE HOODED",
        ask: &[
            "\"...{}.\"",
            "\"{}. And ask nothing.\"",
            "\"Fate said I would buy a {}. Fate is always right.\"",
            "\"A {}. Don't put my name on the receipt. I have none.\"",
        ],
        thanks: &[
            "\"...Good.\"",
            "\"I will remember you. When you die.\"",
            "\"Your hourglass may run a little longer.\"",
        ],
        wrong: &[
            "\"...No.\"",
            "\"I will pretend I didn't see that. Once.\"",
            "\"Wrong. Like your life choices.\"",
        ],
        leave: &[
            "*fades silently into the dark*",
            "\"We'll talk when your time comes.\"",
            "*gone. Yet somehow still behind you.*",
        ],
    },
    Voice {
        name: "IMP",
        ask: &[
            "\"Hehehe! A {}! A {}! A {}!\"",
            "\"Mister mister mister! I need a {}, mom's paying!\"",
            "\"Gimme a {} or I'll stomp on your register!\"",
            "\"A {} please. Please please please please please.\"",
        ],
        thanks: &[
            "\"Yay! Gonna put it in someone's shoe!\"",
            "\"Hehehe! Didn't steal it this time, see? See?\"",
            "\"You're the best shopkeep! Second best. Third.\"",
        ],
        wrong: &[
            "\"What is this?! That's not a {}!\"",
            "\"I'll cry! I'll cry lava!\"",
            "\"If my mom saw this she'd throw you in the cauldron!\"",
        ],
        leave: &[
            "\"Boring! I'm gonna go jump in the lava!\"",
            "\"I'm telling the Lord of the Ninth Circle!\"",
            "*mashes every key on the register and runs*",
        ],
    },
    Voice {
        name: "ACCOUNTANT DEMON",
        ask: &[
            "\"Good day. Per Form 66-B, I request one {}.\"",
            "\"One {}. Invoice in triplicate, signed in blood.\"",
            "\"We opened a {} line item. Please hurry, I bill by the soul.\"",
            "\"I need a {}. Please don't say 'come back tomorrow'. There is no tomorrow here.\"",
        ],
        thanks: &[
            "\"Thank you. I'll stamp this in three places.\"",
            "\"Received. One copy to the archive, one to the fire.\"",
            "\"Efficient. I'll write 'tolerable' in my report.\"",
        ],
        wrong: &[
            "\"That is not a {}. That is a procedural violation.\"",
            "\"Let us file a report. Wrong product, time: now.\"",
            "\"Opening an incident ticket. Number 666-0042.\"",
        ],
        leave: &[
            "\"Wait time exceeded. I shall file a petition.\"",
            "\"I rate this experience minus three out of ten.\"",
            "\"I'll speak to your manager. Then to their manager.\"",
        ],
    },
    Voice {
        name: "SKELETON",
        ask: &[
            "\"A {} please. My bones ache. Well... I'm only bones.\"",
            "\"I'd like a {}. No money, but I've got all eternity.\"",
            "\"Excuse me, got a {}? I feel empty inside. Really, look.\"",
            "\"Could I get a {}? I'll carry it between my ribs.\"",
        ],
        thanks: &[
            "\"Thanks! I'll keep it in my skull. Plenty of room.\"",
            "\"Wonderful. I felt that in my marrow. If I had any.\"",
            "*rattles happily*",
        ],
        wrong: &[
            "\"That's not a {}. I have no eyes, but come on.\"",
            "\"No no... I'm confused. My head fell off. Hold on.\"",
            "*jaw drops off in disappointment*",
        ],
        leave: &[
            "\"Oh well. I've got time. I'll drop by in a thousand years.\"",
            "*gathers up its bones and sulks*",
            "\"I'm furious. But you can't tell, I have no face.\"",
        ],
    },
    Voice {
        name: "GLUTTON",
        ask: &[
            "\"One {}. Is it edible? Doesn't matter, I'll eat it.\"",
            "\"Give me a {}. Then another. Then all of them.\"",
            "\"A {}... By the way, your counter looks delicious.\"",
            "\"Got a {}? I'm on a diet, only cursed stuff.\"",
        ],
        thanks: &[
            "*swallows it whole* \"The packaging was the best part.\"",
            "*burps; the cave trembles*",
            "\"Mmm! Wouldn't say no to another. Or ten.\"",
        ],
        wrong: &[
            "\"That's not a {}, but... I could still eat it. No, focus!\"",
            "\"That's not edible! I eat inedible things, but it's the principle.\"",
            "*stomach growls furiously*",
        ],
        leave: &[
            "\"I'm starving to death! I'm already dead, but still!\"",
            "\"There's soup in the cauldron across the way. I'm going there.\"",
            "*bites a stalactite on the way out*",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_fills_its_slot() {
        for lang in [Lang::Tr, Lang::En] {
            for k in CustomerKind::ALL {
                for p in Product::ALL {
                    for roll in 0..6 {
                        for line in [lang.ask(k, p, roll), lang.thanks(k, p, roll), lang.wrong(k, p, roll), lang.walked_out(k, p, roll)] {
                            assert!(!line.contains("{}"), "{line}");
                            assert!(!line.is_empty());
                        }
                    }
                    assert!(lang.ask(k, p, 0).contains(lang.product(p)), "{k:?} isteği ürünü söylemiyor");
                }
            }
        }
    }
}
