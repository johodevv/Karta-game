import sys; sys.path.insert(0,'/home/user/kx')
from common import *
GIRL=dict(female=True,robe='dress_atlas.png',sleeve_tex='dress_atlas.png',hat='doppi_red.png',skin='#ecb48c',blush='#e0605a',belt='#e8a92f',cuff='#e8a92f',eye='#3d2412',brow_w=.8,hair='#140d0b')
BOY=dict(robe='shirt_blue.png',hat='doppi_black.png',skin='#dfa277',belt='#2a1c12',cuff='#f4f4f4',eye='#33200f',brow_w=1.25)
def warm(sc):
    world('#2a1236',0.45); arch_wall(4.6,tex='girih_red.png',glow='#ff7ab0',emit=.55); floor('#2a0f2e',rough=.3)
def A(sc): # girl to the camera
    warm(sc); g=Char('girl',**GIRL); f=fan(['AS','AH','AD','AC'],g.arms['R']['wr'],(0,-.06,.10),h=.40)
    stage_lights(330,320,130,(0,0,1.4),rimc='#ff9ad0'); cam=camera((0,-6.6,1.6),(0,0,1.5),56)
    def up(t):
        k=ss(1.9,2.3,t); g.pose(R=(-.46,-.42,1.12),Rd=(-.05,-.2,1),Rp=(0,-1,0),L=lerp((.44,-.10,.62),(.30,-.60,1.02),k),hL='point' if k>.4 else 'fist',Ld=lerp((-.6,0,-.6),(-.05,-1,.05),k),Lb=(1,.3,-.4),head=(.02-.03*k,.12*wob(t,.33),.10-.12*k),browd=.75,brow=.15,squint=.35,smile=.05,mouth=.02+.05*abs(wob(t,1.9))*(1-ss(2.9,3.2,t)),mw=.085,skew=.015,blink=blinkf(t,.8),lean=(0,.04*wob(t,.5),0),gaze=(0,0))
        z=eout(t/3.4); setcam(cam,(0,lerp(-7.4,-5.7,z),1.6),(0,0,1.52))
    return up
def tab(sc):
    warm(sc); table3d((0,0,0),1.15,.78); g=Char('girl',loc=(-1.12,.62,.02),rot=.75,**GIRL); b=Char('boy',loc=(1.12,.62,.02),rot=-.75,**BOY); lantern(0,.5,3.9,power=26,s=1.1)
    stage_lights(380,320,150,(0,0,1.3),rimc='#ff9ad0'); return g,b
def B(sc): # slam x3
    g,b=tab(sc); cam=camera((0,-6.8,2.5),(0,.2,1.35),50)
    cs=[card(n,h=.52,back='back_red.png') for n in('KH','QH','AH')]; bf=fan(['6S','7C'],b.arms['L']['wr'],(0,-.06,.10),h=.36); gf=fan(['AD','AC','KS'],g.arms['L']['wr'],(0,-.06,.08),h=.34)
    T0=(.12,.50,.88)
    def up(t):
        s_=0
        for i,(c,t0) in enumerate(zip(cs,T0)):
            x=clamp((t-t0)/.22); hide_tree(c,t<t0); p=Vector((-.62,-.05,1.45)).lerp(Vector((-.05+.13*(i-1),-.35+.02*i,.80+.008*i)),x); p.z+=.25*math.sin(x*math.pi); c.location=p; c.rotation_euler=(lerp(0,-math.pi/2,x),0,lerp(1.4,.18*(i-1),x)); w=ss(t0-.18,t0,t)*(1-ss(t0+.05,t0+.3,t)); s_=max(s_,w)
        g.pose(R=lerp((-.32,-.42,1.02),(-.10,-.68,.86),s_) if s_<.99 else (-.10,-.68,.86),L=(.34,-.42,.98),Ld=(0,-.2,1),browa=.25*s_,squint=.3,smile=.055,mouth=.03+.05*s_,mw=.09,browd=.4,head=(.10,.18,.03),gaze=(.1,-.15),blink=blinkf(t,.4),lean=(.12*s_,0,0))
        j=sum(max(0,1-abs(t-t0-.24)/.12) for t0 in T0); n=sum(t>t0+.2 for t0 in T0)
        b.pose(L=(.36,-.40,1.0),Ld=(0,-.2,1),R=(-.34,-.40,.80),head=(.16-.06*j,-.2,.03),gaze=(-.1,-.35),brow=.25*n+.3*j,browa=-.12*n,widen=.35*n,mouth=.012+.035*n,smile=.03-.03*n,mw=.09,bob=.05*j,blink=0)
        z=eout(t/2.4); setcam(cam,lerp((.3,-7.3,2.7),(0,-6.3,2.35),z),(0,.2,1.32))
    return up
def B2(sc): # boy: proud -> face changes
    warm(sc); b=Char('boy',**BOY); stage_lights(320,330,130,(0,0,1.45),rimc='#ff9ad0'); cam=camera((0,-5.6,1.55),(0,0,1.5),62)
    cr=empty('pc',b.hc,(0,.02,.40),(-.08,0,0)); pm=mat('paper','#ffd23f',rough=.7); n=60;V=[];F=[]
    for i in range(n): a=2*math.pi*i/n; tr=abs(((i/n*7)%1)-.5)*2; V+= [(.30*math.sin(a),.30*math.cos(a),0),(.33*math.sin(a),.33*math.cos(a),.12+.15*(1-tr))]
    F=[(2*i,2*((i+1)%n),2*((i+1)%n)+1,2*i+1) for i in range(n)]; mesh_obj('pcrown',V,F,pm,cr,smooth=False); sw=[sphere(.026,mat('sweat','#9fdcff',rough=.05,coat=1,emit=.25),b.hc,seg=12,scale=(1,1,1.5)) for _ in range(3)]
    def up(t):
        k=ss(2.0,2.18,t); p=1-k
        b.pose(R=lerp((.12,-.38,.80),(-.36,-.34,1.18),k),L=lerp((-.12,-.42,.74),(.36,-.34,1.18),k),hL='open' if k>.5 else 'fist',hR='open' if k>.5 else 'fist',Ld=lerp((-1,0,.1),(-.5,-.1,1),k),Rd=lerp((1,0,.1),(.5,-.1,1),k),Lp=(0,1,0) if k>.5 else None,Rp=(0,1,0) if k>.5 else None,
            head=lerp((-.12,.10*wob(t,.5),.07),(.06,.03*math.sin(t*26),0),k),squint=.6*p,browd=.6*p,brow=.8*k,browa=-.45*k,smile=lerp(.06,-.03,k),mouth=lerp(.02+.03*abs(wob(t,1.6)),.10,k),mw=lerp(.12,.075,k),widen=k,gaze=(0,lerp(-.1,.02,k)),blink=blinkf(t,.3)*p,bob=.02*k*math.sin(t*30)*math.exp(-(t-2)*2) if k else .01*wob(t,1.4))
        cr.rotation_euler=(-.08,lerp(0,.35,k),0); cr.location=(.05*k,.02,.40-.02*k)
        for i,s in enumerate(sw): q=((t-2.1)*.8+i*.33)%1; hide(s,k<.9); x=(-.30,.32,.24)[i]; zz=.14-.28*q; s.location=(x,surf(x,zz)-.02,zz)
        z=ss(2.0,2.25,t); setcam(cam,(0,lerp(lerp(-6.4,-5.9,clamp(t/2)),-4.3,z),1.55),(0,0,lerp(1.42,1.50,z)))
    return up
def C(sc): # girls vs boys
    world('#1a1230',0.45); plane(20,40,mat('fl_p','#7a1f5a',rough=.3,coat=.4),None,(-10,0,0),(-math.pi/2,0,0)); plane(20,40,mat('fl_b2','#173f86',rough=.3,coat=.4),None,(10,0,0),(-math.pi/2,0,0)); arch_wall(5.4,glow='#ffb347',emit=.6)
    g=Char('girl',loc=(-.95,0,0),rot=.5,**GIRL); b=Char('boy',loc=(.95,0,0),rot=-.5,**BOY); n=num3d('VS',1.0,(0,.6,2.95),'#ffc22e')
    gf=fan(['AS','AH','AD'],g.arms['R']['wr'],(0,-.06,.10),h=.36); bf=fan(['KS','KH','KD'],b.arms['L']['wr'],(0,-.06,.10),h=.36)
    mg=[bake(lambda r=r,h=h:Char('g',lite=True,**{**GIRL,'robe':r,'sleeve_tex':r,'hat':h}).pose(R=(-.42,-.2,1.4),L=(.42,-.2,1.4),mouth=.07,smile=.05,mw=.09)) for r,h in(('dress_teal.png','doppi_violet.png'),('dress_red.png','doppi_green.png'),('dress_atlas.png','doppi_blue.png'))]
    mb=[bake(lambda r=r,h=h:Char('g',lite=True,robe=r,hat=h,skin='#dfa277').pose(R=(-.42,-.2,1.4),L=(.42,-.2,1.4),mouth=.08,smile=.05)) for r,h in(('shirt_blue.png','doppi_black.png'),('robe_green.png','doppi_blue.png'),('robe_orange.png','doppi_black.png'))]; P=[]
    for r in range(3):
        for i in range(3):
            for q,m in((-1,mg),(1,mb)): x=q*(.72+i*.80+.2*(r%2)); P.append((inst(m[(r+i)%3],(x,1.35+r*.95,0),-.18*q,.92),(r*3+i)*.21+q))
    area((-3,-3.6,3.4),(-.6,0,1.2),340,1.5,'#ffc0e0'); area((3,-3.6,3.4),(.6,0,1.2),340,1.5,'#a9c8ff'); area((0,2.4,4),(0,0,1.4),200,1.2,'#ffffff'); cam=camera((0,-7.4,2.0),(0,0,1.75),46)
    def up(t):
        en=ss(2.6,3.0,t); k=.5+.5*wob(t,.9)
        g.pose(R=lerp((-.40,-.42,1.05),(-.44,-.26,1.40),en),Rd=(0,-.1,1),L=(.36,-.12,.60),browa=.45*(1-en),squint=.35*(1-en),smile=.05,mouth=.03+.05*en,mw=.09,head=(0,.10*(1-en),.06*wob(t,.6)),blink=blinkf(t),bob=.08*en*abs(math.sin(t*8)))
        b.pose(L=lerp((.40,-.42,1.05),(.44,-.26,1.40),en),Ld=(0,-.1,1),R=(-.36,-.12,.60),browa=.45*(1-en),squint=.3*(1-en),smile=.045,mouth=.03+.05*en,mw=.10,head=(0,-.10*(1-en),.06*wob(t,.6,1)),blink=blinkf(t,1),bob=.08*en*abs(math.sin(t*8+1)))
        g.root.location.x=-.95-.05*k*(1-en); b.root.location.x=.95+.05*k*(1-en)
        for o,p in P: o.location.z=.12*abs(math.sin(t*6+p*3))
        n.scale=(back((t-.15)/.4) if t>.15 else .001,)*3; n.rotation_euler=(math.pi/2,0,.25*wob(t,.5))
    return up
D=phone_shot([(0,'chat0',None),(.95,'chat1',(0.47,0.285)),(1.15,'table0',None),(1.95,'table1',(0.78,0.155)),(2.35,'win2',None)],accent='#ff7ab0')
SHOTS=dict(A=(3.9,A),B=(1.9,B),B2=(3.8,B2),C=(6.4,C),D=(3.5,D))
if __name__=='__main__': cli('s5',SHOTS)
