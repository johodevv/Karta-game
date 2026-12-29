import sys; sys.path.insert(0,'/home/user/kx')
from common import *
BLD=dict(robe='vest.png',sleeve='#33435e',hat=None,helmet='#ffb01c',skin='#dca077',mustache=True,belt='#1b2438',cuff='#5a6b88',eye='#3b2413',brow_w=1.2)
HOME=dict(robe='robe_green.png',hat='doppi_black.png',skin='#e4a97f',belt='#c23a2b',eye='#4a2a14')
def snow(n,box_,sd=3):
    m=mat('snow','#ffffff',emit=.8); r=random.Random(sd); return [(sphere(r.uniform(.012,.028),m,seg=8),r.uniform(-box_,box_),r.uniform(-3.4,3),r.random(),r.uniform(.6,1.3)) for _ in range(n)]
def upsnow(S,t):
    for o,x,y,p,v in S: o.location=(x+.15*math.sin(t*1.3+p*9),y,(1-((t*v*.28+p)%1))*4.6)
def hold(c,t,seed=0,**k):
    d=dict(L=(.13,-.44,.72),R=(-.13,-.44,.72),Ld=(-.3,-.3,.9),Rd=(.3,-.3,.9),Lp=(0,1,0),Rp=(0,1,0),head=(.24+.03*wob(t,.4,seed),.05*wob(t,.27,seed),.04*wob(t,.33,seed)),gaze=(.08*wob(t,.9,seed),-.38),blink=blinkf(t,seed),smile=.03,mouth=.01,mw=.09,bob=.01*wob(t,.6,seed)); d.update(k); c.pose(**d)
def RU(sc):
    world('#22355f',0.35); plane(40,40,mat('snowf','#dfe9fa',rough=.85,sheen=.2),rot=(-math.pi/2,0,0))
    for i,(x,w,h,tx,y) in enumerate(((-2.4,2.2,5.6,'win1.png',5),(0.1,2.0,7.4,'win3.png',6.4),(2.6,2.4,4.8,'win2.png',5))):
        box(w,1.2,h,mat('bl'+str(i),'#26324c',rough=.8),None,(x,y+.61,h/2),bevel=.01); plane(w,h,mat('wn'+tx,tex=tx,rough=.6,emit=.9,emit_tex=True),None,(x,y,h/2))
    yl=mat('crane','#ffb01c',rough=.4); box(.16,.16,6.4,yl,None,(1.55,3.6,3.2),bevel=.01); box(4.6,.14,.16,yl,None,(.35,3.6,5.9),bevel=.01); box(.5,.3,.4,mat('cw','#6b7486'),None,(2.4,3.6,5.7)); hk=tube([(-1.3,3.6,5.85),(-1.3,3.6,4.2)],.012,mat('cb','#222222'),None); sphere(.05,mat('rl','#ff2a1a',emit=8),None,(1.55,3.6,6.5))
    br=mat('brk',tex='brick_red.png',rough=.85)
    for z in range(3): box(1.7-.0*z,.75,.17,br,None,(0,.12,.10+z*.18),bevel=.015); 
    for q in(-1,1): box(.62,.62,.62+.2*(q>0),br,None,(q*1.45,.9,.33),rot=(0,0,.3*q),bevel=.015)
    box(1.8,.85,.05,mat('sncap','#f4f8ff',rough=.9),None,(0,.13,.63),bevel=.02)
    lp_=point((-1.4,-1.2,2.6),60,'#ffcf8a',.2); tube([(-1.4,-1.1,0),(-1.4,-1.1,2.55)],.03,mat('cb','#222222'),None); sphere(.09,mat('bulb','#ffe2a0',emit=12),None,(-1.4,-1.12,2.6),seg=16)
    c=Char('bld',loc=(0,-.12,.60),**BLD); ph=smallphone(c.body,(0,-.50,.84),(.62,0,math.pi),.40); fl=point((0,-.85,1.75),7,'#9fd0ff',.15)
    area((2.6,-3.4,3.2),(0,0,1.3),190,1.5,'#8fb4ff'); area((-2.2,-3.8,2.6),(0,0,1.3),150,1.3,'#ffd9a8'); area((1.6,2.2,3.4),(0,0,1.6),200,1,'#6f9dff'); S=snow(110,2.6)
    cam=camera((0,-7.2,2.0),(0,0,1.55),52)
    def up(t):
        upsnow(S,t); ti=1-ss(1.2,2.0,t); y=math.sin(clamp((t-.5)/1.1)*math.pi)
        hold(c,t,0,mouth=lerp(.01,.02,ti)+.09*y,smile=.03*(1-y),squint=.55*y+.2*ti,brow=.5*y,browa=-.35*ti,head=(.24-.22*y,.05*wob(t,.27),.05*wob(t,.33)+.05*ti),gaze=(0,-.38*(1-y)))
        z=eout(t/5,2); setcam(cam,lerp((-.5,-7.8,2.2),(.15,-6.6,1.95),z),(0,0,1.6))
    return up
def UZ(sc):
    world('#2a1a3a',0.45); floor('#5a3a22',rough=.9,coat=0); plane(9,4.4,tmat('clay','brick_clay.png',(4,2),rough=.9),None,(0,3.4,2.2))
    wd=mat('wood','#5a2f14',rough=.4,coat=.4); g=mat('gold','#e8a92f',rough=.25,metal=1)
    box(3.0,1.9,.12,wd,None,(0,.2,.50),bevel=.02); 
    for x in(-1.42,1.42):
        for y in(-.68,1.08): lathe(rprof([(.07,0),(.09,.1),(.06,.25),(.09,.42),(.07,.5)],4),wd,None,(x,y,0),seg=20)
    for x in(-1.42,1.42): box(.08,1.8,.08,wd,None,(x,.2,.98),bevel=.02); [tube([(x,y,.56),(x,y,.95)],.022,wd,None) for y in(-.5,-.1,.3,.7,1.05)]
    box(2.9,.08,.08,wd,None,(0,1.1,.98),bevel=.02); [tube([(x,1.1,.56),(x,1.1,.95)],.022,wd,None) for x in[-1.2+.3*i for i in range(9)]]
    pl=plane(2.7,1.7,mat('carpetm',tex='carpet.png',rough=.9,sheen=.3),None,(0,.2,.567),(-math.pi/2,0,0))
    box(.95,.55,.05,wd,None,(.92,-.30,.80),bevel=.02); [tube([(.92+a,-.30+b,.57),(.92+a,-.30+b,.79)],.025,wd,None) for a in(-.38,.38) for b in(-.2,.2)]
    wh=mat('china','#f6f7fb',rough=.12,coat=1); bl=mat('chinab','#1c49b8',rough=.12,coat=1)
    tp=empty('tp',None,(.74,-.30,.825)); lathe(rprof([(.05,0),(.085,.02),(.115,.08),(.10,.14),(.05,.165),(0,.17)],4),bl,tp,seg=32); sphere(.018,wh,tp,(0,0,.18),seg=10); tube([(.10,0,.06),(.16,0,.09),(.185,0,.14)],.018,bl,tp,taper=[1.3,1,.7]); tube([(-.10,0,.12),(-.17,0,.12),(-.16,0,.05),(-.105,0,.04)],.012,wh,tp)
    lathe(rprof([(.025,0),(.05,.02),(.075,.07)],3),wh,None,(1.0,-.42,.825),seg=24); nn=lathe(rprof([(0,.015),(.10,.02),(.13,.05),(.17,.045),(.18,.02),(.15,0)],3),mat('non','#d08a3c',rough=.6),None,(1.17,-.22,.825),seg=32)
    for i in range(3): lathe([(.18,0),(.18,.035),(0,.035)],mat('wmr','#e8323c',rough=.3,coat=.5),None,(-.95+.13*i,-.35,.60),rot=(math.pi/2-.5,0,.4*i),seg=20,arc=(0,math.pi)); 
    # grape pergola
    lf=mat('leaf','#3f8a34',rough=.6); gr=mat('grape','#5b2a86',rough=.2,coat=.8); r=random.Random(5)
    for x in(-1.9,1.9): tube([(x,1.6,0),(x,1.6,3.3)],.05,wd,None)
    tube([(-2.3,1.6,3.3),(2.3,1.6,3.3)],.05,wd,None); tube([(-2.3,-.2,3.35),(2.3,-.2,3.35)],.05,wd,None)
    lm=sphere(1,lf,seg=12); lm.hide_render=True
    for i in range(110): o=dup(lm,None,(r.uniform(-2.2,2.2),r.uniform(-.4,1.7),3.36+r.uniform(-.14,.16)),(r.random()*3,r.random()*3,r.random()*3),(r.uniform(.12,.19),r.uniform(.12,.17),.02)); o.hide_render=False
    gm=sphere(.036,gr,seg=10); gm.hide_render=True
    for bx,by in((-1.25,.9),(-.55,1.2),(.6,1.1),(1.35,.8)):
        for k in range(18): zz=k//4; o=dup(gm,None,(bx+r.uniform(-.09,.09)*(1-zz*.17),by+r.uniform(-.07,.07),3.18-zz*.065)); o.hide_render=False
    for x in(-1.55,1.55): lantern(x,.6,2.75,power=28,s=.8)
    c=Char('home',loc=(-.10,.15,.50),**HOME); ph=smallphone(c.body,(0,-.50,.84),(.62,0,math.pi),.40); fl=point((-.1,-.65,1.65),5,'#9fd0ff',.15)
    area((-2.6,-3.8,3.4),(0,0,1.3),330,1.6,'#ffd3a0'); area((2.8,-2.6,2.4),(0,0,1.2),120,1.3,'#ff9a6a'); area((1.6,2.6,3.0),(0,0,1.6),170,1,'#ffb347')
    cam=camera((0,-7.2,2.0),(0,0,1.55),52)
    def up(t):
        l=ss(.9,1.3,t)*(1-ss(2.4,2.8,t)); hold(c,t,2,mouth=.01+.08*l*abs(wob(t,3)),smile=.05,squint=.2+.5*l,mw=.10+.02*l,brow=.3*l,head=(.24-.10*l,.06*wob(t,.27),.06*wob(t,.4)+.05*l*wob(t,3)),bob=.02*l*abs(wob(t,3)))
        z=eout(t/5,2); setcam(cam,lerp((.5,-7.8,2.2),(-.15,-6.6,1.95),z),(0,0,1.6))
    return up
def VS(sc):
    world('#101430',0.4); plane(20,40,mat('fl_b','#16357c',rough=.3,coat=.4),None,(-10,0,0),(-math.pi/2,0,0)); plane(20,40,mat('fl_o','#8c3a12',rough=.3,coat=.4),None,(10,0,0),(-math.pi/2,0,0))
    arch_wall(5.4,tex='girih_dark.png',glow='#ffb347',emit=.6)
    a=Char('bld',loc=(-.98,0,0),rot=.55,**BLD); b=Char('home',loc=(.98,0,0),rot=-.55,**HOME); n=num3d('VS',1.0,(0,.6,2.95),'#ffc22e')
    ca=card('AS',parent=a.arms['R']['wr'],h=.46); ca.location=(0,-.05,.30); cb=card('AH',parent=b.arms['L']['wr'],h=.46); cb.location=(0,-.05,.30)
    mb=[bake(lambda hc=hc:Char('g',lite=True,**{**BLD,'helmet':hc,'mustache':hc!='#f4f4f4'}).pose(R=(-.42,-.2,1.4),L=(.42,-.2,1.4),mouth=.08,smile=.05)) for hc in('#ffb01c','#f4f4f4','#e2442a')]
    mh=[bake(lambda k=k:hero(k,lite=True).pose(R=(-.42,-.2,1.4),L=(.42,-.2,1.4),mouth=.08,smile=.05)) for k in('samarqand','sirdaryo','toshvil')]; P=[]
    for r in range(3):
        for i in range(3):
            for q,m in((-1,mb),(1,mh)): x=q*(.75+i*.82+.2*(r%2)); P.append((inst(m[(r+i)%3],(x,1.4+r*.95,0),-.18*q,.92),(r*3+i)*.21+q))
    area((-3,-3.6,3.4),(-.6,0,1.2),340,1.5,'#9fc0ff'); area((3,-3.6,3.4),(.6,0,1.2),340,1.5,'#ffc48a'); area((0,2.4,4),(0,0,1.4),200,1.2,'#ffffff')
    cam=camera((0,-7.4,2.0),(0,0,1.75),46); fl=point((0,-.3,1.5),0,'#fff2c0',.2)
    def up(t):
        k=(t*1.1)%1; c=ss(.1,.32,k)*(1-ss(.5,.9,k)) if t<3.6 else 0; en=ss(3.7,4.0,t)
        for ch,q in((a,-1),(b,1)):
            ch.root.location.x=q*lerp(1.02,.78,c); arm=lerp((q*-.36,-.36,1.0),(q*-.06,-.66,1.10),c); up_=lerp(arm,(q*-.42,-.22,1.42),en)
            kw=dict(R=up_,L=(.32,-.3,.6)) if q<0 else dict(L=up_,R=(-.32,-.3,.6))
            ch.pose(**kw,browa=.5*(1-en),mouth=.03+.06*c+.05*en,smile=lerp(-.01,.05,en),mw=.10,squint=.2,blink=blinkf(t,q),head=(.03,-q*.0,0),bob=.04*c+.08*en*abs(math.sin(t*8)),lean=(.10*c,0,0))
        fl.data.energy=130*max(0,1-abs(k-.33)/.10) if t<3.6 else 0
        for o,p in P: o.location.z=.12*abs(math.sin(t*6+p*3))
        n.scale=(back((t-.15)/.4) if t>.15 else .001,)*3; n.rotation_euler=(math.pi/2,0,.25*wob(t,.5))
    return up
SHOTS=dict(RU=(5.6,RU),UZ=(4.6,UZ),VS=(10.7,VS))
if __name__=='__main__': cli('s4',SHOTS)
