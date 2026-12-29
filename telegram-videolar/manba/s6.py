import sys; sys.path.insert(0,'/home/user/kx')
from common import *
def dark(sc,back_=4.2):
    world('#0e1434',0.4); palace(back_)
def A(sc): # close-up
    dark(sc); k=king(); c=card('KS',h=.50,back='back_blue.png'); lantern(-1.35,1.6,3.0,power=22); lantern(1.35,1.6,3.0,power=22)
    stage_lights(300,340,130,(0,0,1.5)); cam=camera((0,-6.4,1.55),(0,0,1.45),58)
    def up(t):
        a=ss(.15,.5,t); p=ss(1.75,2.0,t)
        k.pose(R=lerp((-.34,-.3,.6),(-.48,-.44,1.20),a),Rd=(.02,-.1,1),Rp=(0,1,0),L=lerp((.30,-.32,.66),(.16,-.68,.98),p),hL='point' if p>.35 else 'fist',Ld=lerp((0,-.5,.5),(-.08,-1,.02),p),browd=.7,browa=.12,squint=.45*(1-p)+.15,smile=.055,skew=.022,mw=.095,mouth=.015+.06*abs(wob(t,2.1))*(1-ss(2.1,2.4,t))*ss(.1,.2,t),head=(.02-.02*p,.10*wob(t,.31)*(1-p),.08*(1-p)),blink=blinkf(t,.9),lean=(.06*p,0,0))
        c.location=(-.49+.0*a,lerp(-.35,-.50,a),lerp(.75,1.47,a)); c.rotation_euler=(-.1,.08,lerp(2.6,0,a)+.12*wob(t,.8)); 
        z=ss(1.7,2.05,t); setcam(cam,(0,lerp(lerp(-6.6,-6.0,clamp(t/1.7)),-4.35,back(z) if z>0 else 0),lerp(1.55,1.62,z)),(0,0,lerp(1.42,1.52,z)))
    return up
def cards_ring(n=9,h=1.15,r=2.0,seed=1):
    nm=['AS','KH','QD','JC','10S','AH','KD','QC','AD','KC','9H','6S'][:n]; return [card(x,h=h,back='back_blue.png') for x in nm]
def ringpose(cs,t,cy=.9,r=1.75,z0=2.1,sp=.35):
    for i,c in enumerate(cs): a=t*sp+i*2*math.pi/len(cs); c.location=(r*math.sin(a),cy+.75*math.cos(a),z0+.95*math.sin(i*2.4)+.10*wob(t,.45,i)); c.rotation_euler=(.18*wob(t,.3,i),.22*wob(t,.27,i*2),.45*math.sin(a)+.15*wob(t,.3,i))
def shuffle_cards(n=12): return [card('AS',h=.30,back='back_blue.png') for _ in range(n)]
def shufpose(sh,t,A_,B_,sp=2.2):
    A_=Vector(A_);B_=Vector(B_); n=len(sh)
    for i,c in enumerate(sh):
        x=(t*sp+i/n)%1; p=A_.lerp(B_,x); p.z+=.24*math.sin(x*math.pi); c.location=p; c.rotation_euler=(.5,lerp(-1.1,1.1,x)*1.2,x*math.pi*2)
def B(sc): # throne, shuffles
    dark(sc); throne(); k=king(loc=SEAT); cs=cards_ring(); sh=shuffle_cards(); stage_lights(340,340,140,(0,0,1.9)); point((0,.6,4.0),90,'#ffb347',.5)
    cam=camera((0,-7.4,1.8),(0,0,2.0),48)
    def up(t):
        ringpose(cs,t); s=ss(0,.2,t)*(1-ss(4.2,4.5,t)); j=.05*math.sin(t*14)
        k.pose(L=(.42,-.46,.72+j),R=(-.42,-.46,.72-j),hL='open',hR='open',Ld=(-.25,-.5,.7),Rd=(.25,-.5,.7),Lp=(-1,0,.4),Rp=(1,0,.4),browd=.5,squint=.35,smile=.055,skew=.02,mw=.10,mouth=.015+.06*abs(wob(t,2.2)),head=(-.04,.14*wob(t,.33),.06*wob(t,.45)),blink=blinkf(t,.4))
        b=Vector(SEAT); shufpose(sh,t,b+Vector((-.36,-.66,.84)),b+Vector((.36,-.66,.84)))
        z=eout(t/4.5,2); setcam(cam,lerp((.8,-8.0,1.6),(-.2,-6.7,2.0),z),(0,0,2.02))
    return up
def C(sc): # crowd to the door
    world('#0e1434',0.35); floor('#17153a',rough=.35); plane(12,8,tmat('wallC','girih_dark.png',(5.5,3.6),rough=.5),None,(0,4.6,4)); g=mat('gold','#e8a92f',rough=.25,metal=1)
    gl=mat('doorg','#ffd98a',emit=5.5,emit_col='#ffb84a'); plane(1.9,3.0,gl,None,(0,4.55,1.5)); 
    pts=[(-1.0,4.5,0),(-1.0,4.5,3.0),(-.7,4.5,3.45),(0,4.5,3.95),(.7,4.5,3.45),(1.0,4.5,3.0),(1.0,4.5,0)]; tube(pts,.10,g,None); mesh_obj('lun',[(p[0]*.97,4.54,p[2]) for p in pts[1:6]],[(0,1,2,3,4)],gl,None,smooth=False)
    dm=mat('doorw','#5a2f14',rough=.4,coat=.5); D_=[]
    for q in(-1,1):
        h=empty('hg',None,(q*1.0,4.38,0)); box(1.0,.08,3.0,dm,h,(-q*.5,0,1.5),bevel=.02); D_.append(h)
        for z in(.55,1.5,2.45): box(.72,.03,.62,mat('doorp','#7a431f',rough=.4,coat=.5),h,(-q*.5,-.05,z),bevel=.02); 
        sphere(.05,g,h,(-q*.88,-.09,1.45),seg=12)
    P=[]; ms=[]
    for i,(hd,k) in enumerate((('a','sirdaryo'),('b','toshvil'),('c','samarqand'),('d','surxon'),('e','andijon'),('f','qashqa'))):
        for ph in(0,1): ms.append(bake(lambda k=k,ph=ph:hero(k,lite=True).pose(R=(-.40,-.45,1.15) if ph else (-.40,.2,.7),L=(.40,.2,.7) if ph else (.40,-.45,1.15),mouth=.09,smile=.05,lean=(.16,0,0))))
    r=random.Random(12)
    for i in range(70): x=r.uniform(-2.3,2.3); y=-9+i*.165+r.uniform(-.2,.2); P.append((inst(ms[r.randrange(12)],(x,y,0),math.pi,.62),x,y,r.random(),r.uniform(.92,1.1)))
    area((-3,-3,5),(0,1,.5),800,2,'#ffd9a8'); area((3,-2,4),(0,1,.5),420,2,'#6f9dff'); point((0,3.7,1.8),420,'#ffb84a',.6)
    cam=camera((0,-6.4,4.4),(0,2.4,1.1),44)
    def up(t):
        v=2.35
        for o,x,y,p,s in P:
            Y=y+t*v*s; k=ss(-1.5,3.6,Y); X=lerp(x,x*.33,k); o.location=(X,Y,.10*abs(math.sin(t*11+p*6.3))); o.rotation_euler=(0,.09*math.sin(t*11+p*6.3),math.pi+(X-x)*.1); hide(o,Y>4.35 or Y>lerp(9,3.7,ss(3.5,4.2,t)))
        cl=ss(3.4,4.3,t); 
        for q,h in zip((-1,1),D_): h.rotation_euler=(0,0,-q*lerp(1.95,0,cl))
        setcam(cam,lerp((0,-7.2,4.8),(0,-4.6,3.4),eout(t/5.5,1.6)),lerp((0,2.0,1.0),(0,3.4,1.5),eout(t/5.5,1.6)))
    return up
def D(sc): # laughs, throws cards at the camera
    dark(sc); k=king(); stage_lights(340,360,140,(0,0,1.5)); nm=['AS','KH','QD','JC','10S','AH','KD','QC','AD','KC','9H','6S','7D','8C']; r=random.Random(6)
    fl=[(card(n,h=.62,back='back_blue.png'),r.uniform(-1.15,1.15),r.uniform(-.2,1.9),r.uniform(0,.9),r.uniform(-6,6),r.uniform(-6,6)) for n in nm]; cam=camera((0,-6.4,1.4),(0,0,1.55),52)
    def up(t):
        la=1-ss(1.35,1.6,t); th=ss(1.45,1.75,t); b=abs(math.sin(t*10))
        k.pose(R=lerp(lerp((-.30,-.40,.66),(-.52,-.15,1.30),ss(1.2,1.45,t)),(-.30,-.72,1.10),th),L=lerp(lerp((.30,-.40,.66),(.52,-.15,1.30),ss(1.2,1.45,t)),(.30,-.72,1.10),th),hL='open',hR='open',Ld=(0,-.6,.8),Rd=(0,-.6,.8),Lp=(0,-1,-.4),Rp=(0,-1,-.4),mouth=lerp(.03+.03*abs(wob(t,1.7)),.07+.05*b,la),smile=.06,mw=lerp(.10,.125,la),squint=lerp(.35,.9,la),brow=.4*la,browd=.6*(1-la),head=lerp((.03,0,.06),(-.16+.06*b,.05*math.sin(t*4),.05*math.sin(t*3)),la),lean=(-.06*la+.10*th,0,0),bob=.03*b*la,blink=blinkf(t,.2)*(1-la))
        for c,x,z,dl,a,b_ in fl:
            s=clamp((t-1.62-dl*.55)/1.0); hide_tree(c,s<=0 or s>=1); e=s**1.5; c.location=(lerp(.0,x*.95,s**.6),lerp(-.6,-6.1,e),lerp(1.3,z*.75+.55,s**.7)); c.rotation_euler=(a*s*.7,b_*s*.5,a*.5*(1-s))
    return up
SHOTS=dict(A=(3.0,A),B=(5.2,B),C=(5.9,C),D=(5.6,D))
if __name__=='__main__': cli('s6',SHOTS)
