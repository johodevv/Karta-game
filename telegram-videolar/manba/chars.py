from lib import *
import lib
from PIL import Image, ImageDraw, ImageFilter
HA,HB,HC=0.44,0.41,0.42   # head radii
HZ=0.37                   # head centre above neck pivot

def surf(x,z,eps=0.0):
    k=max(0.0,1-(x/HA)**2-(z/HC)**2)
    return -(HB*math.sqrt(k)+eps)

def skin_tex(key,skin,blush):
    fn=os.path.join(TEX,f'skin_{key}.png')
    if os.path.exists(fn): return fn
    W,H=1024,512; im=Image.new('RGB',(W,H),skin); ov=Image.new('L',(W,H),0); d=ImageDraw.Draw(ov)
    # sphere uv: u=angle/2pi (x=sin a..) handled by lathe -> front u=.5 ; v from bottom
    for s in (-1,1):
        cx=W*(0.5+s*0.105); cy=H*(1-0.415); d.ellipse([cx-52,cy-34,cx+52,cy+34],fill=150)
    cx=W*.5; cy=H*(1-.47); d.ellipse([cx-26,cy-20,cx+26,cy+20],fill=90)
    ov=ov.filter(ImageFilter.GaussianBlur(22))
    im.paste(Image.new('RGB',(W,H),blush),(0,0),ov); im.save(fn); return fn

def shell_mesh(fn,seg=96,rings=64):
    V=[];F=[]
    for i in range(rings+1):
        th=math.pi*i/rings
        for j in range(seg):
            ph=2*math.pi*j/seg
            V.append(fn(math.sin(th)*math.sin(ph),-math.sin(th)*math.cos(ph),math.cos(th)))
    for i in range(rings):
        for j in range(seg):
            a=i*seg+j;b=i*seg+(j+1)%seg;c=(i+1)*seg+(j+1)%seg;d=(i+1)*seg+j
            F.append((a,d,c,b))
    return V,F

def sq(n,rot=0):
    def f(a):
        a+=rot; s,c=abs(math.sin(a)),abs(math.cos(a)); return 1/((s**n+c**n)**(1/n))
    return f

def hand_mesh(kind,m,parent,side):
    """fingers +Z, palm normal -Y, thumb toward side*-x"""
    g=empty('hand_'+kind,parent)
    sphere(1,m,g,(0,0,0.055),scale=(0.072,0.045,0.075),seg=20)
    fx=[-0.05,-0.017,0.017,0.05]
    if kind=='open':
        for i,x in enumerate(fx):
            ln=[0.10,0.125,0.12,0.095][i]
            tube([(x,0,0.09),(x*1.35,-0.01,0.09+ln*0.6),(x*1.6,-0.005,0.09+ln)],0.0205,m,g,taper=[1,1,0.85],res=4)
            sphere(0.0185,m,g,(x*1.6,-0.005,0.09+ln),seg=12)
        tube([(-side*0.05,0,0.03),(-side*0.105,-0.015,0.065),(-side*0.125,-0.02,0.11)],0.022,m,g,res=4); sphere(0.021,m,g,(-side*0.125,-0.02,0.11),seg=12)
    elif kind in('point','fist','hold'):
        for i,x in enumerate(fx):
            if kind=='point' and i==(0 if side>0 else 3):
                tube([(x,0,0.09),(x*1.1,0,0.16),(x*1.1,0,0.215)],0.022,m,g,res=4); sphere(0.022,m,g,(x*1.1,0,0.215),seg=12); continue
            tube([(x,-0.005,0.10),(x,-0.05,0.13),(x,-0.075,0.085),(x,-0.05,0.055)],0.0215,m,g,res=4)
        tube([(-side*0.055,0,0.03),(-side*0.07,-0.06,0.06),(-side*0.01,-0.095,0.085)],0.0225,m,g,res=4); sphere(0.0225,m,g,(-side*0.01,-0.095,0.085),seg=12)
    return g

class Char:
    def __init__(s,name='c',skin='#e2a57c',blush='#d9604a',robe='robe_andijon.png',sleeve=None,sleeve_tex=None,hat='doppi_black.png',hair='#17110e',
                 eye='#4a2a14',beard=False,mustache=False,brow_w=1.0,female=False,belt='#b8332b',cuff='#e0b25a',crown=False,helmet=None,scale=1.0,parent=None,loc=(0,0,0),rot=0,fat=1.0,lite=False,boots='#1a1210',wide=1.0,vest=None,jacket=None):
        s.n=name; s.root=empty(name,parent,loc,(0,0,rot),scale); s.body=empty(name+'_b',s.root); s.lite=lite
        seg=28 if lite else 48
        s.skin=mat('skin_'+skin,skin,rough=0.48,sss=0 if lite else 0.12,tex=skin_tex(skin.strip('#'),skin,blush),spec=0.35)
        s.skinp=mat('skinp_'+skin,skin,rough=0.5,sss=0 if lite else 0.12,spec=0.35)
        hairm=mat('hair_'+hair,hair,rough=0.45,spec=0.4,sheen=0.2)
        rm=mat('rm_'+robe,tex=robe,rough=0.75,sheen=0.25,spec=0.2)
        slm=mat('sl_'+(sleeve_tex or sleeve or robe),sleeve or '#ffffff',tex=sleeve_tex if sleeve_tex else (None if sleeve else robe),rough=0.75,sheen=0.25,spec=0.2)
        gold=mat('gold','#e8a92f',rough=0.25,metal=1)
        f=fat; 
        prof=rprof([(0.0,0.085),(0.30*f,0.09),(0.355*f,0.115),(0.335*f,0.36),(0.285*f,0.60),(0.285*f,0.76),(0.265*f,0.88),(0.17,0.985),(0.10,1.04)],5)
        s.torso=lathe(prof[4:],rm,s.body,seg=seg,sx=1.0,scale=(1*wide,0.86,1))
        s.belt=lathe([(0.283*f,0.565),(0.303*f,0.58),(0.306*f,0.61),(0.303*f,0.64),(0.283*f,0.655)],mat('belt'+belt,belt,rough=0.7,sheen=.3),s.body,seg=seg,scale=(1*wide,0.87,1))
        if not lite:
            sphere(1,mat('belt'+belt,belt),s.body,(0,-0.265*f,0.61),scale=(0.05,0.035,0.045),seg=16)
            for q in (-1,1): tube([(q*0.01,-0.268*f,0.60),(q*0.045,-0.295*f,0.52),(q*0.06,-0.30*f,0.45)],0.022,mat('belt'+belt,belt),s.body,taper=[.7,1.1,1.3],res=3)
        bt=mat('boot'+boots,boots,rough=0.25,coat=0.4)
        s.feet=[sphere(1,bt,s.root,(q*0.135,-0.07,0.055),scale=(0.10,0.165,0.065),seg=20) for q in(-1,1)]
        # neck+head
        s.neck=lathe([(0.10,0.97),(0.095,1.1)],s.skinp,s.body,seg=20)
        s.head=empty(name+'_h',s.body,(0,0,1.03)); s.hc=empty('hc',s.head,(0,0,HZ))
        n=24 if lite else 40
        hp=[(HA*math.sin(math.pi*i/n),-HC*math.cos(math.pi*i/n)) for i in range(n+1)]
        s.skull=lathe(hp,s.skin,s.hc,seg=32 if lite else 64,scale=(1,HB/HA,1))
        # ears
        for q in(-1,1):
            sphere(1,s.skinp,s.hc,(q*0.43,0.03,-0.03),rot=(0,0,q*0.35),scale=(0.045,0.075,0.105),seg=16)
        # nose
        s.nose=sphere(1,s.skinp,s.hc,(0,surf(0,-0.075)-0.02,-0.075),scale=(0.062,0.06,0.052),seg=20)
        # eyes
        white=mat('eyew','#f7f4ee',rough=0.15,coat=0.6); iris=mat('iris_'+eye,eye,rough=0.2,coat=1.0,emit=0.05); pup=mat('pupil','#050404',rough=0.1,coat=1.0); hl=mat('hl','#ffffff',emit=3.0)
        R=0.118; s.eyes=[];s.lids=[];s.llids=[];s.socks=[];s.hls=[]
        lidm=s.skinp
        for q in(-1,1):
            x=q*0.158; z=0.045; y=surf(x,z)+0.062
            so=empty('sock',s.hc,(x,y,z),scale=1); so.scale=(1.0,0.92,1.16); s.socks.append(so)
            ev=empty('eye',so); s.eyes.append(ev)
            sphere(R,white,ev,seg=20 if lite else 32)
            def cap(ang,rr,m,par):
                k=10; pr=[(rr*math.sin(ang*(1-i/k)),rr*math.cos(ang*(1-i/k))) for i in range(k+1)]
                return lathe(pr,m,par,rot=(math.pi/2,0,0),seg=24)
            cap(math.radians(33),R*1.012,iris,ev); cap(math.radians(18.5),R*1.022,pup,ev)
            h=sphere(0.0185,hl,so,(0.036,-R*1.0,0.042),seg=12); h2=sphere(0.009,hl,so,(-0.03,-R*1.045,-0.03),seg=8); s.hls+= [h,h2]
            def lid(rr,m):
                k=10; pr=[(rr*math.sin(math.pi/2*(1-i/k)),rr*math.cos(math.pi/2*(1-i/k))) for i in range(k+1)]
                return lathe(pr,m,so,seg=24 if lite else 36)
            s.lids.append(lid(R*1.075,lidm)); ll=lid(R*1.06,lidm); s.llids.append(ll)
            if female:
                lm=mat('lash','#0b0808',rough=0.4)
                for k in range(5):
                    a=q*(-0.2+0.22*k)+q*0.15
                    p0=Vector((math.sin(a)*R*1.08,-math.cos(a)*R*1.08,0)); p1=p0*1.14+Vector((q*0.008,0,-0.012)); p2=p0*1.30+Vector((q*0.02,0,-0.045+0))
                    t=tube([p0,p1,p2],0.0075,lm,s.lids[-1],taper=[1.1,1,.25],res=2)
        # brows
        s.brows=[]
        brm=hairm
        for q in(-1,1):
            be=empty('brow',s.hc,(q*0.165,surf(q*0.165,0.215)-0.012,0.215)); s.brows.append(be)
            pts=[]
            for dx in(-0.085,-0.02,0.05,0.095):
                x=q*(0.165+dx); zz=0.215+0.018*(1-((dx-0.01)/0.09)**2)
                pts.append((x-q*0.165,surf(x,zz)-0.012-(surf(q*0.165,0.215)-0.012),zz-0.215))
            tube(pts,0.021*brow_w,brm,be,taper=[0.9,1.15,0.95,0.35],res=4)
        # hair shell
        if not beard or True:
            def hs(dx,dy,dz):
                x,y,z=HA*dx,HB*dy,HC*dz
                line=0.20+0.05*math.cos(x*9) if dy<0 else -0.22
                if dy<0.0: line=lerp(-0.12,0.26,ss(0.42,0.33,abs(x)))
                else: line=-0.24
                m=ss(-0.02,0.03,z-line)
                if dy<0.12 and abs(x)>0.36: m=ss(-0.02,0.03,z-lerp(-0.10,0.2,ss(0.43,0.36,abs(x))))
                k=lerp(0.955,1.045,m); return (x*k,y*k,z*k)
            V,F=shell_mesh(hs,48 if lite else 96,32 if lite else 64); s.hair=mesh_obj('hair',V,F,hairm,s.hc)
        if female:
            for q in(-1,1):
                for k in range(3):
                    x0=q*(0.30+0.05*k)
                    pts=[(x0,-0.10+0.05*k,-0.12),(q*(0.36+0.03*k),-0.20+0.06*k,-0.36),(q*(0.27+0.05*k),-0.34+0.05*k,-0.62),(q*(0.24+0.05*k),-0.35+0.05*k,-0.92)]
                    tube(pts,0.033,hairm,s.head if False else s.hc,taper=[1.1,1.1,1,0.6],res=4)
                    if not lite:
                        for i in range(9):
                            t=i/8; a=[Vector(p) for p in pts]; 
                            seg_=min(2,int(t*3)); u=t*3-seg_; p=a[seg_].lerp(a[seg_+1],u)
                            sphere(0.041*(1-0.3*t),hairm,s.hc,p,scale=(1,1,0.75),seg=12)
                        sphere(0.03,mat('gold','#e8a92f',rough=0.25,metal=1),s.hc,pts[-1],seg=12)
            for q in(-1,1): 
                sphere(0.022,gold,s.hc,(q*0.455,-0.01,-0.15),seg=12); sphere(0.03,mat('gemr','#d11d3a',rough=0.05,coat=1),s.hc,(q*0.455,-0.01,-0.20),scale=(1,1,1.3),seg=12)
        # beard
        s.has_beard=beard
        if beard:
            def bs(dx,dy,dz):
                x,y,z=HA*dx,HB*dy,HC*dz
                zb=-0.085+0.20*ss(0.18,0.42,abs(x))
                m=ss(-0.015,0.05,zb-z)*ss(0.45,0.12,dy)
                if dy<0:
                    e=(x/0.135)**2+((z+0.185)/0.062)**2; m*=ss(0.75,1.35,e)
                a=math.atan2(x,-(z-0.25)); gr=1+0.13*math.sin(a*34+3*z*7)*m
                off=0.045*m*gr*lerp(1,0.45,ss(0.2,0.42,abs(x))); k=lerp(0.955,1.0,ss(0,0.25,m))
                n=Vector((dx,dy,dz)).normalized()
                p=Vector((x*k,y*k,z*k))+n*off
                ch=m*ss(-0.12,-0.40,z)*math.exp(-(x/0.24)**2)
                p.z-=0.17*ch*gr; p.y-=0.05*ch
                return p
            V,F=shell_mesh(bs,220,150); s.beard=mesh_obj('beard',V,F,mat('beard'+hair,hair,rough=0.5,spec=0.45,sheen=0.3),s.hc)
        if mustache:
            for q in(-1,1):
                P=[]
                for x,z,o in((0.005,-0.128,0.03),(0.075,-0.135,0.045),(0.15,-0.125,0.035),(0.225,-0.075,0.02)): P.append((q*x,surf(x,z)-o,z))
                tube(P,0.036,hairm,s.hc,taper=[0.75,1.15,0.8,0.12],res=5)
        # hats
        if hat=='fur':
            def fh(dx,dy,dz):
                a=math.atan2(dx,dy); zz=max(-1,min(1,dz*1.6)); r=0.50*(1-abs(zz)**6*0.35)*math.sqrt(max(0,1-max(0,abs(dz)-0.62)/0.38))
                b=1+0.07*noise.noise(Vector((dx*9,dy*9,dz*9)))+0.05*noise.noise(Vector((dx*21,dy*21,dz*21)))
                return (r*math.sin(a)*b,r*math.cos(a)*b,0.17*zz*b)
            V,F=shell_mesh(fh,64 if lite else 120,40 if lite else 70); mesh_obj('fur',V,F,mat('fur','#17130f',rough=0.95,sheen=0.6),s.hc,(0,0.02,0.34),(-0.08,0,0))
        elif hat and not crown and not helmet:
            hm=mat('hat_'+hat,tex=hat,rough=0.7,sheen=0.3,spec=0.25)
            pr=rprof([(0.375,-0.03),(0.385,0.02),(0.36,0.13),(0.33,0.185),(0.24,0.225),(0.0,0.25)],5)
            s.hat=lathe(pr,hm,s.hc,(0,0.03,0.215),rot=(-0.10,0,0),seg=32 if lite else 72,sx=lambda a:sq(3.2,0)(a)*0.955)
        if hat=='fur': pass
        if crown: s._crown(gold)
        if helmet:
            hm=mat('helmet'+helmet,helmet,rough=0.25,coat=0.8)
            pr=rprof([(0.47,-0.02),(0.475,0.02),(0.46,0.14),(0.36,0.28),(0.18,0.355),(0.0,0.37)],6)
            s.hat=lathe(pr,hm,s.hc,(0,0.02,0.12),rot=(-0.12,0,0),seg=48)
            lathe([(0.45,-0.03),(0.56,-0.035),(0.565,-0.02),(0.46,0.0)],hm,s.hc,(0,-0.03,0.12),rot=(-0.12,0,0),seg=48,scale=(1,1.08,1))
            for x in(-0.09,0,0.09): tube([(x,-0.42,0.21),(x,-0.30,0.42),(x,-0.02,0.50),(x,0.28,0.42)],0.02,hm,s.hc,res=3)
        # mouth
        s.mz=-0.185; s.K=18
        md=mat('mouthd','#3a0a10',rough=0.5); th=mat('teeth','#fffaf0',rough=0.2,coat=0.5); tg=mat('tongue','#d9545a',rough=0.35)
        K=s.K; V=[(0,0,0)]*(3*3*(K+1)); F=[]
        for b in range(3):
            for r in range(2):
                for i in range(K):
                    a=b*3*(K+1)+r*(K+1)+i; F.append((a,a+1,a+K+2,a+K+1))
        me=bpy.data.meshes.new('mouth'); me.from_pydata(V,[],F)
        for m in(md,th,tg): me.materials.append(m)
        for p in me.polygons: p.material_index=p.index//(2*K); p.use_smooth=True
        s.mouth=bpy.data.objects.new('mouth',me); link(s.mouth,s.hc)
        s.lip=None
        # arms
        s.arms={}
        cf=mat('cuff'+cuff,cuff,rough=0.4,metal=0.6)
        for side,q in(('L',1),('R',-1)):
            up=lathe([(0.0,-0.02),(0.09,0.0),(0.105,0.1),(0.098,0.9),(0.09,1.0)],slm,s.body,seg=20)
            lo=lathe([(0.088,0.0),(0.095,0.4),(0.112,0.96),(0.10,1.0),(0.0,0.97)],slm,s.body,seg=20)
            el=sphere(0.09,slm,s.body,seg=16); sh=sphere(0.108,slm,s.body,seg=16)
            cu=lathe([(0.108,0.90),(0.118,0.92),(0.118,0.985),(0.108,1.0)],cf,s.body,seg=20)
            wr=empty('wrist'+side,s.body)
            H={}
            for k in((('fist','open','point') if not lite else ('fist',))): H[k]=hand_mesh(k,s.skinp,wr,q)
            s.arms[side]=dict(up=up,lo=lo,el=el,sh=sh,cu=cu,wr=wr,H=H,q=q)
        s.fat=f; s.wide=wide
        s.pose()
    def _crown(s,gold):
        n=96; V=[];F=[]; R=0.375
        rows=[(0.0,1.0),(0.0,1.06),(0.03,1.065),(0.045,1.03)]
        for i in range(n):
            a=2*math.pi*i/n; tri=abs(((i/n*8)%1)-0.5)*2; top=0.13+0.20*(1-tri)**1.15
            fl=1+0.12*(top-0.13)/0.2
            for r,z in((R*0.985,0),(R*1.03,0),(R*1.03,0.055),(R*1.0,0.065),(R*1.0*lerp(1,fl,.3),0.12),(R*fl*1.01,top),(R*fl*0.975,top),(R*0.965,0.10)):
                V.append((r*math.sin(a),r*math.cos(a),z))
        m=8
        for i in range(n):
            for k in range(m):
                a=i*m+k;b=i*m+(k+1)%m;c=((i+1)%n)*m+(k+1)%m;d=((i+1)%n)*m+k; F.append((a,b,c,d))
        g=empty('crown',s.hc,(0,0.02,0.235),(-0.08,0,0)); s.crown=g
        o=mesh_obj('crown',V,F,gold,g); 
        red=mat('gemr','#d11d3a',rough=0.05,coat=1); blu=mat('gemb','#1c58d8',rough=0.05,coat=1,emit=0.2); grn=mat('gemg','#12a06a',rough=0.05,coat=1)
        for k in range(8):
            a=2*math.pi*(k+0.5)/8; ff=1.12
            # spikes peak where tri=0 => (i/n*8)%1=.5
            sphere(0.032,gold,g,(R*ff*math.sin(a),R*ff*math.cos(a),0.345),seg=16)
            sphere(0.036,(red,blu)[k%2],g,(R*1.045*math.sin(a),R*1.045*math.cos(a),0.125),scale=(1,1,1.35),seg=16)
            a2=2*math.pi*k/8; sphere(0.02,grn,g,(R*1.035*math.sin(a2),R*1.035*math.cos(a2),0.03),seg=12)
        lathe([(0.365,0.02),(0.33,0.16),(0.2,0.25),(0,0.28)],mat('velvet','#6d0f1f',rough=0.8,sheen=0.6),g,seg=48)
    def set_mouth(s,w=0.11,op=0.0,curve=0.03,x0=0.0,teeth=1,zoff=0,skew=0.0):
        K=s.K; co=[]; mz=s.mz+zoff; op=max(op,0.0)
        th=0.0085
        T=[];B=[]
        for i in range(K+1):
            u=-1+2*i/K; x=x0+w*u; e=(1-abs(u)**2.6)
            base=mz+curve*(u*u-0.35)+skew*u
            T.append((x,base+(th*0.9+op*0.28)*e+0.001)); B.append((x,base-(th*0.9+op*0.78)*e-0.001))
        def P(x,z,eps): return (x,surf(x,z,eps),z)
        for r in(0,0.5,1):
            for i in range(K+1): x=T[i][0]; co.append(P(x,lerp(T[i][1],B[i][1],r),0.006))
        tt=0.036*teeth*min(1,op/0.05)
        for r in(0,0.5,1):
            for i in range(K+1):
                u=-1+2*i/K; x=x0+w*u*0.93; e=(1-abs(u)**2.6)
                top=T[i][1]-0.004*e; bot=max(B[i][1]+0.004,top-tt*(e**0.5)); co.append(P(x,lerp(top,min(top,bot),r),0.010 if op>0.02 else -0.03))
        for r in(0,0.5,1):
            for i in range(K+1):
                u=-1+2*i/K; x=x0+w*u*0.62; e=max(0,1-u*u)
                bb=mz+curve*((0.62*u)**2-0.35)-(op*0.78)*(1-abs(0.62*u)**2.6)+0.004; tp=bb+op*0.34*e**0.5
                co.append(P(x,lerp(tp,bb,r),0.009 if op>0.03 else -0.03))
        s.mouth.data.vertices.foreach_set('co',[c for v in co for c in v]); s.mouth.data.update()
    def limb(s,A,sh,hd,bend=(0,0.3,-1),L1=0.27,L2=0.27,hdir=None,palm=None):
        sh=Vector(sh);hd=Vector(hd); d=hd-sh; D=min(d.length,(L1+L2)*0.999); d.normalize(); hd=sh+d*D
        b=Vector(bend); b=(b-d*b.dot(d)); b=b.normalized() if b.length>1e-5 else Vector((0,0,-1))
        a=(L1*L1-L2*L2+D*D)/(2*D); h=math.sqrt(max(0,L1*L1-a*a)); el=sh+d*a+b*h
        def put(o,p,q):
            v=q-p; o.location=p; o.rotation_mode='QUATERNION'; o.rotation_quaternion=v.to_track_quat('Z','Y'); o.scale=(1,1,v.length)
        put(A['up'],sh,el); put(A['lo'],el,hd); put(A['cu'],el,hd); A['el'].location=el; A['sh'].location=sh
        w=A['wr']; w.location=hd; w.rotation_mode='QUATERNION'
        z=Vector(hdir).normalized() if hdir is not None else (hd-el).normalized()
        pn=Vector(palm) if palm is not None else Vector((0,-1,0))
        y=-(pn-z*pn.dot(z)); 
        if y.length<1e-4: y=Vector((1,0,0))
        y.normalize(); x=y.cross(z); m=Matrix((x,y,z)).transposed(); w.rotation_quaternion=m.to_quaternion()
    def pose(s,L=(0.34,-0.16,0.52),R=(-0.34,-0.16,0.52),hL='fist',hR='fist',Ld=None,Rd=None,Lp=None,Rp=None,Lb=(0.6,0.4,-1),Rb=(-0.6,0.4,-1),
             head=(0,0,0),gaze=(0,0),blink=0,squint=0,brow=0,browa=0,browd=0,mouth=0.0,smile=0.03,mw=0.11,mx=0,skew=0,teeth=1,lean=(0,0,0),bob=0,squash=1,widen=0,eye=1.0):
        """head=(pitch down+, yaw +left(viewer right), roll) radians ; gaze=(x,z) ; brow raise ; browa inner-down angle (angry +); browd diff"""
        if s.lite: hL=hR='fist'
        s.body.location=(0,0,bob); s.body.rotation_euler=lean; k=1/math.sqrt(squash); s.body.scale=(k,k,squash)
        A=s.arms; f=s.fat*s.wide
        def tilt(h,d,q):
            if h=='point' and d is not None and d[1]<-0.55*math.sqrt(sum(c*c for c in d)): return (d[0]+0.16*q,d[1],d[2]+0.62)
            return d
        Ld=tilt(hL,Ld,-1); Rd=tilt(hR,Rd,1)
        s.limb(A['L'],(0.245*f,0,0.87),L,Lb,hdir=Ld,palm=Lp); s.limb(A['R'],(-0.245*f,0,0.87),R,Rb,hdir=Rd,palm=Rp)
        for side,h in(('L',hL),('R',hR)):
            for k_,g in A[side]['H'].items(): g.scale=(1,1,1) if k_==h else (1e-4,1e-4,1e-4)
        s.head.rotation_euler=(head[0],head[2],head[1])
        for i,(e,l,ll,b) in enumerate(zip(s.eyes,s.lids,s.llids,s.brows)):
            q=(-1,1)[i]
            e.rotation_euler=(-gaze[1],0,gaze[0]); 
            up=math.radians(lerp(-50-14*widen,58,clamp(blink+0.32*squint*0.8)))
            l.rotation_euler=(up+(-gaze[1]*0.35 if blink<.5 else 0),0,0); 
            ll.rotation_euler=(math.radians(180+lerp(56,20,clamp(squint+blink*0.3))),0,0)
            s.socks[i].scale=(1.0*eye,0.92,1.16*eye)
            b.location.z=0.215+0.05*brow+0.045*browd*q; b.rotation_euler=(0,q*(browa)*-1,0)
        for h in s.hls: h.hide_render=blink>0.6
        s.set_mouth(mw,mouth,smile,mx,teeth,skew=skew)
