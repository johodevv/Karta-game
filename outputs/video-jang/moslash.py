# Bitta yaxlit ovoz yozuvi (kim yoki nima o'qigan bo'lsa ham) ichidan ssenariy so'zlarini topadi.
# as/bin/python moslash.py ovoz.wav -> yaxlit.json {f, d, lines:{gap:[[so'z, boshi, oxiri, topildimi]...]}, tartib}
import json, os, re, sys, numpy as np, librosa
from faster_whisper import WhisperModel
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
try: from lines import L
except ImportError: from ovoz_matn import L
SR = 16000; f = sys.argv[1]; out = sys.argv[2] if len(sys.argv) > 2 else "yaxlit.json"
NUM = {"15": "o'n besh", "15.": "o'n besh", "5": "besh", "1": "bir", "100": "yuz", "1000000": "bir million", "1.000.000": "bir million", "1000": "ming", "100000": "yuz ming", "100.000": "yuz ming", "30": "o'ttiz", "7": "yetti"}
def nz(s):
    s = s.lower().strip(" .,!?\"-—"); s = NUM.get(s, s)
    for a in "‘’ʻʼ`": s = s.replace(a, "'")
    return re.sub(r"[^a-z' ]", "", s).strip()
want = [(k, w) for k, t in L.items() for w in t.split()]
a, _ = librosa.load(f, sr=SR, mono=True); a = a / max(1e-6, np.abs(a).max()) * .9
m = WhisperModel(os.path.join(os.path.dirname(os.path.abspath(__file__)), "asr"), device="cpu", compute_type="int8", cpu_threads=int(os.environ.get("TH", "4")))
def hear(x, t0=0., pad=.3):
    d = len(x) / SR; p = np.concatenate([np.zeros(int(pad * SR)), x, np.zeros(int(.15 * SR))]).astype("f4"); r = []
    # temperature=0 va chegaralarsiz: jimlikda qayta-qayta o'qib, o'zidan so'z to'qimasin
    seg, _ = m.transcribe(p, language="uz", beam_size=4, temperature=0., condition_on_previous_text=False, vad_filter=False, word_timestamps=True,
                          no_repeat_ngram_size=4, compression_ratio_threshold=None, log_prob_threshold=None, no_speech_threshold=None, max_new_tokens=min(400, int(30 + min(d, 30) * 11)))
    G = [] # bo'shliqsiz boshlangan parcha oldingi so'zning davomi: "zo" + "'r"
    for s in seg:
        for w in s.words:
            if re.match(r"\W*(musiqa|♪)", w.word.lower()): continue # jimlikda chiqadigan belgi
            if G and not w.word.startswith(" "): G[-1][0] += w.word; G[-1][2] = w.end
            else: G.append([w.word, w.start, w.end])
    for q, u, v in G:
        u, v = u - pad + t0, v - pad + t0
        if u > t0 + d + .05: continue
        z = nz(q).split() # "bir million" bo'linadi
        for i, k in enumerate(z): r.append((k, u + (v - u) * i / len(z), u + (v - u) * (i + 1) / len(z)))
    return r
def fit(W, H):
    # Harfma-harf moslashtirish: "bu rayoqidurak" ham "bura yoki durak" bo'lib topiladi. -> [(boshi, oxiri) yoki None]
    X = [(c, i, n, len(q)) for i, w in enumerate(W) for q in [nz(w).replace("'", "").replace(" ", "")] for n, c in enumerate(q)]
    Y = [(c, u + (v - u) * n / len(q), u + (v - u) * (n + 1) / len(q)) for q, u, v in ((q.replace("'", ""), u, v) for q, u, v in H) for n, c in enumerate(q)]
    n, k = len(X), len(Y); D = np.zeros((n + 1, k + 1)); D[:, 0] = -.35 * np.arange(n + 1); D[0] = -.35 * np.arange(k + 1); B = np.zeros((n + 1, k + 1), int); near = {"ao", "oa", "ou", "uo", "ie", "ei", "iy", "yi", "gk", "kg", "qk", "kq", "bp", "pb", "dt", "td", "xh", "hx", "gq", "qg", "vb", "bv"}
    for i in range(1, n + 1):
        for j in range(1, k + 1):
            x, y = X[i - 1][0], Y[j - 1][0]; c = (D[i - 1, j - 1] + (1 if x == y else .2 if x + y in near else -.5), D[i - 1, j] - .35, D[i, j - 1] - .35); B[i, j] = int(np.argmax(c)); D[i, j] = max(c)
    G = {}; i, j = n, k
    while i and j:
        if B[i, j] == 0:
            x, y = X[i - 1], Y[j - 1]
            if x[0] == y[0] or x[0] + y[0] in near: G.setdefault(x[1], []).insert(0, (x[2], x[3], y[1], y[2]))
            i -= 1; j -= 1
        elif B[i, j] == 1: i -= 1
        else: j -= 1
    r = [None] * len(W)
    for i, g in G.items():
        if len(g) < max(1, .5 * g[0][1]): continue
        c = (g[-1][3] - g[0][2]) / max(1, g[-1][0] - g[0][0] + 1); c = min(c, .12); r[i] = (max(0., g[0][2] - g[0][0] * c), g[-1][3] + (g[0][1] - 1 - g[-1][0]) * c)
    return r
# energiya: gap bo'lgan joylar
h = SR // 100; e = np.array([np.sqrt((a[i:i + 2 * h] ** 2).mean()) for i in range(0, len(a) - h, h)]); db = 20 * np.log10(e + 1e-6); lo = np.percentile(db, 5); hi = np.percentile(db, 95); th = max(hi - 32, min(lo + 10, hi - 18)); on = db > th
def quiet(t0, t1): # [t0,t1] ichidagi eng uzun jimlikning o'rtasi
    i, j = max(0, int(t0 * 100)), min(len(on), int(t1 * 100)); best = (0, (t0 + t1) / 2); c = 0
    for x in range(i, j):
        c = 0 if on[x] else c + 1
        if c > best[0]: best = (c, (x - c / 2 + .5) / 100)
    return best[1], best[0] / 100
H = []; t0 = 0. # uzun yozuv eng uzun pauzalardan bo'linadi: 30 soniyalik oyna chetida vaqtlar adashmasin
while t0 < len(a) / SR - .3:
    t1 = len(a) / SR if len(a) / SR - t0 < 26 else quiet(t0 + 14, t0 + 25)[0]; H += hear(a[int(t0 * SR):int(t1 * SR)], t0); t0 = t1
r = fit([w for _, w in want], H); order = list(L); at = {}
for (k, _), j in zip(want, r):
    if j is not None: at.setdefault(k, []).append(j)
miss = [k for k in order if k not in at]
if miss: print("TOPILMADI:", miss)
# gaplar orasidagi chegaralar, keyin har bir gap alohida aniqroq tinglanadi
ks = [k for k in order if k in at]; cut = [0.]
for x, y in zip(ks, ks[1:]): # chegara: oldingi gapning oxirgi so'zi bilan keyingisining birinchi so'zi orasi
    u, v = max(z[1] for z in at[x]), min(z[0] for z in at[y]); v = max(v, u + .02); q, n = quiet(u - .08, v + .12)
    if n < .03: i, j = int((u - .1) * 100), int((v + .1) * 100); q = (i + int(np.argmin(np.convolve(e[i:j], np.ones(3) / 3, "same")))) / 100
    cut.append(max(q, cut[-1] + .05))
cut.append(len(a) / SR); R = {}
grp = []; # qisqa gaplar 9 soniyagacha birlashtirib tinglanadi
for i in range(len(ks)):
    if grp and cut[i + 1] - cut[grp[-1][0]] <= 9: grp[-1].append(i)
    else: grp.append([i])
T2 = {}
for g in grp:
    s = a[int(cut[g[0]] * SR):int(cut[g[-1] + 1] * SR)]; s = s / max(1e-6, np.abs(s).max()) * .9; h2 = hear(s, cut[g[0]]); W = [(k, w) for k in (ks[i] for i in g) for w in L[k].split()]
    for (k, w), j in zip(W, fit([w for _, w in W], h2)): T2.setdefault(k, []).append((w, j))
    print("  eshitildi:", " ".join(z[0] for z in h2), flush=True)
for i, k in enumerate(ks):
    t0, t1 = cut[i], cut[i + 1]; lit = np.where(on[int(t0 * 100):int(t1 * 100)])[0]; s0, s1 = (t0 + lit[0] / 100, t0 + (lit[-1] + 1) / 100) if len(lit) else (t0, t1)
    P = [[w, q[0], q[1], 1] if q is not None else [w, None, None, 0] for w, q in T2[k]]
    if P[0][1] is None or abs(P[0][1] - s0) > .06: P[0][1] = s0
    if P[-1][2] is None or P[-1][2] > s1 or P[-1][2] < s1 - .5: P[-1][2] = s1
    n = 0 # topilmagan so'zlar qo'shnilari orasida harf soniga qarab joylashadi
    while n < len(P):
        if P[n][1] is None:
            q = n
            while q < len(P) and P[q][1] is None: q += 1
            u = P[n - 1][2] if n else s0; u = u if u is not None else P[n - 1][1] + .2; v = P[q][1] if q < len(P) else s1; L_ = [len(z[0]) for z in P[n:q]]; c = 0
            for z, l in zip(P[n:q], L_): z[1] = u + (v - u) * c / sum(L_); c += l; z[2] = u + (v - u) * c / sum(L_)
            n = q
        else: n += 1
    for x, y in zip(P, P[1:]): # so'z boshi jimlikka tushgan bo'lsa, jimlik oxiriga suriladi
        i = int(y[1] * 100); lim = int((y[2] if y[2] else y[1] + .3) * 100) - 3; q = next((z for z in range(max(0, i - 5), min(len(on), i + 9)) if not on[z:z + 10].any()), None)
        if q is not None:
            z = q
            while z < len(on) and not on[z]: z += 1
            if z <= max(lim, i + 30): y[1] = z / 100; x[2] = min(x[2] or 9e9, q / 100)
    for x, y in zip(P, P[1:]):
        if x[2] is None or x[2] > y[1]: x[2] = y[1]
        if y[1] < x[1]: y[1] = x[1] + .05
    R[k] = [[w, round(float(u), 3), round(float(v), 3), o] for w, u, v, o in P]
    print(f"{k:6s} {s0:6.2f}-{s1:6.2f} so'z {sum(z[3] for z in P)}/{len(P)}", flush=True)
json.dump(dict(f=os.path.abspath(f), d=len(a) / SR, lines=R, miss=miss), open(out, "w"), ensure_ascii=False, indent=0)
print("so'z:", sum(len(v) for v in R.values()), "topildi:", sum(z[3] for v in R.values() for z in v))
