import numpy as np, subprocess, math
from scipy.signal import fftconvolve, butter, sosfilt, resample_poly
SR=44100; R=np.random.default_rng(11)
def env(n,a=0.005,d=0.3,p=1.0):
    t=np.arange(n)/SR; e=np.exp(-t/d)**p; k=int(a*SR); 
    if k: e[:k]*=np.linspace(0,1,k)
    return e
def bp(x,lo,hi,o=2): return sosfilt(butter(o,[lo/(SR/2),min(hi,SR*.49)/(SR/2)],'band',output='sos'),x)
def lp(x,f,o=2): return sosfilt(butter(o,f/(SR/2),'low',output='sos'),x)
def hp(x,f,o=2): return sosfilt(butter(o,f/(SR/2),'high',output='sos'),x)
def T(d): return np.arange(int(d*SR))/SR
def dum(v=1,f=62):
    t=T(.55); s=np.sin(2*np.pi*(f*t+38*(1-np.exp(-t*28))/28*2.2))*np.exp(-t*7.5); n=bp(R.normal(0,1,len(t)),200,1500)*np.exp(-t*60)*.5; return (s+n)*v
def tak(v=1):
    t=T(.22); n=bp(R.normal(0,1,len(t)),900,5200)*np.exp(-t*42); s=np.sin(2*np.pi*420*t)*np.exp(-t*38)*.5+np.sin(2*np.pi*690*t)*np.exp(-t*50)*.35; j=bp(R.normal(0,1,len(t)),6000,14000)*np.exp(-t*18)*.22; return (n*.6+s+j)*v*.8
def jing(v=1): t=T(.10); return hp(R.normal(0,1,len(t)),7000)*np.exp(-t*55)*v*.35
def kick(v=1): t=T(.42); return np.tanh(1.6*np.sin(2*np.pi*(46*t+70*(1-np.exp(-t*32))/32*1.4)))*np.exp(-t*8)*v
def clap(v=1):
    t=T(.25); n=bp(R.normal(0,1,len(t)),900,4200); e=np.exp(-t*24); 
    for d in(0,.011,.022): k=int(d*SR); e[k:k+120]+=1.2
    return n*e*v*.45
def pluck(f,d=1.1,v=1,br=.5):  # dutar-like Karplus-Strong
    N=max(2,int(SR/f)); n=int(d*SR); b=R.uniform(-1,1,N); b=np.convolve(b,np.ones(3)/3,'same')*(1-br)+b*br; out=np.empty(n+N); out[:N]=b; g=.996
    i=N
    while i<n+N:
        m=min(N-1,n+N-i); out[i:i+m]=g*.5*(out[i-N:i-N+m]+out[i-N+1:i-N+m+1]); i+=m
    o=out[:n]; o=o+0.3*np.sin(2*np.pi*f*np.arange(n)/SR)*np.exp(-np.arange(n)/SR*4); return o*env(n,.001,d*.55)*v*.7
def saw(f,t,det=0.0): 
    ph=(f*(1+det)*t)%1; return 2*ph-1
def strings(fs,d,v=1,cut=1500,a=.12):
    t=T(d); s=sum(saw(f,t,dt)+0 for f in fs for dt in(-.004,.0035,.0)); s=lp(s/len(fs)/3,cut); e=np.minimum(1,t/a)*np.minimum(1,(d-t)/.18); return s*e*v
def bass(f,d,v=1): t=T(d); s=np.tanh(1.8*np.sin(2*np.pi*f*t)+.5*np.sin(4*np.pi*f*t)); return s*np.minimum(1,t/.008)*np.minimum(1,(d-t)/.04)*v
def brass(fs,d,v=1): 
    t=T(d); s=sum(saw(f,t,x) for f in fs for x in(-.005,.004)); c=lp(s/len(fs)/2,2300); return np.tanh(c*1.6)*np.minimum(1,t/.03)*np.exp(-t*1.6)*np.minimum(1,(d-t)/.05)*v
def boom(v=1,d=1.8): t=T(d); return (np.tanh(2.2*np.sin(2*np.pi*(34*t+60*(1-np.exp(-t*14))/14))*np.exp(-t*2.2))+lp(R.normal(0,1,len(t)),900)*np.exp(-t*9)*1.6)*v
def whoosh(d=.45,v=1,up=True):
    t=T(d); n=R.normal(0,1,len(t)); k=8; o=np.zeros(len(t)); L=len(t)//k+1
    for i in range(k):
        x=(i+.5)/k; fc=400+5200*(x if up else 1-x)**1.6; seg=bp(n,fc*.6,fc*1.5); w=np.clip(1-abs(t/d*k-(i+.5))/1.1,0,1); o+=seg*w
    return o*np.sin(np.pi*(t/d)**(1.6 if up else .7))*v*1.2
def riser(d=1.5,v=1): t=T(d); f=180*2**(t/d*2.3); s=np.sin(2*np.pi*np.cumsum(f)/SR)*.35+bp(R.normal(0,1,len(t)),1500,9000)*.5; return s*(t/d)**2.2*v
def ding(f=1318,v=1,d=1.2): t=T(d); return sum(np.sin(2*np.pi*f*m*t)*np.exp(-t*(4+3*i))*a for i,(m,a) in enumerate(((1,1),(2.76,.4),(5.4,.2))))*v*.5
def coin(v=1): a=ding(1568,v,.25); b=ding(2093,v,1.0); o=np.zeros(len(b)+int(.075*SR)); o[:len(a)]+=a; o[int(.075*SR):]+=b; return o
def tick(v=1,f=2100): t=T(.05); return np.sin(2*np.pi*f*t)*np.exp(-t*110)*v+hp(R.normal(0,1,len(t)),4000)*np.exp(-t*240)*v*.4
def tap(v=1): t=T(.08); return np.sin(2*np.pi*900*t)*np.exp(-t*70)*v*.7+bp(R.normal(0,1,len(t)),1500,5000)*np.exp(-t*160)*v*.6
def popn(v=1): t=T(.12); return np.sin(2*np.pi*(380*t+900*t*t*4))*np.exp(-t*30)*v*.8
def slam(v=1): t=T(.9); return boom(v*.8,.9)+bp(R.normal(0,1,len(t)),300,6000)*np.exp(-t*22)*v*.9
def rain(d,v=1):
    n=int(d*SR); s=bp(R.normal(0,1,n),1200,9000)*.22; 
    for _ in range(int(d*55)): k=R.integers(0,max(1,n-900)); s[k:k+900]+=np.sin(2*np.pi*R.uniform(1500,5000)*np.arange(900)/SR)*np.exp(-np.arange(900)/SR*200)*R.uniform(.02,.12)
    e=np.minimum(1,np.minimum(np.arange(n)/SR/.3,(n-np.arange(n))/SR/.3)); return s*e*v
def crowd(d,v=1,cheer=True):
    n=int(d*SR); t=np.arange(n)/SR; s=np.zeros(n)
    for i in range(26):
        f=R.uniform(140,420); vb=1+.04*np.sin(2*np.pi*R.uniform(3,7)*t+R.uniform(0,6))+(.12*np.sin(2*np.pi*R.uniform(.3,.9)*t+R.uniform(0,6))); ph=np.cumsum(f*vb)/SR; x=2*(ph%1)-1; am=.5+.5*np.sin(2*np.pi*R.uniform(.8,2.6)*t+R.uniform(0,6)); s+=bp(x,R.choice([600,750,900]),R.choice([1400,2000,2600]))*am
    s=s/9+bp(R.normal(0,1,n),700,3500)*.22; e=np.minimum(1,np.minimum(t/.25,(d-t)/.5)); return s*e*v*(1 if cheer else .6)
def laugh(v=1,f=260,n=6):
    o=np.zeros(int((n*.17+.3)*SR))
    for i in range(n):
        t=T(.13); ff=f*(1.12-.05*i)*(1-.6*t); x=2*((np.cumsum(ff)/SR)%1)-1; x=bp(x,650,1300)+.6*bp(x,1700,2700); x*=np.sin(np.pi*t/.13)**.7; k=int(i*.17*SR); o[k:k+len(x)]+=x
    return o*v*1.4
def tromb(v=1):
    o=[]
    for i,f in enumerate((233,220,208,196)):
        d=.32 if i<3 else .95; t=T(d); ff=f*(1+(.025*np.sin(2*np.pi*5.5*t) if i==3 else 0)); x=2*((np.cumsum(ff*np.ones(len(t)))/SR)%1)-1; o.append(lp(x,1100)*np.minimum(1,t/.03)*np.minimum(1,(d-t)/.05))
    return np.concatenate(o)*v*.6
def alarm(d,v=1): t=T(d); f=620+260*(np.sin(2*np.pi*1.7*t)>0); return lp(np.sign(np.sin(2*np.pi*np.cumsum(f)/SR)),2600)*v*.22*np.minimum(1,t/.02)*np.minimum(1,(d-t)/.1)
def heart(v=1): a=dum(v,50); o=np.zeros(int(.8*SR)); o[:len(a)]+=a; k=int(.21*SR); b=dum(v*.7,46); o[k:k+len(b)]+=b[:len(o)-k]; return lp(o,300)*1.4
def freeze(v=1): t=T(1.4); return (sum(np.sin(2*np.pi*f*t)*np.exp(-t*3.2) for f in(1760,2217,2637,3520))/4*.8+hp(R.normal(0,1,len(t)),5000)*np.exp(-t*7)*.5)*v
def cardflip(v=1): t=T(.09); return bp(R.normal(0,1,len(t)),1800,7500)*np.exp(-((t-.03)/.018)**2)*v*1.1
def shuffle(d=.8,v=1):
    o=np.zeros(int(d*SR)+4000)
    for i in range(int(d*34)): k=int(i/34*SR); c=cardflip(.45+.3*R.random()); o[k:k+len(c)]+=c
    return o*v*.6
class Mix:
    def __init__(s,total): s.n=int(total*SR)+SR; s.m=np.zeros((s.n,2)); s.fx=np.zeros((s.n,2)); s.wet=np.zeros((s.n,2)); s.total=total
    def add(s,x,t,v=1,pan=0,bus='m',rev=0):
        k=int(max(0,t)*SR); x=x[:max(0,s.n-k)]*v; b=s.m if bus=='m' else s.fx; l,r=math.cos((pan+1)*math.pi/4)*1.2,math.sin((pan+1)*math.pi/4)*1.2
        b[k:k+len(x),0]+=x*l; b[k:k+len(x),1]+=x*r
        if rev: s.wet[k:k+len(x),0]+=x*l*rev; s.wet[k:k+len(x),1]+=x*r*rev
    def sfx(s,x,t,v=1,pan=0,rev=.15): s.add(x,t,v,pan,'fx',rev)
    def gate(s,t0,t1,g=0.0,f=.06):  # mute/duck the music bus
        t=np.arange(s.n)/SR; e=np.ones(s.n); w=np.clip((t-t0)/f,0,1)*np.clip((t1-t)/f,0,1); s.m*=(1-(1-g)*w)[:,None]; s.wet*=(1-(1-max(g,.35))*w)[:,None]
    def render(s,out,voice=None,vgain=1.0,music=.62,vtempo=None):
        ir=np.zeros((int(1.5*SR),2)); t=np.arange(len(ir))/SR
        for c in(0,1): ir[:,c]=lp(np.random.default_rng(c+3).normal(0,1,len(t)),5500)*np.exp(-t*4.2)*.045
        w=np.stack([fftconvolve(s.wet[:,c],ir[:,c])[:s.n] for c in(0,1)],1); m=s.m*music; fx=s.fx*.8; w=w*.8
        if voice:
            raw=subprocess.run(['ffmpeg','-v','error','-i',voice,'-ac','1','-ar',str(SR),'-f','f32le','-'],capture_output=True).stdout; v=np.frombuffer(raw,np.float32).astype(float); v=hp(v,80); v*=.30/max(1e-6,np.sqrt(np.mean(v[np.abs(v)>.02]**2))); v=np.tanh(v*1.25)/1.1*vgain
            V=np.zeros(s.n); V[:min(len(v),s.n)]=v[:s.n]; e=np.sqrt(np.convolve(V**2,np.ones(2205)/2205,'same')); e=np.maximum.accumulate(e[::1]) if 0 else e
            k=np.clip(e/.09,0,1); k=np.convolve(k,np.ones(6615)/6615,'same'); d=1-.62*k; mix=(m+w*.8)*d[:,None]+fx*(1-.35*k)[:,None]+V[:,None]*1.0
        else: mix=m*1.05+w+fx
        mix=mix[:int(s.total*SR)]; f=int(.35*SR); mix[-f:]*=np.linspace(1,0,f)[:,None]
        pk=np.percentile(np.abs(mix),99.9); mix=np.tanh(mix/pk*1.05)*.92
        subprocess.run(['ffmpeg','-y','-v','error','-f','f32le','-ar',str(SR),'-ac','2','-i','-','-af','loudnorm=I=-14:TP=-1.2:LRA=9','-ar','44100',out],input=mix.astype(np.float32).tobytes(),check=True)
# ---- groove
A=55.0
def nt(s): return A*2**(s/12)
PH=[0,1,4,5,7,8,10,12]   # Phrygian dominant
def groove(mx,t0,t1,bpm=126,mood='epic',level=1.0,root=0,seed=0):
    rg=np.random.default_rng(seed+5); b=60/bpm; s16=b/4; n=int(round((t1-t0)/s16)); prog=[0,0,1,0] if mood in('epic','tense') else [0,5,1,0]
    DU=[0,6,8,14]; TK=[3,4,10,12]; 
    mel=[0,None,4,5,None,4,1,None,0,None,1,4,None,1,0,None, 7,None,8,7,None,5,4,None,5,4,1,None,0,None,None,None]
    if mood=='playful': mel=[0,None,7,None,5,4,None,7,None,8,7,5,4,None,1,None,0,None,4,None,5,None,4,1,0,None,None,0,12,None,7,None]
    for i in range(n):
        t=t0+i*s16; st=i%16; bar=i//16; r=root+prog[bar%4]
        if t>=t1-.02: break
        if mood!='sad':
            if st in DU: mx.add(dum(.95*level),t,.9)
            if st in TK: mx.add(tak(.6*level*(1.1 if st in(4,12) else .7)),t,.8,pan=.25,rev=.12)
            if st%2==0: mx.add(jing(.5*level),t,1,pan=-.4)
            if mood=='epic' and st in(0,8): mx.add(kick(.8*level),t)
            if mood=='epic' and st in(4,12): mx.add(clap(.6*level),t,1,rev=.2)
            if st in(0,3,6,10): mx.add(bass(nt(r),s16*2.4,.34*level),t)
            if st%4==0 and mood in('epic','tense') : mx.add(strings([nt(r+24),nt(r+31)],s16*3.2,.16*level,1900,.02),t,1,pan=-.2,rev=.2)
        if st==0: mx.add(strings([nt(r+12),nt(r+19),nt(r+(28 if prog[bar%4]!=1 else 24))],s16*16.5,(.24 if mood!='sad' else .34)*level,900 if mood=='sad' else 1300,.3),t,1,rev=.35)
        k=mel[i%32]
        if mood=='sad': k=mel[(i//2)%32] if i%2==0 and (i//2)%3!=2 else None
        if k is not None: mx.add(pluck(nt(root+k+(36 if mood!='sad' else 24)),.9,.55*level),t,1,pan=.3,rev=.3)
