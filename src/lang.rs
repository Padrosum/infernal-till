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
    /// Zamlı teklifi kabul / ret.
    haggle_yes: &'static [&'static str],
    haggle_no: &'static [&'static str],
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

    pub fn haggle(self, k: CustomerKind, accepted: bool, roll: usize) -> String {
        let v = self.voice(k);
        self.line(if accepted { v.haggle_yes } else { v.haggle_no }, roll, Product::SoulJar)
    }

    /// Nişangâh müşterideyken: istenen ürünün teklif edilen fiyatı.
    pub fn offer(self, price: u32, markup: u32) -> String {
        match (self, markup) {
            (Lang::Tr, 0) => format!("Fiyat: {price} ruh    [R] Zam iste"),
            (Lang::Tr, m) => format!("Teklif: {price} ruh (+%{m})    [R] Zammı değiştir"),
            (Lang::En, 0) => format!("Price: {price} souls    [R] Mark up"),
            (Lang::En, m) => format!("Asking: {price} souls (+{m}%)    [R] Change markup"),
        }
    }

    pub fn strikes(self) -> &'static str {
        match self {
            Lang::Tr => "İHTAR",
            Lang::En => "STRIKES",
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
            (Lang::Tr, true) => "[Sol tık] Müşteriye ver    [R] Zam iste    [Sağ tık] Rafa koy",
            (Lang::En, false) => "[LMB] Take item    [Esc] Release mouse",
            (Lang::En, true) => "[LMB] Hand to customer    [R] Mark up    [RMB] Put back",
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

    pub fn day_over(self, r: &crate::rules::DayReport) -> String {
        let (day, earned, quota, served, lost, strikes, max) = (r.day, r.earned, r.quota, r.served, r.lost, r.strikes, crate::rules::MAX_STRIKES);
        if r.fired() {
            return match self {
                Lang::Tr => format!(
                    "KOVULDUN\n\nKotayı {max}. kez kaçırdın. Lucifer önlüğünü geri istiyor;\nseni kazanda ateşçi olarak değerlendirecekler.\n\nDayandığın gün: {day}\nSon gün kazanç: {earned} / {quota} ruh\n\n[Enter] Baştan başla"
                ),
                Lang::En => format!(
                    "YOU'RE FIRED\n\nQuota missed {max} times. Lucifer wants the apron back;\nyou'll be reassigned to cauldron stoking.\n\nDays survived: {day}\nLast day: {earned} / {quota} souls\n\n[Enter] Start over"
                ),
            };
        }
        match self {
            Lang::Tr => format!(
                "GÜN {day:02} BİTTİ\n\nKazanç: {earned} / {quota} ruh\nHizmet: {served}   Kaçan: {lost}\n\n{}\n\n[Enter] Sonraki gün",
                if r.met() {
                    "Yönetim memnun. Bu gece kimse kazana atılmıyor.".to_string()
                } else {
                    format!("Kota tutmadı. İhtar {strikes}/{max}: {} kez daha olursa kovulursun.", max - strikes)
                }
            ),
            Lang::En => format!(
                "DAY {day:02} IS OVER\n\nEarned: {earned} / {quota} souls\nServed: {served}   Lost: {lost}\n\n{}\n\n[Enter] Next day",
                if r.met() {
                    "Management is pleased. Nobody gets the cauldron tonight.".to_string()
                } else {
                    format!("Quota missed. Strike {strikes}/{max}: {} more and you're fired.", max - strikes)
                }
            ),
        }
    }
}

// Sıra `CustomerKind::ALL` ile aynı.
const TR: [Voice; 7] = [
    Voice {
        name: "KIZIL İBLİS",
        haggle_yes: &[
            "\"Kazık bu! ...Al, al. Vaktim yok.\"",
            "\"Patrona masraf diye yazarım. Tamam.\"",
            "\"Hırsız seni. Saygı duydum.\"",
        ],
        haggle_no: &[
            "\"O fiyata kendi ruhumu satarım, daha ucuza!\"",
            "\"Bana kazık atmak mı? Ben kazık atan tarafım!\"",
            "\"Ciddi misin? Eski fiyatı söyle.\"",
        ],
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
        haggle_yes: &[
            "*dokuz gözüyle de fiyata bakıp iç çekiyor, ödüyor*",
            "*isteksizce bir pençe dolusu ruh bırakıyor*",
            "*bir gözünden yaş akıyor ama ödüyor*",
        ],
        haggle_no: &[
            "*bütün gözlerini fiyat etiketine dikip hırlıyor*",
            "*başını sallıyor. Bütün gözleri de sallanıyor.*",
            "*tezgâha hayır anlamına gelen bir salya bırakıyor*",
        ],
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
        haggle_yes: &[
            "\"...Kabul. Bunu hatırlayacağım.\"",
            "\"Altın değil, zaman ödüyorum. Senin zamanını.\"",
            "\"Pahalı. Ama kader ucuz değildir.\"",
        ],
        haggle_no: &[
            "\"...Hayır.\"",
            "\"Açgözlülük. Hoşuma gitti, ama hayır.\"",
            "\"O fiyat seni bir gün bulacak.\"",
        ],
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
        haggle_yes: &[
            "\"Annemin kartından çekiyorum! Hihihi!\"",
            "\"Bütün harçlığım bu! Neyse, değer!\"",
            "\"Tamam ama bunu kimseye söyleme!\"",
        ],
        haggle_no: &[
            "\"Ne?! O kadar param yok ki!\"",
            "\"Kazıkçı! Kazıkçı! KAZIKÇI!\"",
            "\"Annemi çağırırım bak!\"",
        ],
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
        haggle_yes: &[
            "\"Bütçede kalem var. Onaylandı.\"",
            "\"Zam oranı makul. Gider olarak yazıyorum.\"",
            "\"Fatura kesin lütfen. Zamlı fiyatla, üç nüsha.\"",
        ],
        haggle_no: &[
            "\"Bu zam enflasyonun üzerinde. Reddedildi.\"",
            "\"Fiyat listesine aykırı. Tutanak tutuyorum.\"",
            "\"Yönetmelik 13-C: fahiş fiyata itiraz hakkım var.\"",
        ],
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
        haggle_yes: &[
            "\"Pahalı... Kaburgamdan bir tane veriyorum, idare eder.\"",
            "\"Peki. Zaten ölüyüm, param ne işime yarar.\"",
            "*cebinden toz ve iki ruh çıkarıyor*",
        ],
        haggle_no: &[
            "\"O kadar param yok. Bak, ceplerim bile yok.\"",
            "\"Kemiklerime kadar soydun beni. Zaten kemiğim.\"",
            "*takırdayarak itiraz ediyor*",
        ],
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
        haggle_yes: &[
            "\"Açken fiyat sorulmaz. Ver şunu!\"",
            "\"Pahalı mı? Lezzetli olsun yeter.\"",
            "*parayı fırlatıp ürüne saldırıyor*",
        ],
        haggle_no: &[
            "\"O paraya kazan dolusu çorba içerim!\"",
            "\"Midem evet diyor, cüzdanım hayır.\"",
            "*midesi itiraz edercesine gurulduyor*",
        ],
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
        haggle_yes: &[
            "\"Highway robbery! ...Fine. No time.\"",
            "\"I'll expense it to the boss. Deal.\"",
            "\"You thief. I respect that.\"",
        ],
        haggle_no: &[
            "\"I'd sell my own soul for less!\"",
            "\"You're ripping ME off? I'm the one who rips!\"",
            "\"Seriously? Tell me the old price.\"",
        ],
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
        haggle_yes: &[
            "*stares at the price with all nine eyes, sighs, pays*",
            "*reluctantly drops a clawful of souls*",
            "*a tear rolls from one eye, but it pays*",
        ],
        haggle_no: &[
            "*glares at the price tag with every eye and growls*",
            "*shakes its head. All its eyes shake too.*",
            "*leaves a drool that clearly means no*",
        ],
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
        haggle_yes: &[
            "\"...Agreed. I will remember this.\"",
            "\"I pay not in gold, but in time. Yours.\"",
            "\"Expensive. But fate is never cheap.\"",
        ],
        haggle_no: &[
            "\"...No.\"",
            "\"Greed. I like it. But no.\"",
            "\"That price will find you one day.\"",
        ],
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
        haggle_yes: &[
            "\"Charging it to mom's card! Hehehe!\"",
            "\"That's all my allowance! Worth it!\"",
            "\"Okay but don't tell anyone!\"",
        ],
        haggle_no: &[
            "\"What?! I don't have that much!\"",
            "\"Ripoff! Ripoff! RIPOFF!\"",
            "\"I'm calling my mom!\"",
        ],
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
        haggle_yes: &[
            "\"There's a budget line. Approved.\"",
            "\"Reasonable markup. Filing it as an expense.\"",
            "\"Invoice, please. Marked-up price, triplicate.\"",
        ],
        haggle_no: &[
            "\"That markup exceeds inflation. Rejected.\"",
            "\"That violates the price list. I'm filing a report.\"",
            "\"Regulation 13-C: I may contest excessive pricing.\"",
        ],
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
        haggle_yes: &[
            "\"Pricey... I'll throw in a rib, call it even.\"",
            "\"Fine. I'm dead, what do I need money for.\"",
            "*pulls dust and two souls from nowhere*",
        ],
        haggle_no: &[
            "\"I don't have that. Look, I don't even have pockets.\"",
            "\"You've stripped me to the bone. Well. I am bone.\"",
            "*rattles in protest*",
        ],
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
        haggle_yes: &[
            "\"You don't ask the price when you're hungry. Gimme!\"",
            "\"Expensive? As long as it's tasty.\"",
            "*throws the money and pounces on it*",
        ],
        haggle_no: &[
            "\"For that I could drink a cauldron of soup!\"",
            "\"My stomach says yes, my wallet says no.\"",
            "*stomach growls in objection*",
        ],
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
                        for line in [lang.ask(k, p, roll), lang.thanks(k, p, roll), lang.wrong(k, p, roll), lang.walked_out(k, p, roll), lang.haggle(k, true, roll), lang.haggle(k, false, roll)] {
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
