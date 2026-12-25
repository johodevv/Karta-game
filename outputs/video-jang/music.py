# O'z musiqamiz: karnay-surnay va doyra uslubidagi zamonaviy bit, 120 BPM. Hammasi noldan sintez qilinadi.
import numpy as np, wave
SR=48000; N=int(33.5*SR); rng=np.random.default_rng(7)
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
S=.125 # 1/16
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
    if lvl>=2: put(mus,pad([root+12,root+19,root+16],2),t0,.05)
    for s,m,d in (mel or []): put(mus,reed(m+oct,d*S*.95,1),t0+s*S,.17,.1); put(mus,pluck(m+oct,.4),t0+s*S,.2,-.2)
# tuzilishi (zarblar 1 soniyadan: 2 soniyalik taktlar)
put(mus,pad([38,45,50],3),0.35,.07)
bar(1,1,None); bar(3,1,[(0,74,2),(3,75,2),(6,78,2)]); 
for i in range(8): put(mus,TK if i%2 else D,4.98+i*.0625,.25+.05*i,.2)  # duqillash 5.5 gacha
for m,g in ((38,.32),(50,.26),(57,.2)): put(mus,karnay(m,1.35),5.5,g)
bar(5.5,3,A); bar(7.5,3,B,43)
bar(9.5,2,A); bar(11.5,2,None,45)
bar(13.5,3,C1); bar(15.5,3,A); bar(17.5,2,B,43)
bar(19,1,None) if False else None
bar(19.5,2,[(0,78,2),(3,79,2),(6,81,2),(8,82,2),(10,84,2)],43)
for m,g in ((38,.34),(50,.27),(57,.2),(62,.15)): put(mus,karnay(m,.9),21,g); put(mus,karnay(m+0,.4),22.05,g)
bar(21.5,3,C1); bar(23.5,3,B,43); bar(25.5,3,A); 
for m,g in ((43,.3),(55,.25),(62,.2)): put(mus,karnay(m,.6),27.5,g)
bar(27.5,3,C1,43); bar(29.5,3,A)
for i,(s,m) in enumerate(((0,82),(2,81),(4,79),(6,78),(8,75),(10,78))): put(mus,reed(m,.22,1),31.5+s*S,.17); put(mus,pluck(m,.4),31.5+s*S,.2)
for s in range(0,12,2): put(mus,D if s%4==0 else TK,31.5+s*S,.6); put(mus,J,31.5+s*S,.5)
for m,g in ((38,.4),(50,.32),(57,.22),(62,.2),(74,.1)): put(mus,karnay(m,.75),33-0.0,g)
put(mus,K,33,1); put(mus,D,33,.8)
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
P(whoosh(.32),0,.7); P(boom(),.3,.95); P(slap(),.3,.9); 
P(whoosh(.35),.8,.45); P(zap(),1.25,.22); P(zap(),1.9,.18); P(pop(),1.05,.4); P(boom(.6),1.55,.35); P(zap(),2.45,.18)
P(whoosh(.35),2.75,.45); P(pop(),3.05,.35); P(slap(),3.45,.4); P(boom(),4.0,.85); P(slap(),4.0,.9)
P(whoosh(.5),5.0,.6); P(boom(),5.58,.55); P(boom(1.3),6.0,1); P(crowd(1.8),5.75,.32)
for t,m in ((7.5,79),(9.5,81),(12,82)): P(whoosh(.3),t-.28,.4); P(ding(m+5),t+.03,.28)
P(pop(500),7.62,.4); P(pop(700),7.92,.45); P(pop(900),8.5,.55); P(ding(91,.5),8.72,.25)
for i in range(14): P(pop(420+45*i),9.5+.35+i/14*1.6,.42,(-.5+i/13))
P(whoosh(.28),12.24,.35); P(slap(),12.5,.8); P(whoosh(.28),13.22,.45); P(slap(),13.5,1); P(boom(.7),13.5,.65); P(coin(),13.82,.4); P(crowd(1.3),13.6,.28); 
P(whoosh(.35),15.2,.45); P(boom(.5),15.6,.35); P(boom(.5),16.1,.35)
for t in (16.6,17.2,17.8): P(slap(),t,.3)
P(whoosh(.35),18.2,.45)
for i in range(15):
    k=(i+1)/15; import math
    # io(s)=k -> s
    lo,hi=0,1
    for _ in range(30):
        md=(lo+hi)/2; lo,hi=(md,hi) if md*md*(3-2*md)<k-.5/15 else (lo,md)
    P(tak(1.5),18.5+lo*1.1,.55)
P(boom(.9),19.6,.7); P(ding(86),19.6,.3)
P(whoosh(.4),20.65,.5)
for i,t0 in enumerate((.18,.24,.3,.36,.42)): P(pop(400+90*i),21+t0,.35)
P(boom(1),22.2,.8); P(crowd(2.6),22.2,.45); P(whoosh(.5),22.0,.3)
for i in range(5): P(ding(79+[0,4,7,12,16][i],.7),22.35+i*.09,.22,-.4+.2*i)
P(pop(700),23.05,.4); P(ding(88),23.15,.25)
P(whoosh(.35),24.7,.4)
for i in range(20): P(coin(),24.75+rng.random()*1.7,.12,rng.uniform(-.7,.7))
P(boom(.8),25.7,.5); P(crowd(1.4),25.6,.25)
P(whoosh(.4),26.65,.5); P(boom(1.2),27.5,.95); P(crowd(2.2),27.3,.45)
P(whoosh(.45),29.1,.5); P(ding(74),29.58,.25); P(boom(.7),29.75,.45); P(pop(560),30.25,.45); P(pop(760),30.65,.5); P(coin(),30.68,.2); P(slap(),33.0,.5); P(boom(1),33,.5)
# ---------- xona aks-sadosi va yig'ish ----------
def rev(x,d=1.1,seed=3):
    r=np.random.default_rng(seed); n=int(d*SR); o=np.zeros_like(x)
    for c in range(2):
        ir=r.standard_normal(n)*np.exp(-np.arange(n)/SR/.28); ir=bp(ir,250,6000); ir/=np.sqrt((ir**2).sum()); L=len(x)+n; o[:,c]=np.fft.irfft(np.fft.rfft(x[:,c],L)*np.fft.rfft(ir,L),L)[:len(x)]
    return o
mus+=rev(mus)*.13; fx+=rev(fx,1.3,5)*.16
def save(n,x):
    x=x[:N].copy(); f=int(.12*SR); x[-f:]*=np.linspace(1,0,f)[:,None]
    with wave.open(n,"wb") as w: w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes((np.clip(x,-1,1)*32767).astype("<i2").tobytes())
pk=np.abs(mus).max(); np.savez("stems.npz",mus=(mus[:N]/pk).astype("f4"),fx=(fx[:N]/np.abs(fx).max()).astype("f4")); print("cho'qqi",pk,np.abs(fx).max())
mix=mus/pk*.62+fx/np.abs(fx).max()*.62; mix=np.tanh(mix*1.35)/np.tanh(1.35); save("fon.wav",mix*.97); 
