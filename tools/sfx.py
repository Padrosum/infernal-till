"""Infernal Till ses efektleri. Üçüncü parti örnek yok; yalnız stdlib
(wave, math, random). Çıktı: assets/sfx/*.wav, 22 050 Hz mono 16 bit.

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import random
import struct
import wave

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sfx")
RATE = 22050
TAU = 2 * math.pi


def write(name, samples, peak=0.85):
    os.makedirs(OUT, exist_ok=True)
    top = max((abs(x) for x in samples), default=1.0) or 1.0
    path = os.path.join(OUT, name)
    with wave.open(path, "w") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(RATE)
        frames = bytearray()
        for s in samples:
            frames += struct.pack("<h", int(max(-1.0, min(1.0, s / top * peak)) * 32767))
        handle.writeframes(frames)
    print(f"{name:20s} {len(samples) / RATE:5.2f} sn")


def blank(seconds):
    return [0.0] * int(RATE * seconds)


def add(out, at, src, gain=1.0):
    s0 = int(at * RATE)
    for k, v in enumerate(src):
        if 0 <= s0 + k < len(out):
            out[s0 + k] += v * gain


def lowpass(src, k):
    out, y = [], 0.0
    for x in src:
        y += k * (x - y)
        out.append(y)
    return out


def highpass(src, k):
    low = lowpass(src, k)
    return [a - b for a, b in zip(src, low)]


def noise(n, rng):
    return [rng.uniform(-1, 1) for _ in range(n)]


def ring(freqs, seconds, decay, rng=None, hit=0.0):
    """Çınlayan kipler (cam, metal, zil) + isteğe bağlı vuruş gürültüsü."""
    n = int(RATE * seconds)
    out = []
    for i in range(n):
        t = i / RATE
        v = sum(a * math.sin(TAU * f * t) for f, a in freqs) * math.exp(-t * decay)
        if rng and hit:
            v += rng.uniform(-1, 1) * math.exp(-t * 600) * hit
        out.append(v)
    return out


def thump(seconds, freq, decay, rng, grit=0.3, drop=0.5):
    """Tok vuruş: düşen perdeli sinüs + kısa gürültü."""
    n = int(RATE * seconds)
    out, ph = [], 0.0
    for i in range(n):
        t = i / RATE
        f = freq * (1 + drop * math.exp(-t * 40))
        ph += TAU * f / RATE
        out.append(math.sin(ph) * math.exp(-t * decay) + rng.uniform(-1, 1) * math.exp(-t * 120) * grit)
    return out


# ---------------------------------------------------------------- ortam

def ambience():
    """8 sn döngü: lav uğultusu, kabarcık patlamaları, uzak ateş çıtırtısı.
    Baş ve son çapraz kararır, döngü dikişsiz."""
    rng = random.Random(1)
    seconds, fade = 8.0, 1.0
    n = int(RATE * (seconds + fade))
    rumble = lowpass(lowpass(noise(n, rng), 0.01), 0.02)
    out = []
    for i, r in enumerate(rumble):
        t = i / RATE
        swell = 0.75 + 0.25 * math.sin(TAU * t / 4.5)
        out.append(r * 9.0 * swell + math.sin(TAU * 41 * t) * 0.04 * swell)
    for _ in range(26):  # lav kabarcıkları: yükselen perdeli kısa "blup"
        at = rng.uniform(0, seconds + fade - 0.3)
        f0 = rng.uniform(70, 160)
        blup, ph = [], 0.0
        for k in range(int(RATE * 0.18)):
            t = k / RATE
            ph += TAU * f0 * (1 + t * 6) / RATE
            blup.append(math.sin(ph) * math.sin(math.pi * t / 0.18) ** 2)
        add(out, at, blup, rng.uniform(0.05, 0.16))
    crackle = highpass(noise(n, rng), 0.3)
    for i in range(n):
        if rng.random() < 0.0009:
            for k in range(rng.randint(20, 90)):
                if i + k < n:
                    out[i + k] += crackle[i + k] * 0.25 * math.exp(-k / 25)
    body = out[: int(RATE * seconds)]
    tail = out[int(RATE * seconds):]
    for k, v in enumerate(tail):
        w = k / len(tail)
        body[k] = body[k] * w + v * (1 - w)
    return body


# ---------------------------------------------------------------- oyuncu

def step(seed):
    """Tahta döşemede ayak sesi: tok vuruş + hafif gıcırtı."""
    rng = random.Random(seed)
    out = thump(0.22, rng.uniform(85, 110), 28, rng, grit=0.35, drop=0.8)
    creak, ph = [], 0.0
    f = rng.uniform(380, 520)
    for k in range(int(RATE * 0.12)):
        t = k / RATE
        ph += TAU * f * (1 + 0.04 * math.sin(TAU * 31 * t)) / RATE
        creak.append((1 if math.sin(ph) > 0 else -1) * math.sin(math.pi * t / 0.12) * 0.05)
    add(out, 0.03, lowpass(creak, 0.25))
    return out


def pickup():
    """Cam kavanoz tezgâhtan kalkar: tıkırtı ve kısa cam çınlaması."""
    rng = random.Random(3)
    out = blank(0.4)
    add(out, 0.0, ring(((2650, 1.0), (4180, 0.6), (6230, 0.3)), 0.35, 18, rng, hit=0.5), 0.6)
    add(out, 0.05, ring(((3120, 0.6), (5010, 0.3)), 0.3, 22), 0.25)
    return out


def putback():
    rng = random.Random(4)
    out = thump(0.18, 180, 35, rng, grit=0.5, drop=0.3)
    add(out, 0.0, ring(((2300, 0.6), (3700, 0.3)), 0.15, 40), 0.25)
    return out


def sale():
    """Yazar kasa: üç tuş, çekmece kayışı, zil "ka-ching", bozuk para."""
    rng = random.Random(5)
    out = blank(1.2)
    for k, at in enumerate((0.0, 0.07, 0.15)):  # tuşlar
        add(out, at, thump(0.05, 900 + k * 80, 120, rng, grit=0.8, drop=0.1), 0.35)
    slide = lowpass(noise(int(RATE * 0.16), rng), 0.25)  # çekmece
    add(out, 0.22, [v * math.sin(math.pi * k / len(slide)) for k, v in enumerate(slide)], 0.6)
    add(out, 0.36, thump(0.12, 120, 40, rng, grit=0.6), 0.5)  # çekmece durur
    add(out, 0.36, ring(((2093, 1.0), (2637, 0.8), (4186, 0.4), (5274, 0.2)), 0.8, 5), 0.55)  # zil
    for k in range(5):  # bozuk paralar
        add(out, 0.45 + k * 0.05 + rng.uniform(0, 0.02), ring(((rng.uniform(5200, 6800), 1.0), (rng.uniform(7600, 8800), 0.5)), 0.12, 35), 0.12)
    return out


def wrong():
    """Ters bir "ı-ıh": iki kısa, kirli alçak vızıltı."""
    out = blank(0.45)
    for k, f in enumerate((150, 120)):
        n = int(RATE * 0.16)
        buzz, ph = [], 0.0
        for i in range(n):
            t = i / RATE
            ph += TAU * f / RATE
            saw = (ph / TAU) % 1.0 * 2 - 1
            buzz.append(saw * math.sin(math.pi * t / 0.16))
        add(out, k * 0.2, lowpass(buzz, 0.2), 0.6)
    return out


def tick():
    rng = random.Random(8)
    return thump(0.06, 1500, 90, rng, grit=0.7, drop=0.0)


def day_end():
    """Uzak, derin cehennem gongu."""
    rng = random.Random(9)
    out = ring(((62, 1.0), (93, 0.7), (151, 0.5), (233, 0.35), (347, 0.2)), 4.5, 0.9, rng, hit=0.4)
    for i in range(len(out)):
        t = i / RATE
        out[i] *= 1 + 0.15 * math.sin(TAU * 4.3 * t)
    return out


def customer_step(seed):
    """Müşterinin ağır adımı: daha alçak ve tok, taşta."""
    rng = random.Random(seed)
    return thump(0.3, rng.uniform(55, 70), 18, rng, grit=0.25, drop=1.2)


# ---------------------------------------------------------------- sesler

def growl(seconds, pitch, rng, rough=0.5, glide=0.0, vib=5.0, formants=(500, 1200)):
    """İblis sesi: testere dalga, titreşimli perde, iki biçimleyici rezonans,
    hırıltı için genlik pürüzü."""
    n = int(RATE * seconds)
    raw, ph = [], 0.0
    jitter = lowpass(noise(n, rng), 0.02)
    for i in range(n):
        t = i / RATE
        f = pitch * (1 + glide * t / seconds) * (1 + 0.03 * math.sin(TAU * vib * t)) * (1 + jitter[i] * 0.6)
        ph += TAU * f / RATE
        saw = (ph / TAU) % 1.0 * 2 - 1
        grit = 1 + rough * jitter[i] * 8
        raw.append(saw * grit)
    out = [0.0] * n
    for fc in formants:  # ikinci dereceden rezonans süzgeci
        r = 0.985
        c = 2 * r * math.cos(TAU * fc / RATE)
        y1 = y2 = 0.0
        for i, x in enumerate(raw):
            y = x * (1 - r) + c * y1 - r * r * y2
            y2, y1 = y1, y
            out[i] += y
    env = []
    for i in range(n):
        t = i / RATE
        env.append(min(1.0, t / 0.04) * min(1.0, (seconds - t) / 0.12))
    return [v * e for v, e in zip(out, env)]


def syllables(count, pitch, rng, formants=None, **kw):
    """Anlaşılmaz konuşma: birkaç hece, perde ve biçimleyiciler hecede değişir.
    `formants` verilirse heceler o iki rezonansın çevresinde dolaşır (ses rengi)."""
    out = blank(count * 0.2 + 0.3)
    at = 0.0
    c1, c2 = formants or (550, 1300)
    for _ in range(count):
        length = rng.uniform(0.12, 0.24)
        f1 = c1 * rng.uniform(0.75, 1.3)
        f2 = c2 * rng.uniform(0.7, 1.3)
        add(out, at, growl(length, pitch * rng.uniform(0.85, 1.2), rng, formants=(f1, f2), **kw))
        at += length + rng.uniform(0.02, 0.06)
    return out[: int(RATE * (at + 0.15))]


def gurgle(seconds, pitch, rng, bubbles=14):
    """Çok gözlünün ıslak gurultusu: alçak ses + hızlı kabarcıklar."""
    out = growl(seconds, pitch, rng, rough=0.9, vib=11, formants=(260, 700))
    for _ in range(bubbles):
        at = rng.uniform(0, seconds - 0.08)
        f0 = rng.uniform(180, 420)
        blip = [math.sin(TAU * f0 * (1 + k / RATE * 10) * k / RATE) * math.sin(math.pi * k / (RATE * 0.06)) for k in range(int(RATE * 0.06))]
        add(out, at, blip, 0.4)
    return out


def whisper(seconds, rng, words=3):
    """Kukuletalının fısıltısı: biçimlenmiş gürültü heceleri."""
    out = blank(seconds)
    at = 0.05
    for _ in range(words):
        length = rng.uniform(0.18, 0.35)
        n = int(RATE * length)
        hiss = highpass(noise(n, rng), 0.15)
        fc = rng.uniform(1800, 3200)
        r, c = 0.97, 2 * 0.97 * math.cos(TAU * fc / RATE)
        y1 = y2 = 0.0
        word = []
        for i, x in enumerate(hiss):
            y = x * 0.08 + c * y1 - r * r * y2
            y2, y1 = y1, y
            word.append((y + x * 0.15) * math.sin(math.pi * i / n) ** 1.5)
        add(out, at, word)
        at += length + rng.uniform(0.05, 0.12)
        if at > seconds - 0.2:
            break
    return out


def rattle(seconds, rng, clicks=18):
    """Kemik takırtısı: sık, kuru tıkırtılar."""
    out = blank(seconds)
    for _ in range(clicks):
        f = rng.uniform(1800, 3200)
        add(out, rng.uniform(0, seconds - 0.05), ring(((f, 1.0), (f * 1.6, 0.4)), 0.05, 90, rng, hit=0.6), rng.uniform(0.2, 0.5))
    return out


def hollow(count, pitch, rng):
    """İskeletin boş, rüzgârlı sesi + takırtı."""
    out = syllables(count, pitch, rng, rough=0.2, vib=3)
    air = lowpass(highpass(noise(len(out), rng), 0.2), 0.4)
    out = [v * 0.6 + a * 0.5 * min(1.0, abs(v) * 4) for v, a in zip(out, air)]
    add(out, 0.0, rattle(len(out) / RATE, rng, clicks=10), 0.5)
    return out


def burp(seconds, rng):
    """Uzun, titrek, alçak geğirme."""
    return growl(seconds, 48, rng, rough=1.2, glide=-0.4, vib=18, formants=(220, 520))


def voices():
    rng = random.Random(21)
    yield "red_ask.wav", syllables(5, 95, rng, rough=0.5)
    yield "red_happy.wav", syllables(3, 115, rng, rough=0.3, glide=0.3)  # kısa "hah"
    yield "red_angry.wav", syllables(4, 80, rng, rough=1.0, glide=-0.3)
    yield "eye_ask.wav", gurgle(0.9, 70, rng)
    yield "eye_happy.wav", gurgle(0.6, 95, rng, bubbles=20)
    yield "eye_angry.wav", gurgle(1.0, 55, rng, bubbles=6)
    yield "hood_ask.wav", whisper(1.0, rng, words=2)
    yield "hood_happy.wav", whisper(0.6, rng, words=1)
    yield "hood_angry.wav", whisper(1.2, rng, words=3)
    yield "imp_ask.wav", syllables(6, 260, rng, rough=0.2, vib=9)
    yield "imp_happy.wav", syllables(4, 330, rng, rough=0.1, glide=0.5, vib=12)  # kıkırdama
    yield "imp_angry.wav", syllables(5, 230, rng, rough=0.6, glide=0.3)
    yield "acct_ask.wav", syllables(6, 135, rng, rough=0.05, vib=1.5, formants=(700, 2100))
    yield "acct_happy.wav", syllables(3, 140, rng, rough=0.05, vib=1.5, formants=(650, 1900))
    yield "acct_angry.wav", syllables(5, 125, rng, rough=0.15, glide=-0.15, vib=1.5, formants=(750, 2200))
    yield "skel_ask.wav", hollow(4, 120, rng)
    yield "skel_happy.wav", rattle(0.6, rng, clicks=24)
    yield "skel_angry.wav", hollow(3, 100, rng)
    glut_ask = syllables(4, 70, rng, rough=0.7, formants=(300, 800))
    yield "glut_ask.wav", glut_ask
    yield "glut_happy.wav", burp(1.1, rng)
    yield "glut_angry.wav", syllables(4, 60, rng, rough=1.1, glide=-0.3, formants=(280, 700))


# ---------------------------------------------------------------- müzik
# Üç dikişsiz döngü; oyun seslerini oyun içinde karıştırır (src/sound.rs):
# music (hep), tension (son saniyeler, hırsız), moon (Kızıl Ay günü).

def note(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def loop_freq(f, seconds):
    """Döngü süresinde tam tur atan en yakın frekans: başa sarınca tık olmaz."""
    return round(f * seconds) / seconds


def add_wrap(out, at, src, gain=1.0):
    """Döngünün sonundan taşan kuyruk başa sarar: dikiş olmaz."""
    n = len(out)
    s0 = int(at * RATE)
    for k, v in enumerate(src):
        out[(s0 + k) % n] += v * gain


def biquad_bp(src, freq, q):
    """Bant geçiren süzgeç (RBJ); ünlü formantları için."""
    w = TAU * freq / RATE
    alpha = math.sin(w) / (2 * q)
    b0, b2 = alpha, -alpha
    a0, a1, a2 = 1 + alpha, -2 * math.cos(w), 1 - alpha
    x1 = x2 = y1 = y2 = 0.0
    out = []
    for x in src:
        y = (b0 * x + b2 * x2 - a1 * y1 - a2 * y2) / a0
        x2, x1, y2, y1 = x1, x, y1, y
        out.append(y)
    return out


def pad(freqs, seconds, rng, detune=0.004, bright=0.08):
    """Yavaş açılıp kapanan org/yaylı yastığı: hafif kaydırılmış testere dalgalar."""
    n = int(RATE * seconds)
    out = [0.0] * n
    for f in freqs:
        for d in (-detune, 0.0, detune):
            ph = rng.random()
            step = f * (1 + d) / RATE
            for i in range(n):
                ph = (ph + step) % 1.0
                out[i] += (2 * ph - 1)
    out = lowpass(lowpass(out, bright), bright * 1.5)
    for i in range(n):
        out[i] *= math.sin(math.pi * i / n) ** 2  # yavaş giriş ve çıkış
    return out


def music():
    """32 sn döngü, Frig re: bas re borusu, iki ölçüde bir değişen koyu
    akorlar (Rem, Mi♭, Rem, Do), arada uzak çan notaları."""
    rng = random.Random(21)
    seconds = 32.0
    out = [0.0] * int(RATE * seconds)
    # bas boru: dalgalanan re
    low, mid = loop_freq(note(26), seconds), loop_freq(note(38), seconds)
    for i in range(len(out)):
        t = i / RATE
        out[i] += math.sin(TAU * low * t) * 0.5 * (0.8 + 0.2 * math.sin(TAU * t / 16))
        out[i] += math.sin(TAU * mid * t) * 0.12
    chords = [(50, 53, 57), (51, 55, 58), (50, 53, 57), (48, 52, 55)]
    for k, chord in enumerate(chords):
        # her akor 12 sn çalar, 8 sn arayla: komşular üst üste biner
        add_wrap(out, k * 8.0 - 2.0, pad([note(m) for m in chord], 12.0, rng), 0.22)
    bells = [(3.0, 74), (11.0, 75), (19.0, 74), (26.5, 69), (29.0, 70)]
    for at, m in bells:
        f = note(m)
        b = ring(((f, 1.0), (f * 2.76, 0.35), (f * 5.4, 0.12)), 5.0, 0.9)
        add_wrap(out, at, b, 0.10)
    return out


def tension():
    """4 sn döngü, dakikada 90: kalp atışı (lub-dub) ve titreyen yüksek yaylı."""
    rng = random.Random(22)
    seconds = 4.0
    out = [0.0] * int(RATE * seconds)
    beat = 60 / 90
    k = 0
    while k * beat < seconds - 1e-6:
        at = k * beat
        add_wrap(out, at, thump(0.35, 48, 14, rng, grit=0.05, drop=0.8), 1.0)
        add_wrap(out, at + 0.16, thump(0.3, 42, 16, rng, grit=0.04, drop=0.6), 0.7)
        k += 1
    n = len(out)
    hi, hi2 = loop_freq(note(86), seconds), loop_freq(note(87), seconds)
    for i in range(n):
        t = i / RATE
        trem = 0.5 + 0.5 * math.sin(TAU * 6.0 * t)  # 6 Hz, 4 sn'de tam 24 tur
        out[i] += (math.sin(TAU * hi * t) + 0.6 * math.sin(TAU * hi2 * t)) * 0.07 * trem
    return out


def moon():
    """16 sn döngü: Kızıl Ay korosu. Testere kaynak, "aa" ve "oo" formantları,
    yavaş yükselip inen ünlüler."""
    rng = random.Random(23)
    seconds = 16.0
    out = [0.0] * int(RATE * seconds)
    for k, (chord, vowel) in enumerate([((45, 52, 57), (800, 1150)), ((46, 53, 58), (450, 800))]):
        src = pad([note(m) for m in chord], 10.0, rng, detune=0.006, bright=0.5)
        sung = [a + b for a, b in zip(biquad_bp(src, vowel[0], 4), biquad_bp(src, vowel[1], 5))]
        add_wrap(out, k * 8.0 - 1.0, sung, 1.0)
    # uzaktan damlayan kan
    for _ in range(10):
        at = rng.uniform(0, seconds)
        add_wrap(out, at, ring(((rng.uniform(900, 1400), 1.0),), 0.25, 18), 0.15)
    return out


def main():
    write("ambience.wav", ambience(), peak=0.7)
    for k in range(4):
        write(f"step{k}.wav", step(30 + k), peak=0.6)
    for k in range(2):
        write(f"cstep{k}.wav", customer_step(40 + k), peak=0.7)
    write("pickup.wav", pickup(), peak=0.6)
    write("putback.wav", putback(), peak=0.55)
    write("sale.wav", sale(), peak=0.8)
    write("wrong.wav", wrong(), peak=0.6)
    write("tick.wav", tick(), peak=0.5)
    write("day_end.wav", day_end(), peak=0.85)
    for name, samples in voices():
        write(name, samples, peak=0.8)
    write("music.wav", music(), peak=0.7)
    write("tension.wav", tension(), peak=0.7)
    write("moon.wav", moon(), peak=0.7)


if __name__ == "__main__":
    main()
