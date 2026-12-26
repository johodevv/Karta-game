# O'z musiqamiz: karnay-surnay va doyra uslubidagi zamonaviy bit, 128 BPM. Hammasi noldan sintez qilinadi.
import numpy as np, wave, json, math
Q=json.load(open('cues.json')); W=Q['w']; SR=48000; N=int(round(Q['fin']*30))*SR//30; rng=np.random.default_rng(7)
mus=np.zeros((N+SR*2,2)); fx=np.zeros((N+SR*2,2))
def put(b,x,t,g=1,p=0):
    i=int(t*SR)
    if i<0: x=x[-i:]; i=0
    n=min(len(x),len(b)-i)
    if n>0: b[i:i+n,0]+=x[:n]*g*np.cos((p+1)*np.pi/4)*1.414; b[i:i+n,1]+=x[:n]*g*np.sin((p+1)*np.pi/4)*1.414
T=lambda d: np.arange(int(d*SR))/SR
def bp(x,lo,hi):
    F=np.fft.rfft(x); f=np.fft.rfftfreq(len(x),1/SR); m=1/(1+(lo/np.maximum(f,1))**6)*1/(1+(f/hi)**6); return np.fft.irfft(F*m,len(x))
noise=lambda d: rng.standard_normal(int(d*SR))
def kick(): t=T(.34); return np.tanh(2.2*np.sin(2*np.pi*(48*t+ (150-48)*.035*(1-np.exp(-t/.035))))*np.exp(-t/.13))*.95
def dum(): t=T(.4); return np.sin(2*np.pi*(82*t+60*.03*(1-np.exp(-t/.03))))*np.exp(-t/.15)+.25*bp(noise(.4),200,1400)*np.exp(-t/.02)
def tak(f=1): t=T(.16); return .55*bp(noise(.16),900*f,4200*f)*np.exp(-t/.022)+.35*np.sin(2*np.pi*430*f*t)*np.exp(-t/.03)
def jing(): t=T(.14); return sum(np.sin(2*np.pi*f*t) for f in (5200,6830,8110,9370))*.06*np.exp(-t/.05)+bp(noise(.14),6000,13000)*.12*np.exp(-t/.03)
def clap(): t=T(.24); e=sum(np.where(t>=d,np.exp(-(t-d)/.012),0) for d in (0,.011,.022))+np.exp(-t/.07)*.6; return bp(noise(.24),900,6500)*e*.32
def hat(d=.04): t=T(.12); return bp(noise(.12),7500,16000)*np.exp(-t/d)*.2
K,D,TK,TK2,J,C,HH,HO=kick(),dum(),tak(),tak(1.25),jing(),clap(),hat(),hat(.09)
m2f=lambda m:440*2**((m-69)/12)
def reed(m,d,bend=0): # surnayga o'xshash
    t=T(d+.06); f=m2f(m)*(1+.006*np.sin(2*np.pi*5.8*t)*np.clip((t-.09)/.12,0,1)-.045*bend*np.exp(-t/.035)); ph=2*np.pi*np.cumsum(f)/SR; x=sum(np.sin(k*ph)*a for k,a in enumerate((.6,.9,1,.75,.6,.42,.3,.2,.13,.08),1)); e=np.clip(t/.012,0,1)*np.clip((d+.05-t)/.05,0,1); return np.tanh(x*.5)*e*(.92+.08*np.sin(2*np.pi*5.8*t))
def karnay(m,d): t=T(d+.1); f=m2f(m); ph=2*np.pi*f*t; b=np.clip(t/.09,0,1); x=sum(np.sin(k*ph+.2*k)*np.exp(-k*(.34-.16*b)) for k in range(1,14)); return np.tanh(x*.9)*np.clip(t/.03,0,1)*np.clip((d+.09-t)/.09,0,1)
def bass(m,d): t=T(d+.03); ph=2*np.pi*m2f(m)*t; return np.tanh(1.6*np.sin(ph)+.5*np.sin(2*ph))*np.clip(t/.006,0,1)*np.clip((d+.03-t)/.03,0,1)*np.exp(-t/.9)
def pluck(m,d=.5): # rubobga o'xshash (Karplus-Strong)
    n=int(SR/m2f(m)); b=bp(rng.standard_normal(max(n,8)*4),80,6500)[:n]; b/=np.abs(b).max()+1e-9; L=int(d*SR); o=np.zeros(L)
    for i in range(0,L,n):
        k=min(n,L-i); o[i:i+k]=b[:k]; b=.996*(.55*b+.45*np.roll(b,1))
    return o*np.clip((d-T(d)[:L])/.05,0,1)
def pad(ms,d): t=T(d); x=sum(np.sin(2*np.pi*m2f(m)*q*t+q)*a for m in ms for q,a in ((1,.5),(1.004,.5),(2,.18))); return x*np.clip(t/.08,0,1)*np.clip((d-t)/.15,0,1)
S=60/128/4 # 1/16
# ohang: Re hijoz (D Eb F# G A Bb C)
Dm=[74,75,78,79,81,82,84,86]
A=[(0,74,2),(2,75,1),(3,78,3),(6,79,1),(7,78,1),(8,81,4),(12,79,1),(13,78,1),(14,75,2)]
B=[(0,82,2),(2,81,1),(3,79,3),(6,78,1),(7,79,1),(8,78,2),(10,75,2),(12,74,4)]
C1=[(0,86,2),(2,84,1),(3,82,3),(6,81,1),(7,82,1),(8,81,3),(11,79,1),(12,78,2),(14,79,2)]
bs=[38,38,43,45]
def bar(t0,lvl,mel=None,root=38,oct=0):
    for s in range(16):
        t=t0+s*S
        if lvl>=2 and s%4==0: put(mus,K,t,.85)
        if lvl>=1:
            if s in (0,6,8): put(mus,D,t,.55,-.15)
            if s in (3,4,10,12,14): put(mus,TK,t,.5,.25)
            if s in (7,11,15): put(mus,TK2,t,.32,.35)
            if s%2==0: put(mus,J,t,.55,-.4)
        if lvl>=2 and s in (4,12): put(mus,C,t,.75)
        if lvl>=2 and s%4==2: put(mus,HO,t,.8,.2)
        if lvl>=3: put(mus,HH,t,.5,-.2)
        if lvl>=2 and s in (0,3,6,10,12,14): put(mus,bass(root-(0 if s!=14 else 2),S*(2.4 if s in(0,6) else 1.5)),t,.42)
        if lvl>=1 and s in (0,3,6,8,11,14): put(mus,pluck(root+24+[0,7,12,7,4,0][(s//2)%6],.45),t,.3,-.35)
    if lvl>=2: put(mus,pad([root+12,root+19,root+16],16*S),t0,.05)
    for s,m,d in (mel or []): put(mus,reed(m+oct,d*S*.95,1),t0+s*S,.17,.1); put(mus,pluck(m+oct,.4),t0+s*S,.2,-.2)
# tuzilishi: "Viloyatlar jangi"gacha taranglik, keyin to'liq kuch
B4=16*S; T0=Q["title"]
put(mus,pad([38,45,50],T0),0,.08)
for z in np.arange(0,T0-.02,8*S): put(mus,D,z,.7); put(mus,karnay(38,.3),z,.12)
n=int(T0/S)
for i in range(n):
    z=T0-(n-i)*S; g=(i/n)**1.6
    put(mus,HH,z,.25+.5*g,(-1)**i*.3)
    if i%4==2 or g>.55: put(mus,TK if i%2 else TK2,z,.15+.5*g,.2)
def riser(d):
    t=T(d); f=220*2**(t/d*2); return (np.sign(np.sin(2*np.pi*np.cumsum(f)/SR))*.12+bp(noise(d),1500,9000)*.35)*(t/d)**2
put(mus,riser(1.6),T0-1.6,.35)
for m,g in ((38,.34),(50,.28),(57,.2),(62,.14)): put(mus,karnay(m,1.2),T0,g)
END=Q["fin"]; nb=int(math.ceil((END-T0)/B4)); mel=[(A,38),(B,43),(A,38),(None,45),(C1,38),(B,43),(A,38),(C1,43)]
quiet=int((Q["days"]-T0)/B4)
for b in range(nb):
    t0=T0+b*B4; m,ro=mel[b%8]
    if t0>END-.3: break
    bar(t0,2 if b==quiet else 3,None if b==quiet else m,ro)
    if b%4==3:
        for i in range(8): put(mus,TK2 if i%2 else TK,t0+(8+i)*S,.25+.05*i,.2)
for c in ("podium","gift","fight","end"):
    for m,g in ((38,.32),(50,.26),(57,.19),(62,.13)): put(mus,karnay(m,.7),Q[c],g)
cut=int((END-.42)*SR); mus[cut:]*=np.linspace(1,0,len(mus)-cut)[:,None]**8
for m,g in ((38,.4),(50,.32),(57,.22),(62,.2),(74,.1)): put(mus,karnay(m,.35),END-.42,g)
put(mus,K,END-.42,1)
# ---------- effektlar ----------
def whoosh(d=.45,up=True):
    t=T(d); x=noise(d); o=np.zeros_like(x); n=8
    for i in range(n):
        c=400*2**((i if up else n-1-i)*.55); w=np.exp(-((t/d-(i+.5)/n)/.12)**2); o+=bp(x,c*.7,c*1.6)*w
    return o/np.abs(o).max()*.6
def boom(d=1.1): t=T(d); return np.tanh(2*np.sin(2*np.pi*(34*t+70*.09*(1-np.exp(-t/.09))))*np.exp(-t/.32)+.7*bp(noise(d),60,900)*np.exp(-t/.08))
def slap(): t=T(.2); return bp(noise(.2),500,7000)*np.exp(-t/.018)+.6*np.sin(2*np.pi*170*t)*np.exp(-t/.05)
def pop(f=620): t=T(.12); return np.sin(2*np.pi*(f*t+f*.9*t*t*4))*np.exp(-t/.035)*np.clip(t/.002,0,1)
def ding(m,d=.9): t=T(d); f=m2f(m); return (np.sin(2*np.pi*f*t)+.5*np.sin(2*np.pi*2.76*f*t)*np.exp(-t/.12)+.25*np.sin(2*np.pi*5.4*f*t)*np.exp(-t/.05))*np.exp(-t/.28)
def coin(): return np.concatenate([ding(83,.075)[:3600],ding(88,.5)])
def crowd(d):
    t=T(d); o=np.zeros(len(t))
    for i in range(26):
        f0=rng.uniform(170,430); vib=1+.03*np.sin(2*np.pi*rng.uniform(4,7)*t+i)+.09*np.sin(2*np.pi*rng.uniform(.4,1.1)*t+i*2); ph=2*np.pi*np.cumsum(f0*vib)/SR; s=sum(np.sin(k*ph)/k for k in range(1,16)); g=rng.uniform(0,.35); o+=s*np.clip((t-g)/.18,0,1)*rng.uniform(.4,1)
    o=bp(o,600,1500)*1.0+bp(o,2200,3200)*.4; o/=np.abs(o).max(); n=bp(noise(d),800,5000); return (o*.7+n/np.abs(n).max()*.25)*np.clip(t/.15,0,1)*np.clip((d-t)/(d*.6),0,1)
def zap(d=.3): t=T(d); return bp(np.sign(np.sin(2*np.pi*(90+40*np.sin(60*t))*t))*(rng.random(len(t))>.35),900,9000)*np.exp(-t/.16)*.6
P=lambda x,t,g=1,p=0: put(fx,x,t,g,p)
def sub(d=.7): t=T(d); return np.sin(2*np.pi*(38*t+90*.05*(1-np.exp(-t/.05))))*np.exp(-t/.22)
def crash(d=1.3): t=T(d); return bp(noise(d),3000,15000)*np.exp(-t/.38)*.5+bp(noise(d),500,3000)*np.exp(-t/.05)*.5
def hit(t,g=1): P(boom(.9),t,.8*g); P(slap(),t,.8*g); P(crash(),t,.32*g); P(sub(),t,.5*g)
# sahna almashishi
for c in ("who","cards","title","s1","s2","s3","play","days","podium","gift","rest","fight","end"): P(whoosh(.3),Q[c]-.24,.5,(-.4 if len(c)%2 else .4))
hit(.13,1.15); P(crowd(.9),.2,.2)
for z in np.arange(Q["who"]+.15,Q["cards"]-.1,.27): P(zap(.22),z,.2,.3)
P(boom(.6),W["open"][1],.35); hit(W["open"][3],.7); P(pop(),W["karta"][0],.35); hit(W["karta"][2]); P(slap(),W["karta"][3],.6)
P(boom(.6),Q["title"]+.04,.6); hit(W["title"][1],1.15); P(crowd(1.9),W["title"][1],.4)
for i in range(14): P(pop(380+50*i),W["title"][1]+.03+i*.03,.2,(-.7+i/10))
P(pop(700),W["s12"][0],.4); P(pop(950),W["s12"][1]+.1,.7); P(ding(91,.5),W["s12"][1]+.14,.3)
ln=Q["s3"]-Q["s2"]-.35
for i in range(14): P(pop(420+45*i),Q["s2"]+.05+i/14*ln,.42,(-.5+i/13))
P(ding(93,.6),Q["s2"]+.05+ln,.3)
L1=max(.3,W["s3"][0]-Q["s3"]+.22)+Q["s3"]; P(whoosh(.24),L1-.24,.35); P(slap(),L1,.9); P(whoosh(.24),W["s3"][3]-.26,.45); hit(W["s3"][3],.9); P(crowd(1.5),W["s3"][3]+.05,.32); P(coin(),W["s3"][4],.55); P(ding(88),W["s3"][4]+.05,.3)
for i in (0,2): P(boom(.5),W["play"][i],.5); P(slap(),W["play"][i],.5)
for z in np.arange(Q["play"]+.5,Q["days"]-.2,.42): P(slap(),z,.25)
N15=W["days"][2]+.06
for i in range(1,15): P(tak(1.5),Q["days"]+(i+.5)/15*(N15-Q["days"]),.5)
hit(N15,.8); P(ding(86),N15,.35)
for i,z in enumerate((.06,.12,.18,.24,.3)): P(pop(400+90*i),Q["podium"]+z+.2,.35)
for i in range(5): P(ding(79+[0,4,7,12,16][i],.6),W["pod"][4]+i*.07+.2,.24,-.4+.2*i)
P(riser(.7),W["pod"][6]-.7,.4); hit(W["pod"][6],1.2); P(crowd(2.4),W["pod"][6],.5)
for i in range(34): P(coin(),W["pod"][6]+rng.random()*1.9,.14,rng.uniform(-.8,.8))
hit(W["gift"][2],.75); P(ding(90,1),W["gift"][2],.3); hit(W["gift"][4],.85)
for i in range(8): P(ding(74+[0,4,7,12,16,19,24,28][i],.7),W["gift"][6]+i*.055,.2,-.6+.17*i)
P(crowd(1.6),W["gift"][6],.35); hit(W["rest"][1],.9)
for i in range(22): P(coin(),W["rest"][1]+rng.random()*1.4,.13,rng.uniform(-.8,.8))
P(crowd(1.6),W["rest"][5],.35); P(boom(.6),W["rest"][5],.5); P(ding(88),W["rest"][5]+.05,.3)
hit(W["fight"][2],1.15); P(crowd(2.0),W["fight"][2],.5)
P(boom(.7),Q["end"]+.1,.5); P(ding(74),Q["end"]+.12,.25); P(pop(560),W["end"][1]+.05,.45); hit(W["end"][3],.8); P(coin(),W["end"][3]+.05,.25)
P(pop(760),W["izoh"][0],.6); P(ding(86),W["izoh"][0]+.05,.35); P(boom(.5),W["izoh"][0],.45); P(slap(),END-.42,.5); P(boom(.6),END-.42,.5)
# ---------- xona aks-sadosi va yig'ish ----------
def rev(x,d=1.1,seed=3):
    r=np.random.default_rng(seed); n=int(d*SR); o=np.zeros_like(x)
    for c in range(2):
        ir=r.standard_normal(n)*np.exp(-np.arange(n)/SR/.28); ir=bp(ir,250,6000); ir/=np.sqrt((ir**2).sum()); L=len(x)+n; o[:,c]=np.fft.irfft(np.fft.rfft(x[:,c],L)*np.fft.rfft(ir,L),L)[:len(x)]
    return o
mus+=rev(mus)*.12; fx+=rev(fx,1.3,5)*.15
# katta so'z oldidan musiqa bir lahza to'xtaydi: zarba kuchliroq seziladi
for z,d,g in ((W["pod"][6],.46,.1),(W["fight"][2],.24,.14),(W["gift"][4],.2,.25)):
    i,j,n=int((z-d)*SR),int((z-.012)*SR),int(.03*SR); q=np.ones(j-i)*g; q[:n]=np.linspace(1,g,n); mus[i:j]*=q[:,None]
if W["pod"][0]-Q["podium"]>.3: # sovrin oldidagi hayajonli nafas eshitilsin
    i,j,n=int((Q["podium"]+.1)*SR),int((W["pod"][0]-.02)*SR),int(.05*SR); q=np.ones(j-i)*.5; q[:n]=np.linspace(1,.5,n); q[-n:]=np.linspace(.5,1,n); mus[i:j]*=q[:,None]; fx[i:j]*=q[:,None]
def save(n,x):
    x=x[:N].copy(); f=int(.03*SR); x[-f:]*=np.linspace(1,0,f)[:,None]
    with wave.open(n,"wb") as w: w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes((np.clip(x,-1,1)*32767).astype("<i2").tobytes())
pk=np.abs(mus).max(); np.savez("stems.npz",mus=(mus[:N]/pk).astype("f4"),fx=(fx[:N]/np.abs(fx).max()).astype("f4")); print("cho'qqi",pk,np.abs(fx).max())

# ---------- ovoz bilan qo'shish ----------
v=np.load("ovoz.npy").astype(float)[:N]; v=np.pad(v,(0,N-len(v)))
# ovoz tabiiy qolsin: ikkilantirish yo'q, faqat sezilmas darajada qisqa xona
hv=bp(v,300,7000); vs=np.stack([v,v],1); vs+=rev(np.stack([hv,hv],1),.22,9)*.025
M=mus[:N]/pk; X=fx[:N]/np.abs(fx).max()
w=int(.04*SR); e=np.sqrt(np.convolve(v**2,np.ones(w)/w,"same")); g=np.clip(e/.08,0,1); o=np.zeros(N//48+1); c=0
for i,z in enumerate(g[::48]): c+=(z-c)*(.045 if z>c else .006); o[i]=c
o=np.interp(np.arange(N),np.arange(len(o))*48,o)[:,None]
mid=np.stack([bp(M[:,c],700,4200) for c in (0,1)],1) # ovoz yo'lidagi chastotalar ko'proq pasayadi
KV=1.3; bg=(M-mid*.65*o)*.62*(1-.58*o)+X*.56*(1-.5*o); vv=vs*KV; mix=(bg+vv)*.45
save("ovozli.wav",mix); save("sof_ovoz.wav",vv*.45); save("sof_fon.wav",bg*.45); save("faqat_ovoz.wav",np.stack([v,v],1)*.95); save("fon.wav",np.tanh(M*.7+X*.65)*.5)
on=o[:,0]>.7; r=lambda x:np.sqrt((x[on]**2).mean()); b3=lambda x:np.stack([bp(x[:,c],300,4000) for c in (0,1)],1)
print("ovoz/fon dB: umumiy",round(20*np.log10(r(vv)/r(bg)),1),"| nutq chastotasida",round(20*np.log10(r(b3(vv))/r(b3(bg))),1),"| cho'qqi",round(20*np.log10(np.abs(mix).max()),1),"dB")
