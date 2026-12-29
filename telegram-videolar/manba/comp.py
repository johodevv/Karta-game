import cv2, numpy as np, os, sys, math, json, subprocess, functools, re
from PIL import Image, ImageDraw, ImageFont, ImageFilter
cv2.setNumThreads(1)
W,H,FPS=1080,1920,24
FD='/usr/share/fonts/opentype/inter/'
BASE=os.environ.get('KXBASE','/home/user/kx')
def font(sz,w='Black'): return _font(int(sz),w)
@functools.lru_cache(None)
def _font(sz,w): return ImageFont.truetype(FD+('InterDisplay-' if w in('Black','ExtraBold') else 'Inter-')+w+'.otf',sz)
def clamp(x,a=0.,b=1.): return max(a,min(b,x))
def ss(a,b,x):
    t=clamp((x-a)/(b-a)) if b!=a else float(x>=a); return t*t*(3-2*t)
def lerp(a,b,t): return a+(b-a)*t
def back(x,s=1.9): x=clamp(x); return 1+(s+1)*(x-1)**3+s*(x-1)**2
def eout(x,p=3): return 1-(1-clamp(x))**p

# ---------- timeline
def est(phr,total,lead=0.05):
    """phrases -> [(s,e)] scaled to total"""
    d=[];p=[]
    for x in phr:
        n=len(re.sub(r'[^\wʻ‘’\' ]','',x)); d.append(n/15.5+0.12)
        p.append(0.62 if x.rstrip().endswith('...') else 0.40 if x.rstrip()[-1] in '.!?' else 0.16)
    p[-1]=0
    k=(total-lead)/(sum(d)+sum(p)); t=lead; out=[]
    for a,b in zip(d,p): out.append((t,t+a*k)); t+=(a+b)*k
    return out
def align(mp3,phr):
    """find phrase boundaries in the real voice through its pauses"""
    raw=subprocess.run(['ffmpeg','-v','error','-i',mp3,'-ac','1','-ar','16000','-f','f32le','-'],capture_output=True).stdout
    x=np.frombuffer(raw,np.float32); hop=160; n=len(x)//hop; e=np.sqrt((x[:n*hop].reshape(n,hop)**2).mean(1)+1e-12); db=20*np.log10(e+1e-9)
    db=np.convolve(db,np.ones(3)/3,'same'); ref=np.percentile(db,90); sil=db<ref-24
    st=np.argmax(~sil)*0.01; en=(n-np.argmax(~sil[::-1]))*0.01
    gaps=[];i=0
    while i<n:
        if sil[i]:
            j=i
            while j<n and sil[j]: j+=1
            if (j-i)>=6 and i*0.01>st and j*0.01<en: gaps.append((i*0.01,j*0.01))
            i=j
        else: i+=1
    ex=est(phr,en-st,0); ex=[(a+st,b+st) for a,b in ex]; m=len(phr)-1; G=len(gaps)
    w=[1.0 if re.search(r'[.!?]$',p.strip()) else 0.35 for p in phr[:-1]]
    # DP: choose an increasing gap (or none) for every boundary; durations between boundaries should fit expected
    INF=1e9; exp_b=[(ex[i][1]+ex[i+1][0])/2 for i in range(m)]; dur=[ex[i][1]-ex[i][0] for i in range(len(phr))]
    best={(-1,st):(0,[])}  # state: last index, time
    cur=[(0.0,st,st,[])]   # cost, speech start of the current phrase, last boundary time, picks
    for i in range(m):
        nxt=[]
        for c,s,_,pk in cur:
            for g in gaps:
                if g[0]<=s+0.12: continue
                d=g[0]-s; r=math.log(d/max(0.15,dur[i])); cost=c+4*r*r*math.sqrt(dur[i])+0.25*abs(g[0]-exp_b[i])-1.6*w[i]*min(0.6,g[1]-g[0])
                nxt.append((cost,g[1],g[0],pk+[(g[0],g[1])]))
            d=dur[i]; nxt.append((c+0.9*w[i]+0.25*abs(s+d-exp_b[i]),s+d+0.02,s+d,pk+[(s+d,s+d+0.02)]))
        D={}
        for z in sorted(nxt,key=lambda z:z[0]):
            k=round(z[1],2)
            if k not in D: D[k]=z
        cur=list(D.values())[:60]
    fin=[]
    for c,s,_,pk in cur:
        d=en-s; 
        if d<0.1: continue
        r=math.log(d/max(.15,dur[-1])); fin.append((c+4*r*r*math.sqrt(dur[-1]),pk))
    pk=min(fin,key=lambda z:z[0])[1]; b=[st]+[x for p in pk for x in p]+[en]
    return [(b[2*i],b[2*i+1]) for i in range(len(phr))], n*0.01

# ---------- shots
def interp_dir(video,shot):
    """15 -> 30 fps with optical flow, falls back to the nearest frame where the flow is unreliable"""
    src=f'{BASE}/out/{video}/{shot}'; dst=f'{BASE}/out/{video}/{shot}_i'; os.makedirs(dst,exist_ok=True)
    fs=sorted(f for f in os.listdir(src) if f[0]!='_'); dis=cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
    prev=None
    for i,f in enumerate(fs):
        o0=f'{dst}/{2*i:04d}.jpg'; o1=f'{dst}/{2*i+1:04d}.jpg'
        if os.path.exists(o0) and os.path.exists(o1): prev=None; continue
        a=cv2.imread(f'{src}/{f}'); cv2.imwrite(o0,a,[1,95])
        if i+1>=len(fs): cv2.imwrite(o1,a,[1,95]); break
        b=cv2.imread(f'{src}/{fs[i+1]}'); s=0.5
        ga=cv2.cvtColor(cv2.resize(a,None,fx=s,fy=s,interpolation=cv2.INTER_AREA),cv2.COLOR_BGR2GRAY); gb=cv2.cvtColor(cv2.resize(b,None,fx=s,fy=s,interpolation=cv2.INTER_AREA),cv2.COLOR_BGR2GRAY)
        if np.abs(ga.astype(np.int16)-gb).mean()>22: cv2.imwrite(o1,a,[1,95]); continue
        f01=dis.calc(ga,gb,None); f10=dis.calc(gb,ga,None); h,w=ga.shape; yy,xx=np.mgrid[0:h,0:w].astype(np.float32)
        # consistency
        r=cv2.remap(f10,xx+f01[...,0],yy+f01[...,1],cv2.INTER_LINEAR); err=np.linalg.norm(f01+r,axis=2); bad=(err>1.2+0.08*np.linalg.norm(f01,axis=2)).astype(np.float32)
        bad=cv2.GaussianBlur(cv2.dilate(bad,np.ones((7,7))),(0,0),3)
        F=cv2.resize(f01,(a.shape[1],a.shape[0]))/s; Bf=cv2.resize(f10,(a.shape[1],a.shape[0]))/s; M=cv2.resize(bad,(a.shape[1],a.shape[0]))[...,None]
        Y,X=np.mgrid[0:a.shape[0],0:a.shape[1]].astype(np.float32)
        wa=cv2.remap(a,X-0.5*F[...,0],Y-0.5*F[...,1],cv2.INTER_LINEAR,borderMode=cv2.BORDER_REPLICATE); wb=cv2.remap(b,X-0.5*Bf[...,0],Y-0.5*Bf[...,1],cv2.INTER_LINEAR,borderMode=cv2.BORDER_REPLICATE)
        mid=(wa.astype(np.float32)+wb)/2; dif=np.abs(wa.astype(np.float32)-wb).max(2); dif=cv2.GaussianBlur((dif>26).astype(np.float32),(0,0),4)[...,None]
        M=np.clip(np.maximum(M,dif*1.5),0,1); out=mid*(1-M)+a*M; cv2.imwrite(o1,out.astype(np.uint8),[1,95])
class Shot:
    def __init__(s,video,name):
        d=f'{BASE}/out/{video}/{name}_i'; s.d=d if os.path.isdir(d) and os.listdir(d) else f'{BASE}/out/{video}/{name}'; s.f=24
        s.fs=sorted(f for f in os.listdir(s.d) if f[0]!='_'); s.dur=len(s.fs)/s.f; s.c={}
    def get(s,t):
        i=int(clamp(round(t*s.f),0,len(s.fs)-1))
        if i not in s.c:
            if len(s.c)>3: s.c.clear()
            s.c[i]=cv2.imread(f'{s.d}/{s.fs[i]}')
        return s.c[i]

# ---------- sprites (premultiplied BGRA float32)
def to_sprite(im):
    a=np.asarray(im.convert('RGBA')).astype(np.float32)/255; al=a[...,3:4]; return np.concatenate([a[...,2::-1]*al,al],2)
def hexc(c): c=c.lstrip('#'); return tuple(int(c[i:i+2],16) for i in(0,2,4))
EMO='/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf'
@functools.lru_cache(None)
def emoji(ch,size):
    f=ImageFont.truetype(EMO,109); im=Image.new('RGBA',(160,150),(0,0,0,0)); ImageDraw.Draw(im).text((10,8),ch,font=f,embedded_color=True); b=im.getbbox(); im=im.crop(b); k=size/im.height
    return to_sprite(im.resize((max(1,int(im.width*k)),size),Image.LANCZOS))
@functools.lru_cache(None)
def text(txt,size,c1='#ffffff',c2=None,stroke='#14060a',sw=0.10,shadow=0.6,maxw=980,align='center',weight='Black',lh=1.04,glow=None,box=None,pad=None):
    """multi-line headline sprite with vertical gradient. Inline colour: {#rrggbb|text}"""
    f=font(size,weight); parts=[]
    for ln in txt.split('\n'):
        seg=[];pos=0
        for m in re.finditer(r'\{(#[0-9a-fA-F]{6})\|([^}]*)\}',ln):
            if m.start()>pos: seg.append((ln[pos:m.start()],None))
            seg.append((m.group(2),m.group(1))); pos=m.end()
        if pos<len(ln): seg.append((ln[pos:],None))
        parts.append(seg)
    wd=[sum(f.getlength(a) for a,_ in s) for s in parts]
    if max(wd)>maxw:
        return text(txt,int(size*maxw/max(wd)),c1,c2,stroke,sw,shadow,maxw,align,weight,lh,glow,box,pad)
    S=int(size*sw); P=pad or int(S*2+size*0.35+(60 if glow else 0)); L=int(size*lh); TW=int(max(wd))+2*P; TH=L*len(parts)+2*P
    mask=Image.new('L',(TW,TH),0); st=Image.new('L',(TW,TH),0); col=Image.new('RGB',(TW,TH),hexc(c1)); 
    if c2:
        g=np.zeros((TH,TW,3),np.uint8); a=np.array(hexc(c1),float); b=np.array(hexc(c2),float)
        for i in range(len(parts)):
            y0=P+i*L
            for y in range(L):
                if y0+y<TH: k=clamp((y/L-0.2)/0.65); g[y0+y]=(a+(b-a)*k)
        col=Image.fromarray(g)
    dm=ImageDraw.Draw(mask); ds=ImageDraw.Draw(st); dc=ImageDraw.Draw(col)
    for i,seg in enumerate(parts):
        x=P+(max(wd)-wd[i])/2 if align=='center' else P; y=P+i*L+L/2
        for a,c in seg:
            w=f.getlength(a)
            if c: dc.rectangle([x-2,y-L*0.55,x+w+2,y+L*0.55],fill=hexc(c))
            dm.text((x,y),a,font=f,fill=255,anchor='lm')
            if S: ds.text((x,y),a,font=f,fill=255,anchor='lm',stroke_width=S)
            x+=w
    out=Image.new('RGBA',(TW,TH),(0,0,0,0))
    if box: 
        ImageDraw.Draw(out).rounded_rectangle([P*0.45,P*0.55,TW-P*0.45,TH-P*0.55],size*0.32,fill=hexc(box)+(255,))
    if glow:
        g=st.filter(ImageFilter.GaussianBlur(26)).point(lambda v:min(255,int(v*1.3))); o=Image.new('RGBA',(TW,TH),hexc(glow)+(0,)); o.putalpha(g); out.alpha_composite(o)
    if shadow and S:
        sh=Image.new('L',(TW,TH),0); sh.paste(st,(0,int(size*0.07))); sh=sh.filter(ImageFilter.GaussianBlur(size*0.05)).point(lambda v:int(v*shadow)); o=Image.new('RGBA',(TW,TH),(0,0,0,0)); o.putalpha(sh); out.alpha_composite(o)
        sd=Image.new('L',(TW,TH),0); sd.paste(st,(0,int(size*0.05))); o=Image.new('RGBA',(TW,TH),hexc(stroke)+(0,)); o.putalpha(sd); out.alpha_composite(o)
    if S: o=Image.new('RGBA',(TW,TH),hexc(stroke)+(0,)); o.putalpha(st); out.alpha_composite(o)
    col=col.convert('RGBA'); col.putalpha(mask); out.alpha_composite(col); return to_sprite(out)
def put(fr,sp,cx,cy,scale=1,ang=0,alpha=1,sx=1):
    if alpha<=0.004 or scale<=0.01: return
    h,w=sp.shape[:2]
    if abs(scale-1)<1e-3 and abs(ang)<1e-3 and sx==1:
        x0=int(round(cx-w/2)); y0=int(round(cy-h/2)); s=sp
    else:
        c,s_=math.cos(ang),math.sin(ang); a=scale*sx; W2=int(abs(w*a*c)+abs(h*scale*s_))+3; H2=int(abs(w*a*s_)+abs(h*scale*c))+3
        M=np.array([[a*c,-scale*s_,0],[a*s_,scale*c,0]],np.float32); M[0,2]=W2/2-(M[0,0]*w/2+M[0,1]*h/2); M[1,2]=H2/2-(M[1,0]*w/2+M[1,1]*h/2)
        s=cv2.warpAffine(sp,M,(W2,H2),flags=cv2.INTER_AREA if scale<0.6 else cv2.INTER_LINEAR); x0=int(round(cx-W2/2)); y0=int(round(cy-H2/2)); h,w=H2,W2
    X0,Y0=max(0,x0),max(0,y0); X1,Y1=min(W,x0+w),min(H,y0+h)
    if X1<=X0 or Y1<=Y0: return
    s=s[Y0-y0:Y1-y0,X0-x0:X1-x0]*alpha; r=fr[Y0:Y1,X0:X1]; r*=(1-s[...,3:4]); r+=s[...,:3]
def rrect(fr,x0,y0,x1,y1,r,col,alpha=1,border=None,bw=4):
    key=(int(x1-x0),int(y1-y0),r,col,border,bw); sp=_rr(*key); put(fr,sp,(x0+x1)/2,(y0+y1)/2,alpha=alpha)
@functools.lru_cache(256)
def _rr(w,h,r,col,border,bw):
    S=2; im=Image.new('RGBA',(w*S,h*S),(0,0,0,0)); ImageDraw.Draw(im).rounded_rectangle([0,0,w*S-1,h*S-1],r*S,fill=hexc(col)+(255,),outline=hexc(border)+(255,) if border else None,width=bw*S if border else 0); return to_sprite(im.resize((w,h),Image.LANCZOS))
@functools.lru_cache(None)
def pic(path,w,h=None,round_=0):
    im=Image.open(path).convert('RGBA'); h=h or int(im.height*w/im.width); im=im.resize((w,h),Image.LANCZOS)
    if round_: m=Image.new('L',(w*2,h*2),0); ImageDraw.Draw(m).rounded_rectangle([0,0,w*2-1,h*2-1],round_*2,fill=255); im.putalpha(m.resize((w,h),Image.LANCZOS))
    return to_sprite(im)
def pop(t,t0,d=0.35,s=2.1): return back((t-t0)/d,s) if t>t0 else 0
def fadeout(t,t1,d=0.15): return 1-ss(t1-d,t1,t)

# ---------- frame ops
def cam(img,zoom=1,dx=0,dy=0,rot=0,blur=0):
    h,w=img.shape[:2]; k=W/w*zoom; M=cv2.getRotationMatrix2D((w/2,h/2),math.degrees(rot),k); M[0,2]+=W/2-w/2+dx; M[1,2]+=H/2-h/2+dy
    o=cv2.warpAffine(img,M,(W,H),flags=cv2.INTER_CUBIC,borderMode=cv2.BORDER_REFLECT)
    if blur: o=cv2.GaussianBlur(o,(0,0),blur)
    return o
_vg=None
def vignette():
    global _vg
    if _vg is None:
        y,x=np.mgrid[0:H,0:W]; r=np.hypot((x/W-.5)*1.15,(y/H-.5)*1.05); _vg=(1-np.clip((r-.38)/.42,0,1)**1.7*0.62).astype(np.float32)[...,None]
    return _vg
def grade(o,bloom=0.35,sat=1.12,con=1.06,sharp=0.55):
    f=o.astype(np.float32)
    if sharp: f+= (f-cv2.GaussianBlur(f,(0,0),1.6))*sharp
    f/=255
    sm=cv2.resize(f,(W//8,H//8),interpolation=cv2.INTER_AREA); hl=np.clip(sm-0.62,0,1)*1.6; hl=cv2.GaussianBlur(hl,(0,0),5)+0.6*cv2.GaussianBlur(hl,(0,0),16); f+=cv2.resize(hl,(W,H))*bloom
    g=f.mean(2,keepdims=True); f=g+(f-g)*sat; f=(f-0.42)*con+0.42; f*=vignette(); return np.clip(f,0,1.2)
_gr=np.random.default_rng(1).normal(0,0.012,(4,H//2,W//2)).astype(np.float32)
def grain(f,i): f+=cv2.resize(_gr[i%4],(W,H),interpolation=cv2.INTER_NEAREST)[...,None]; return f
_dust=np.random.default_rng(5).uniform(0,1,(46,5))
def dust(f,t,col=(0.55,0.8,1.0),a=0.5):
    for x,y,s,p,v in _dust:
        X=(x*1.2-.1+0.03*math.sin(t*.7+p*9))*W; Y=((y-t*(0.02+0.035*v))%1)*H; r=1.5+3.5*s; al=a*(0.35+0.65*abs(math.sin(t*(0.6+v)+p*6)))*0.55
        x0,y0=int(X),int(Y); R=int(r*2.2)
        if R<=x0<W-R and R<=y0<H-R:
            yy,xx=np.mgrid[-R:R+1,-R:R+1]; g=np.exp(-(xx*xx+yy*yy)/(r*r*0.8)).astype(np.float32)[...,None]*al; f[y0-R:y0+R+1,x0-R:x0+R+1]+=g*np.array(col,np.float32)
def flash(f,k,col=(1,1,1)):
    if k>0: f*=1-k; f+=np.array(col,np.float32)*k
def shake(t,t0,amp=26,d=0.4):
    if t<t0 or t>t0+d: return 0,0
    k=amp*(1-(t-t0)/d)**2; return k*math.sin((t-t0)*95),k*math.cos((t-t0)*77+1)
def rays(f,cx,cy,t,col=(0.2,0.6,1.0),a=0.25,n=14):
    y,x=np.mgrid[0:H//4,0:W//4].astype(np.float32); an=np.arctan2(y*4-cy,x*4-cx); r=np.hypot(x*4-cx,y*4-cy); m=(np.sin(an*n+t*1.3)>0).astype(np.float32); m=cv2.GaussianBlur(m,(0,0),1.5)*np.clip(1.1-r/1300,0,1); f+=cv2.resize(m,(W,H))[...,None]*np.array(col,np.float32)*a

# ---------- captions
@functools.lru_cache(512)
def cap_sprite(words,act,size=66):
    f=font(size,'Black'); gap=f.getlength(' ')*1.05; wd=[f.getlength(w) for w in words]; tw=sum(wd)+gap*(len(words)-1)
    if tw>900: return cap_sprite(words,act,int(size*900/tw))
    P=40; im=Image.new('RGBA',(int(tw)+2*P,int(size*1.3)+2*P),(0,0,0,0)); d=ImageDraw.Draw(im); x=P; y=P+size*0.62
    sh=Image.new('L',im.size,0); ImageDraw.Draw(sh).text((P,y+5),' '.join(words),font=f,fill=0)
    for i,w in enumerate(words):
        d.text((x,y+5),w,font=f,fill=(10,5,8,255),anchor='lm',stroke_width=int(size*0.13)); x+=wd[i]+gap
    x=P
    for i,w in enumerate(words): d.text((x,y),w,font=f,fill=(255,214,64,255) if i==act else (255,255,255,255),anchor='lm',stroke_width=int(size*0.11),stroke_fill=(16,7,10,255)); x+=wd[i]+gap
    x=P
    for i,w in enumerate(words): d.text((x,y),w,font=f,fill=(255,214,64,255) if i==act else (255,255,255,255),anchor='lm'); x+=wd[i]+gap
    return to_sprite(im)
def cap_events(phr,tm,maxc=21):
    ev=[]
    for p,(s,e) in zip(phr,tm):
        ws=p.split(); L=[len(w)+1.2 for w in ws]; tot=sum(L); ts=[];t=s
        for l in L: ts.append((t,t+(e-s)*l/tot)); t=ts[-1][1]
        grp=[];cur=[];n=0
        for i,w in enumerate(ws):
            if cur and n+len(w)>maxc: grp.append(cur);cur=[];n=0
            cur.append(i); n+=len(w)+1
        if cur: 
            if grp and len(cur)==1 and len(ws[cur[0]])<6: grp[-1]+=cur
            else: grp.append(cur)
        for g in grp: ev.append((ts[g[0]][0],ts[g[-1]][1],tuple(ws[i] for i in g),[ts[i] for i in g]))
    out=[]
    for i,(a,b,w,t) in enumerate(ev):
        nx=ev[i+1][0] if i+1<len(ev) else b+0.5; out.append((a,min(nx,b+0.45),w,t))
    return out
def captions(f,ev,t,y=1400,size=74):
    for a,b,w,ts in ev:
        if a<=t<b:
            act=max([i for i,x in enumerate(ts) if x[0]<=t] or [0]); k=0.86+0.14*back((t-a)/0.16,2.4) if t-a<0.16 else 1; put(f,cap_sprite(w,act,size),W/2,y,k); return

# ---------- render
class Video:
    def __init__(s,name,phr,segs,total,over,voice=None,tail=0.7,opts=None):
        """segs: (shot, first phrase, last phrase+1, dict(anchors=[(local t, phrase idx,'s'|'e')], cam=fn(lt,d)->(zoom,dx,dy,rot,blur)))"""
        s.name=name; spoken=[p[1] if isinstance(p,tuple) else p for p in phr]; phr=[p[0] if isinstance(p,tuple) else p for p in phr]; s.phr=phr; s.voice=voice; s.over=over
        if voice: s.T,vd=align(voice,spoken); s.total=max(vd,s.T[-1][1])+tail
        else: s.T=est(spoken,total); s.total=total+tail
        s.segs=[]
        n=len(segs)
        for i,sg in enumerate(segs):
            a=s.T[sg[1]][0] if i else 0.0
            if i: a=max(0,a-0.06)
            s.segs.append([sg[0],a,None,sg[3] if len(sg)>3 else {},sg[1]])
        for i in range(n): s.segs[i][2]=s.segs[i+1][1] if i+1<n else s.total
        for g in s.segs:   # sub-splits: 'at' overrides
            pass
        s.cap=cap_events(phr,s.T); s.sh={}
    def P(s,i): return s.T[i]
    def seg(s,t):
        for g in s.segs:
            if g[1]<=t<g[2]: return g
        return s.segs[-1]
    def local(s,g,t):
        S=s.shot(g[0]); d=g[2]-g[1]; an=[(0,0)]+[(s.T[p][0 if w=='s' else 1]-g[1],lt) for lt,p,w in g[3].get('anchors',[])]
        an=[a for i,a in enumerate(an) if i==0 or (a[0]>an[i-1][0]+0.05 and a[1]>an[i-1][1])]
        x=t-g[1]; sp=1.0
        rem=S.dur-0.04-an[-1][1]; need=d-an[-1][0]
        tail=min(1.0,rem/need) if need>0 else 1
        if x>=an[-1][0]: return an[-1][1]+(x-an[-1][0])*max(0.35,tail)
        for (x0,y0),(x1,y1) in zip(an,an[1:]):
            if x<x1: return y0+(x-x0)/(x1-x0)*(y1-y0)
        return x
    def shot(s,n):
        if n not in s.sh: s.sh[n]=Shot(s.name,n)
        return s.sh[n]
    def frame(s,i):
        t=i/FPS; g=s.seg(t); lt=t-g[1]; d=g[2]-g[1]; img=s.shot(g[0]).get(s.local(g,t))
        c=g[3].get('cam'); z,dx,dy,r,b=c(lt,d,t) if c else (1.0+0.05*lt/max(d,.1),0,0,0,0)
        # small punch at every cut
        z*=1+0.05*(1-eout(lt/0.22)) if g is not s.segs[0] else 1
        f=grade(cam(img,z,dx,dy,r,b),**g[3].get('grade',{}))
        if g[3].get('dust',0.5): dust(f,t,a=g[3].get('dust',0.5))
        s.over(s,f,t,g,lt,d)
        if g is not s.segs[0] and g[3].get('flash',0.35)>0: flash(f,g[3].get('flash',0.35)*(1-ss(0,0.12,lt)),(0.75,0.9,1))
        if g[3].get('cap',1): captions(f,s.cap,t,g[3].get('capy',1400))
        grain(f,i); return (np.clip(f,0,1)*255).astype(np.uint8)
    def still(s,ts,out):
        fs=[cv2.resize(s.frame(int(t*FPS)),(360,640),interpolation=cv2.INTER_AREA) for t in ts]; c=6; r=(len(fs)+c-1)//c; Z=np.zeros((r*640,c*360,3),np.uint8)
        for i,f in enumerate(fs): Z[(i//c)*640:(i//c+1)*640,(i%c)*360:(i%c+1)*360]=f
        cv2.imwrite(out,Z,[1,88])
    def render(s,out,audio=None,j=3,rng=None,crf=22):
        n=int(s.total*FPS); parts=[]; procs=[]; step=math.ceil(n/j)
        for k in range(j):
            a,b=k*step,min(n,(k+1)*step); fn=f'/tmp/{s.name}_{k}.mp4'; parts.append(fn); pid=os.fork()
            if pid==0:
                try:
                    p=subprocess.Popen(['ffmpeg','-y','-v','error','-f','rawvideo','-pix_fmt','bgr24','-s',f'{W}x{H}','-r',str(FPS),'-i','-','-c:v','libx264','-preset','medium','-crf',str(crf),'-maxrate','5600k','-bufsize','11200k','-pix_fmt','yuv420p','-threads','2',fn],stdin=subprocess.PIPE)
                    for i in range(a,b): p.stdin.write(s.frame(i).tobytes())
                    p.stdin.close(); p.wait(); os._exit(p.returncode)
                except Exception: import traceback; traceback.print_exc(); os._exit(1)
            procs.append(pid)
        bad=[os.waitpid(p,0)[1] for p in procs]; assert not any(bad),bad
        open(f'/tmp/{s.name}.txt','w').write(''.join(f"file '{p}'\n" for p in parts))
        cmd=['ffmpeg','-y','-v','error','-f','concat','-safe','0','-i',f'/tmp/{s.name}.txt']+(['-i',audio] if audio else [])+['-c:v','copy']+(['-c:a','aac','-b:a','192k','-shortest'] if audio else [])+['-movflags','+faststart',out]
        subprocess.run(cmd,check=True); return n/FPS

def pill(f,txt,cx,cy,size=46,bg='#0c0a1c',fg='#ffffff',border='#f0c35a',alpha=1,scale=1):
    put(f,_pill(txt,size,bg,fg,border),cx,cy,scale,0,alpha)
@functools.lru_cache(None)
def _pill(txt,size,bg,fg,border):
    m=re.match(r'^(\S+)\s(.*)$',txt); em=None
    if m and ord(m.group(1)[0])>0x2190 and not m.group(1)[0].isalnum(): em,txt=m.groups()
    fo=font(size,'Black'); w=fo.getlength(txt); q=emoji(em,int(size*1.1)) if em else None; e=q.shape[1]+size*.28 if em else 0; Wd=int(w+e+size*1.5); Hh=int(size*1.75); S=1
    im=Image.new('RGBA',(Wd+8,Hh+8),(0,0,0,0)); d=ImageDraw.Draw(im); d.rounded_rectangle([4,4,Wd+3,Hh+3],Hh/2,fill=hexc(bg)+(235,),outline=hexc(border)+(255,),width=max(3,size//12)); d.text((4+size*.75+e,4+Hh/2),txt,font=fo,fill=hexc(fg),anchor='lm')
    sp=to_sprite(im)
    if em: hh,ww=q.shape[:2]; y=(sp.shape[0]-hh)//2; x=int(4+size*.62); sp[y:y+hh,x:x+ww]=sp[y:y+hh,x:x+ww]*(1-q[...,3:4])+q
    return sp
def head(f,t,t0,t1,txt,cy,size=120,c1='#ffffff',c2=None,ang=0,glow=None,sl=False,**k):
    """headline pop between t0..t1. sl: slam from large"""
    if t<t0 or t>t1: return
    x=t-t0; al=fadeout(t,t1,.12)
    if sl: sc=lerp(2.6,1,eout(x/.14)); al*=ss(0,.08,x); sx,sy=shake(t,t0+.12,16,.3)
    else: sc=0.55+0.45*back(x/.3,2.4); al*=ss(0,.08,x); sx=sy=0
    put(f,text(txt,size,c1,c2,glow=glow,**k),W/2+sx,cy+sy,sc*(1+.012*math.sin(t*5)),ang,al)
