import sys; sys.path.insert(0,'/home/user/kx')
from comp import *
from comp import _rr
import comp
import audio as au
VV=[None]
def zin(a=1.0,b=1.07): return lambda lt,d,t:(lerp(a,b,lt/max(d,.1)),0,0,0,0)
def shk(t,t0,a=26,d=.45): return shake(t,t0,a,d)
def zsh(a,b,fn,amp=26):
    """zoom a..b with a shake at the time fn() returns"""
    def c(lt,d,t): x,y=shk(t,fn(),amp); return (lerp(a,b,lt/max(d,.1))+.015,x,y,0,0)
    return c
ROW=[('Qashqadaryo','89'),('Toshkent viloyati','69'),('Samarqand','61'),('Qoraqalpogʻiston','')]+[('','')]*7+[('Sirdaryo','5'),('Surxondaryo','5'),('Andijon','1')]
@functools.lru_cache(None)
def row(i,red=False):
    n,s=ROW[i]; im=Image.new('RGBA',(880,138),(0,0,0,0)); d=ImageDraw.Draw(im); bg=(150,16,24,245) if red else (24,18,48,240); d.rounded_rectangle([3,3,876,134],28,fill=bg,outline=(255,90,70,255) if red else (200,150,60,255),width=5)
    d.text((70,69),str(i+1),font=font(54),fill=(255,214,90,255),anchor='mm')
    if n: d.text((140,69),n,font=font(56),fill=(255,255,255,255),anchor='lm')
    else: d.rounded_rectangle([140,48,140+(330 if i%2 else 420),90],20,fill=(90,80,130,255))
    if s: d.text((830,69),s,font=font(74),fill=(255,255,255,255) if red else (255,214,90,255),anchor='rm')
    elif not n or True: d.rounded_rectangle([760,48,826,90],16,fill=(120,95,60,255))
    return to_sprite(im)
def board(f,t,t0,stop,shown,cy=560,hh=640,red_from=None,label='Hisob: 28-dekabr'):
    """rows scroll fast from the top to the last three"""
    x=t-t0; y0=cy-hh/2
    if x<0: return
    a=ss(0,.12,x); sc=1
    rrect(f,75,y0-118,1005,y0+hh+20,44,'#0b0820',.86*a,'#e0a63c',6); put(f,text('VILOYATLAR JANGI',64,'#ffe9a8','#ffb52e',sw=.08),W/2,y0-52,1,0,a)
    H1=156; k=clamp(x/max(.1,stop-t0)); p=(1-(1-k)**3)*(12*H1); v=3*(1-k)**2
    sub=np.zeros((int(hh),930,3),np.float32); sub[:]=f[int(y0):int(y0)+int(hh),75:1005]
    lay=np.zeros((int(hh),930,4),np.float32)
    for i in range(14):
        yy=hh/2-0*H1+(i*H1)-p
        if -90<yy<hh+90:
            red=i==13 and red_from is not None and t>=red_from; r=row(i,red); q=1+(.05*math.sin((t-red_from)*12) if red else 0)
            s=r if q==1 else cv2.resize(r,None,fx=q,fy=q); h,w=s.shape[:2]; a0=int(yy-h/2); x0=int(465-w/2); A0=max(0,a0); A1=min(int(hh),a0+h)
            if A1>A0:
                dd=s[A0-a0:A1-a0]; X0=max(0,x0); dd=dd[:,X0-x0:X0-x0+min(930-X0,w-(X0-x0))]; L=lay[A0:A1,X0:X0+dd.shape[1]]; L[:]=L*(1-dd[...,3:4])+dd
    bl=int(v*26)
    if bl>2: lay=cv2.blur(lay,(1,bl))
    sub=sub*(1-lay[...,3:4]*a)+lay[...,:3]*a; f[int(y0):int(y0)+int(hh),75:1005]=sub
    if label: pill(f,label,W/2,y0+hh+58,34,'#0b0820','#d9cfae','#6d5a2c',a)
def steps(f,t,ts,labels,y=205):
    act=max([i for i,x in enumerate(ts) if t>=x] or [0])
    for i,l in enumerate(labels):
        if i==act: head(f,t,ts[i],1e9,l,y,96,'#fff3c4','#ffc233',glow='#7a2a00')
    for i in range(len(labels)):
        x=W/2+(i-(len(labels)-1)/2)*110; on=i<=act; rrect(f,x-45,y+88,x+45,y+100,6,'#ffc233' if on else '#4a4468',1)
_cf=np.random.default_rng(2).uniform(-1,1,(90,6))
def confetti(f,x,cx,cy,k=1):
    cols=['#ffd23f','#ff5a4a','#59d0ff','#7be05a','#ff9fe0']
    for i,(a,b,c,d,e,g) in enumerate(_cf):
        X=cx+a*760*eout(x/1.1); Y=cy-520*(0.6+.5*b)*eout(x/.8)+650*x*x*(.5+.3*c); al=1-ss(1.2,2.0,x)
        if 0<X<W and 0<Y<H and al>0: put(f,_rr(18+int(8*abs(d)),12,3,cols[i%5],None,0),X,Y,1,x*6*e+g*3,al,sx=max(.15,abs(math.cos(x*9*c+d))))

def main(name,PH,SEGS,total,over,music,tail=.6):
    a=sys.argv[1:] or ['plan']; vo=next((x for x in a if x.endswith('.mp3') or x.endswith('.wav') or x.endswith('.m4a') or x.endswith('.ogg')),None); v=Video(name,PH,SEGS,total,over,vo,tail=tail); VV[0]=v
    if a[0]=='plan':
        for i,(p,x) in enumerate(zip(v.phr,v.T)): print(i,f'{x[0]:.2f}-{x[1]:.2f}',p)
        for g in v.segs: dd=f'{BASE}/out/{name}/{g[0]}'; print(g[0],round(g[1],2),'len',round(g[2]-g[1],2),'rendered',round(v.shot(g[0]).dur,2) if os.path.isdir(dd) and os.listdir(dd) else '-')
    elif a[0]=='still': v.still([float(x) for x in a[2].split(',')],a[1])
    elif a[0]=='audio': music(v,a[1])
    elif a[0]=='make': music(v,f'/tmp/{name}.wav'); print(v.render(a[1],f'/tmp/{name}.wav',j=int(os.environ.get('J','3'))),'s')
    return v
