import sys; sys.path.insert(0,'/home/user/kx')
from common import *
def A(sc):  # crowd, lights go out, one remains
    world('#1a0508',0.25); floor('#12060a',rough=0.35)
    ms=crowd_meshes(lambda c,i:(c.pose(L=(0.42,-0.1,1.45),R=(-0.42,-0.1,1.45),mouth=0.06,smile=0.06,gaze=(0,0)))); one=crowd_meshes(lambda c,i:c.pose(),('andijon',))[0]
    rnd=random.Random(3); P=[]
    for r in range(9):
        for c in range(-6,7):
            x=c*0.95+(0.47 if r%2 else 0); y=r*1.05-0.6
            if abs(x)<0.6 and r==0: continue
            if abs(x)>1.4+0.62*(y+6)*0.75: continue
            P.append((inst(ms[rnd.randrange(len(ms))],(x,y,0),rnd.uniform(-.25,.25)),rnd.random(),x,y))
    A_=hero('andijon',loc=(0,-0.9,0)); 
    k1=area((-3,-5,6),(0,2,0),1500,3,'#ff4a33'); k2=area((4,-3,5),(0,3,0.5),1100,3,'#ff8a4a'); k3=area((0,9,5),(0,2,1),1200,4,'#ff2a1a')
    sp=spot((0.3,-4.6,5.0),(0,-0.9,0.9),0,24,0.35,'#ffe2b8',0.55); rim=area((0.8,1.2,3),(0,-0.9,1.3),0,0.8,'#ff5a3a')
    cam=camera((0,-7.5,4.6),(0,1.4,0.6),40)
    T0=1.35
    def up(t):
        off=ss(T0,T0+0.12,t); fl=1-off
        if T0-0.25<t<T0: fl*=0.35+0.65*(int(t*30)%2)
        k1.data.energy=1500*fl;k2.data.energy=1100*fl;k3.data.energy=1200*fl
        sp.data.energy=3300*ss(T0+0.2,T0+0.3,t); rim.data.energy=160*ss(T0+0.2,T0+0.3,t)
        for o,ph,x,y in P:
            o.location.z=0.16*abs(math.sin(t*7+ph*6.28)) ; o.scale=(1,1,1+0.05*math.sin(t*14+ph*12)); o.hide_render=t>T0+0.15
        g=ss(T0+0.4,T0+0.9,t)
        A_.pose(head=(0.05,0.55*wob(t,0.9)*g,0),gaze=(0.5*wob(t,0.9)*g,0),brow=0.6*g,browa=-0.35*g,mouth=0.02*g,smile=-0.03*g+0.02*(1-g),mw=0.06,widen=g,blink=blinkf(t,.4),bob=0.02*abs(wob(t,1.2)))
        z=ss(T0+0.1,T0+1.6,t); setcam(cam,lerp((0,-7.5,4.6),(0,-6.6,2.0),z),lerp((0,1.4,0.6),(0,-0.9,1.25),z),lerp(40,58,z))
    return up
def B(sc): # alone, 1 above, fights
    world('#0b0a1c',0.35); floor('#12101f',rough=0.25)
    A_=hero('andijon'); n=num3d('1',1.25,(0,0.35,2.62),'#ff3a2a',4.0)
    sw=card('6S',parent=A_.arms['R']['wr'],h=0.62,back='back_red.png'); sw.location=(0,-0.03,0.36)
    sh=card('AS',parent=A_.arms['L']['wr'],h=0.5); sh.location=(0,-0.09,0.08)
    sp=spot((0.5,-3.9,5.4),(0,0,1.0),2700,30,0.4,'#ffe6c4',0.5); area((-2.6,-1.5,1.6),(0,0,1.2),70,1,'#5f7dff'); area((1.6,2.2,2.6),(0,0,1.4),170,.8,'#ff6a4a'); area((0,-5,2),(0,0,1.1),35,2,'#ffd9b0')
    cam=camera((0,-7.4,1.7),(0,0,1.55),58)
    def up(t):
        c=(t*1.15)%1.0; k=int(t*1.15)
        sw_=ss(0.15,0.38,c)*(1-ss(0.55,0.95,c)); d=(-1)**k
        A_.root.rotation_euler.z=0.35*d*sw_; A_.root.location=(0.10*d*sw_,-0.10*sw_,0)
        A_.pose(R=lerp((-0.42,-0.18,1.25),(0.05,-0.62,0.75),sw_),Rd=lerp((-0.25,0.1,1),(0.75,-0.8,0.15),sw_),Rp=(0.5,-1,0),L=(0.22,-0.40,0.72),Ld=(0,0,1),Lp=(0,-1,0),head=(0.05,0.2*d*sw_,0.05*d),browa=0.45,brow=-0.1,mouth=0.05+0.10*sw_,smile=-0.02,mw=0.08,squint=0.25,blink=blinkf(t),lean=(0.10*sw_,0,0),bob=0.05*math.sin(c*math.pi))
        n.location.z=2.62+0.04*wob(t,0.5); n.rotation_euler=(math.pi/2,0,0.35*wob(t,0.3))
    return up
def C1(sc): # Qashqadaryo throne 89
    world('#1a1030',0.45); palace(4.0); throne()
    q=hero('qashqa',loc=SEAT); n=num3d('89',1.7,(0,1.55,3.95),'#ffb92e',3.5)
    c=fan(['AS','AH','AD','AC'],q.arms['R']['wr'],(0,-0.06,0.10),h=0.34)
    stage_lights(330,330,130,(0,0,1.8)); point((0,0.6,4.0),120,'#ffb347',0.5)
    for x in(-1.7,1.7): lantern(x,0.8,3.9,power=25)
    cam=camera((0,-7.6,1.75),(0,0,2.35),47)
    def up(t):
        z=eout(t/3.5); setcam(cam,lerp((0.9,-7.9,1.5),(0,-7.3,1.85),z),lerp((0,0,2.2),(0,0,2.4),z))
        q.pose(R=(-0.36,-0.42,0.98),Rd=(-0.05,-0.25,1),Rp=(0,-1,0.1),L=(0.52,-0.42,0.42),head=(-0.08,0.12*wob(t,0.35),0.06),browd=0.4,squint=0.35,smile=0.055,mouth=0.03+0.03*abs(wob(t,2.2)),mw=0.12,skew=0.015,bob=0.012*wob(t,2.2),blink=blinkf(t),gaze=(0.1,-0.1))
        n.scale=(back(t/0.5),)*3
    return up
def podium(x,y,h,col,parent=None):
    lathe([(0.0,0),(0.62,0),(0.62,h-0.04),(0.58,h),(0,h)],mat('pod'+col,col,rough=0.3,coat=0.5),parent,(x,y,0),seg=48); lathe([(0.63,h-0.12),(0.645,h-0.09),(0.63,h-0.05)],mat('gold','#e8a92f',rough=0.25,metal=1),parent,(x,y,0),seg=48)
def C2(sc):
    world('#1a1030',0.45); palace(4.0)
    podium(-0.78,0,0.75,'#1f4fae'); podium(0.82,0.1,0.5,'#1d6b3a')
    a=hero('toshvil',loc=(-0.78,0,0.75),scale=0.92,rot=0.12); b=hero('samarqand',loc=(0.82,0.1,0.5),scale=0.92,rot=-0.12)
    n1=num3d('69',0.95,(-0.78,0.25,3.05),'#59b4ff',3.0); n2=num3d('61',0.95,(0.82,0.35,2.78),'#5fe08a',3.0)
    stage_lights(420,330,150,(0,0,1.6)); cam=camera((0,-7.6,1.9),(0,0,1.85),47)
    def up(t):
        for c,o,ph,t0 in((a,n1,0,0.0),(b,n2,1.7,1.15)):
            e=back((t-t0)/0.45) if t>t0 else 0; o.scale=(max(0.001,e),)*3; j=max(0,math.sin((t-t0)*9))*math.exp(-(t-t0)*0.7) if t>t0 else 0
            c.pose(L=(0.42,-0.15,lerp(0.6,1.45,ss(t0,t0+.25,t))),R=(-0.42,-0.15,lerp(0.6,1.45,ss(t0+.05,t0+.3,t))),mouth=0.02+0.09*ss(t0,t0+.2,t),smile=0.05,mw=0.11,brow=0.5*ss(t0,t0+.2,t),bob=0.14*j,blink=blinkf(t,ph),head=(0,-0.12 if c is b else 0.12,0.05*wob(t,1,ph)))
    return up
def C3(sc): # Qoraqalpogiston falls
    world('#1a1030',0.45); palace(4.0); throne(loc=(0,0.6,0))
    q=hero('qoraqal'); n=num3d('4',1.15,(0,-0.4,2.75),'#ff7a3a',3.5)
    hat=None
    stage_lights(380,330,140,(0,0,1.4)); cam=camera((0,-7.6,1.9),(0,0,1.5),50)
    rnd=random.Random(5); stars=[sphere(0.05,mat('st','#ffd85a',emit=4),seg=8) for _ in range(5)]
    def up(t):
        # 0-0.35 sit shocked, 0.35-1.25 tumble, then sit dizzy on the floor
        s0=Vector((0,0.55,0.80)); s1=Vector((0,-1.1,0.02))
        a=clamp((t-0.35)/0.95); p=s0.lerp(s1,a); p.z=lerp(0.80,0.0,a)+0.9*math.sin(a*math.pi)*(1-a*0.4)
        q.root.rotation_mode='XYZ'; rot=2*math.pi*ss(0,1,a)
        # pivot around body centre
        cz=0.85; off=Vector((0,cz*math.sin(rot),cz-cz*math.cos(rot)))
        q.root.location=p+Vector((0,off.y,off.z)); q.root.rotation_euler=(rot,0,0)
        land=ss(1.28,1.34,t); sq_=1-0.28*land*math.exp(-(t-1.3)*5)*math.cos((t-1.3)*22) if t>1.28 else 1
        diz=ss(1.35,1.6,t)
        q.pose(L=lerp((0.5,-0.3,1.3),(0.42,-0.35,0.35),diz),R=lerp((-0.5,-0.3,1.3),(-0.42,-0.35,0.35),diz),hL='open',hR='open',mouth=lerp(0.11,0.03,diz),smile=lerp(-0.01,-0.05,diz),mw=0.08,widen=1-diz,brow=0.8-0.4*diz,browa=-0.5*diz,squash=max(0.6,sq_),head=(0.05,0.18*math.sin(t*5)*diz,0.16*math.cos(t*5)*diz),gaze=(0.45*math.cos(t*9)*diz,0.35*math.sin(t*9)*diz))
        for i,s in enumerate(stars):
            an=t*5+i*2*math.pi/5; hide(s,diz<0.3); s.location=(0.62*math.cos(an),-1.1+0.55*math.sin(an),1.95)
        e=back((t-1.55)/0.4) if t>1.55 else 0.001; n.scale=(max(.001,e),)*3
    return up
def D(sc): # background for the table: three last heroes in the dark
    world('#120a1c',0.4); floor('#160f26',rough=0.42); arch_wall(4.4,tex='girih_red.png',glow='#d02a18',emit=0.6)
    a=hero('sirdaryo',loc=(-1.05,0,0),scale=0.9,rot=0.25); b=hero('surxon',loc=(1.05,0,0),scale=0.9,rot=-0.25); c=hero('andijon',loc=(0,-0.75,0),scale=0.9)
    stage_lights(240,260,90,(0,0,1.0)); cam=camera((0,-7.8,2.0),(0,0,2.0),47)
    def up(t):
        g=ss(1.7,2.0,t)
        a.pose(head=(0.05,-0.35*g,0),gaze=(-0.4*g,-0.15*g),mouth=0.02+0.05*g*abs(wob(t,3)),smile=0.05,squint=0.3*g,R=(-0.34,-0.2,0.5),L=lerp((0.34,-0.2,0.5),(0.35,-0.55,0.95),g),hL='point',Ld=(0.6,-0.8,-0.1),blink=blinkf(t,1),bob=0.02*abs(wob(t,2))*g)
        b.pose(head=(0.05,0.35*g,0),gaze=(0.4*g,-0.15*g),mouth=0.02+0.05*g*abs(wob(t,3,1)),smile=0.05,squint=0.3*g,L=(0.34,-0.2,0.5),R=lerp((-0.34,-0.2,0.5),(-0.35,-0.55,0.95),g),hR='point',Rd=(-0.6,-0.8,-0.1),blink=blinkf(t,2),bob=0.02*abs(wob(t,2,1))*g)
        c.pose(head=(0.16+0.12*g,0.10*wob(t,0.6)*g,0),gaze=(0.3*wob(t,0.7),-0.25),browa=-0.5,brow=0.3,mouth=0.008,smile=-0.05,mw=0.06,blink=blinkf(t),L=(0.22,-0.32,0.62),R=(-0.22,-0.32,0.62))
    return up
def D2(sc): # close-up shame
    world('#120a1c',0.4); arch_wall(4.4,tex='girih_red.png',glow='#d02a18',emit=0.6); floor('#160f26')
    c=hero('andijon'); stage_lights(260,320,100,(0,0,1.4)); n=num3d('1',0.62,(-0.52,0.3,2.12),'#ff3a2a',4)
    cam=camera((0,-5.6,1.5),(0,0,1.42),70)
    def up(t):
        k=ss(0.15,0.5,t)
        c.pose(head=(0.18*k,0.22*wob(t,0.5),0.07),gaze=(0.45*wob(t,0.55),-0.3*k),browa=-0.6,brow=0.5,mouth=0.006,smile=-0.045,mw=0.06,blink=blinkf(t,.3),L=lerp((0.34,-0.2,0.5),(0.50,-0.10,1.36+0.03*math.sin(t*11)),k),hL='open',Ld=(-0.55,0.0,1),Lp=(-1,0,0),R=(-0.3,-0.3,0.55),bob=-0.02*k)
        setcam(cam,(0,lerp(-6.2,-5.0,eout(t/2.5)),1.5),(0,0,1.45)); n.rotation_euler=(math.pi/2,0,0.3*wob(t,.5))
    return up
E=phone_shot([(0,'chat0',None),(1.75,'chat1',(0.47,0.285)),(1.95,'region',None),(3.25,'region_and',(0.27,0.82)),(4.15,'table0',None),(5.3,'table1',(0.78,0.155)),(5.9,'table2',None),(6.45,'win',None)])
def F(sc): # wakes up
    world('#160c1c',0.4); floor('#140d20',rough=0.22)
    ms=crowd_meshes(lambda c,i:c.pose(L=(0.42,-0.1,1.45),R=(-0.42,-0.1,1.45),mouth=0.08,smile=0.06),('andijon','sirdaryo','andijon','surxon')); P=[]; rnd=random.Random(8)
    for r in range(4):
        for c in range(-3,4):
            x=c*1.0+(0.5 if r%2 else 0); y=1.6+r*1.05; P.append((inst(ms[rnd.randrange(4)],(x,y,0.12*r),rnd.uniform(-.2,.2)),rnd.random()))
    A_=hero('andijon'); n=num3d('1',1.1,(0,0.5,2.75),'#ff3a2a',4)
    sp=spot((0.3,-3.9,5.4),(0,0,1.0),2700,30,0.4,'#ffe6c4',0.5); area((-2.6,-1.5,1.6),(0,0,1.2),70,1,'#5f7dff'); area((0,-5,2),(0,0,1.1),45,2,'#ffd9b0'); rim=area((1.6,1.2,2.8),(0,0,1.4),160,.8,'#ff6a4a')
    b1=area((-4,0.5,5),(0,3.5,0.8),0,3,'#ffb347'); b2=area((4,0.5,5),(0,3.5,0.8),0,3,'#ff7a3a')
    cards=fan(['AS','KH','AH'],A_.arms['R']['wr'],(0,-0.06,0.10),h=0.36)
    cam=camera((0,-7.6,1.8),(0,0,1.7),54)
    def up(t):
        w=ss(2.1,2.5,t)
        A_.pose(head=(lerp(0.28,-0.08,w),0,0),gaze=(0,lerp(-0.35,0.0,w)),browa=lerp(-0.5,0.55,w),brow=lerp(0.3,-0.05,w),mouth=lerp(0.005,0.05,w),smile=lerp(-0.05,0.045,w),mw=lerp(0.06,0.10,w),skew=0.015*w,squint=0.3*w,R=lerp((-0.30,-0.25,0.5),(-0.46,-0.35,1.22),back(w)),Rd=lerp((-0.1,-0.5,-0.6),(-0.1,-0.15,1),w),Rp=(0,-1,0),L=lerp((0.3,-0.25,0.5),(0.36,-0.12,0.62),w),blink=blinkf(t),bob=0.03*w*abs(wob(t,1.6)))
        b1.data.energy=900*w; b2.data.energy=900*w
        for o,ph in P: o.location.z+=0; o.scale=(1,1,1+0.10*w*math.sin(t*13+ph*6)); hide(o,w<0.02)
        n.rotation_euler=(math.pi/2,0,0.5*wob(t,.35)); n.location.z=2.75+0.05*wob(t,.6)
    return up
SHOTS=dict(A=(3.6,A),B=(5.0,B),C1=(3.6,C1),C2=(4.0,C2),C3=(4.2,C3),D=(3.7,D),D2=(1.8,D2),E=(8.0,E),F=(5.9,F))
if __name__=='__main__': cli('s1',SHOTS)
