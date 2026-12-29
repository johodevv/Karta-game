import sys; sys.path.insert(0,'/home/user/kx')
from common import *
import s6
def board3d(loc=(0,3.2,2.7),w=3.7):
    h=w/1.4; e=empty('board',None,loc); box(w+.18,.18,h+.18,mat('bdf','#2a2140',rough=.3,coat=.6),e,(0,.11,0),bevel=.05)
    m=bpy.data.materials.new('scr'); m.use_nodes=True; nt=m.node_tree; b=nt.nodes.get('Principled BSDF'); t=nt.nodes.new('ShaderNodeTexImage'); b.inputs['Base Color'].default_value=(0,0,0,1); b.inputs['Roughness'].default_value=.4; nt.links.new(t.outputs['Color'],b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value=1.35
    plane(w,h,m,e,(0,0,0)); g=mat('gold','#e8a92f',rough=.25,metal=1); [sphere(.11,g,e,(x*(w/2+.06),0,z*(h/2+.06)),seg=16) for x in(-1,1) for z in(-1,1)]
    for x in(-1.2,1.2): tube([(x,.1,h/2),(x,.1,h/2+4)],.03,g,e)
    return e,t
def A(sc): # alarm
    world('#2a0508',0.35); palace(4.2,red=True); k=king(); L=stage_lights(260,300,110,(0,0,1.5)); r1=area((-2.6,-2.0,3.2),(0,0,1.3),0,1.2,'#ff2010'); r2=area((2.6,-2.0,3.2),(0,0,1.3),0,1.2,'#ff2010')
    bm=mat('bcn','#ff2010',rough=.2,emit=6); B_=[empty('bc',None,(x,1.2,3.35)) for x in(-1.35,1.35)]; [ (sphere(.17,bm,e,seg=20,scale=(1,1,1.1)),lathe([(.21,-.16),(.21,-.10),(.16,-.08)],mat('gold','#e8a92f',rough=.25,metal=1),e,seg=24)) for e in B_]
    cam=camera((0,-6.4,1.55),(0,0,1.45),58)
    def up(t):
        f=.5+.5*math.sin(t*2*math.pi*2.6); r1.data.energy=900*f; r2.data.energy=900*(1-f); 
        for l in L: l.data.energy=(260,110,300,180)[L.index(l)]*(.35+.25*f)
        s=ss(.28,.42,t); k.pose(head=(lerp(.16,-.06,s),lerp(.55,0,s)+.03*math.sin(t*31)*s*math.exp(-(t-.4)*2),0),gaze=(lerp(.4,0,s),0),widen=s,brow=.2+.8*s,browa=-.25*s,mouth=lerp(.005,.115,s),smile=lerp(.02,-.02,s),mw=lerp(.09,.08,s),R=lerp((-.32,-.36,.62),(-.44,-.36,1.12),s),L=lerp((.32,-.36,.62),(.44,-.36,1.12),s),hL='open' if s>.5 else 'fist',hR='open' if s>.5 else 'fist',Ld=(.25,-.2,1),Rd=(-.25,-.2,1),Lp=(0,-1,0),Rp=(0,-1,0),bob=.06*max(0,1-abs(t-.42)/.12),eye=1+.10*s)
        z=back((t-.28)/.35,1.4) if t>.28 else 0; setcam(cam,(0,lerp(-7.0,-4.1,z)+.15*ss(.7,2,t),lerp(1.6,1.62,z)),(0,0,lerp(1.45,1.60,z)),roll=.03*math.sin(t*9))
    return up
def B(sc): # scoreboard, crowd from behind
    world('#101634',0.4); palace(5.4,cols=True); bd,tx=board3d((0,3.4,3.05)); r=random.Random(3); P=[]
    ms=crowd_meshes(lambda c,i:c.pose(R=(-.46,-.05,1.45),L=(.46,-.05,1.45) if i%2 else (.36,-.1,.6)),('toshvil','qashqa','toshvil','samarqand','toshvil'))
    for rr in range(4):
        for c in range(-3,4): x=c*.86+(.43 if rr%2 else 0); P.append((inst(ms[r.randrange(5)],(x,-1.6+rr*.95,0),math.pi+r.uniform(-.25,.25)),r.random()))
    area((-3,-4,5),(0,0,.8),620,2,'#ffd9a8'); area((3,-3,4),(0,0,.8),300,2,'#6f9dff'); area((0,2.6,2.0),(0,-1,.8),260,2.4,'#ffb347')
    cam=camera((0,-7.2,2.4),(0,2,2.3),44); 
    for n in('sc69','sc70','sc71'): img('scr_'+n+'.png')
    def up(t):
        s='sc69' if t<1.75 else 'sc70' if t<2.5 else 'sc71'; tx.image=img('scr_'+s+'.png'); k=max(0,1-(t-1.75)/.25) if 1.75<=t<2.0 else max(0,1-(t-2.5)/.25) if t>=2.5 else 0; bd.scale=(1+.05*k,)*3; bd.rotation_euler=(0,.012*math.sin(t*40)*k,0)
        for o,p in P: o.location.z=(.10+.12*(t>1.75))*abs(math.sin(t*7+p*6)); o.rotation_euler.y=.06*math.sin(t*7+p*4)
        z=eout(t/3.6,1.6); setcam(cam,lerp((0,-7.6,2.5),(0,-5.4,2.7),z),lerp((0,2,2.25),(0,3,2.85),z))
    return up
def C(sc): # Qashqadaryo is losing the throne
    world('#1a1030',0.45); palace(4.0,red=True); th=throne(); q=hero('qashqa',loc=SEAT); stage_lights(360,320,140,(0,0,1.8)); rd=area((0,-4,.6),(0,0,1.6),0,2,'#ff3a1a'); cam=camera((0,-6.4,1.9),(0,0,1.95),50)
    def up(t):
        s=math.sin(t*34)*.018; th.rotation_euler=(0,.05*math.sin(t*7),0); q.root.rotation_euler=(0,.05*math.sin(t*7),0); q.root.location=Vector(SEAT)+Vector((s,0,0))
        q.pose(R=(-.56,-.40,.44),L=(.56,-.40,.44),head=(.02,.45*math.sin(t*5.5),.05*math.sin(t*7)),gaze=(.35*math.sin(t*5.5+.6),0),widen=1,brow=.8,browa=-.5,mouth=.07+.03*math.sin(t*13),smile=-.03,mw=.09,bob=.02*abs(math.sin(t*14))); rd.data.energy=260*(.5+.5*math.sin(t*12)); setcam(cam,(0,lerp(-7.0,-5.6,eout(t/2.4)),1.95),(0,0,1.98),roll=.02*math.sin(t*6))
    return up
def Q(sc): # everybody points at the viewer
    world('#1a1030',0.45); palace(4.6,cols=False); L=[hero(k,loc=(x,y,0),scale=.95,rot=r) for k,x,y,r in(('samarqand',0,-.1,0),('sirdaryo',-1.0,.35,.18),('surxon',1.0,.35,-.18))]; ms=crowd_meshes(lambda c,i:c.pose(R=(-.20,-.62,.98)),('toshvil','qoraqal','qashqa','andijon')); P=[(inst(ms[i],((i-1.5)*.95,1.45,.12)),i*.4) for i in range(4)]
    stage_lights(430,340,170,(0,0,1.3)); cam=camera((0,-6.2,1.5),(0,0,1.45),50)
    def up(t):
        for i,c in enumerate(L):
            s=ss(.12+.10*i,.30+.10*i,t); q=-1 if i!=2 else 1; a=lerp((q*.34,-.2,.6),(q*.10,-.68,1.02),back(s)); kw=dict(R=a,hR='point' if s>.4 else 'fist',Rd=lerp((-.2,-.8,-.3),(.03,-1,.02),s),L=(.34,-.2,.58)) if q<0 else dict(L=a,hL='point' if s>.4 else 'fist',Ld=lerp((.2,-.8,-.3),(-.03,-1,.02),s),R=(-.34,-.2,.58))
            c.pose(**kw,browa=.25,browd=.4,squint=.3,mouth=.02+.07*abs(wob(t,1.9,i))*(t<2.4),smile=.02,mw=.10,blink=blinkf(t,i*.7),head=(.0,0,.07*math.sin(t*2+i)),lean=(.05*s,0,0))
        for o,p in P: o.location.z=.12+.03*abs(math.sin(t*4+p))
        setcam(cam,(0,lerp(-6.8,-5.3,eout(t/3)),1.5),(0,0,1.42))
    return up
def E(sc): # king laughs on the throne, shuffling
    s6.dark(sc); throne(); k=king(loc=SEAT); sh=s6.shuffle_cards(12); cs=s6.cards_ring(8); stage_lights(340,340,140,(0,0,1.9)); point((0,.6,4.0),90,'#ffb347',.5); cam=camera((0,-6.6,1.7),(0,0,1.98),52)
    def up(t):
        s6.ringpose(cs,t,1.0,1.75,2.2,.5); j=.05*math.sin(t*14); b=abs(math.sin(t*10)); la=1-ss(1.9,2.2,t)
        k.pose(L=(.42,-.46,.72+j),R=(-.42,-.46,.72-j),hL='open',hR='open',Ld=(-.25,-.5,.7),Rd=(.25,-.5,.7),Lp=(-1,0,.4),Rp=(1,0,.4),brow=.4*la,browd=.6*(1-la),squint=lerp(.35,.9,la),smile=.06,skew=.02*(1-la),mw=lerp(.10,.125,la),mouth=lerp(.02+.06*abs(wob(t,2.1)),.07+.05*b,la),head=lerp((-.02,.12*wob(t,.4),.08),(-.18+.06*b,.05*math.sin(t*4),.05*math.sin(t*3)),la),bob=.02*b*la,blink=blinkf(t,.4)*(1-la)); bb=Vector(SEAT); s6.shufpose(sh,t,bb+Vector((-.36,-.66,.84)),bb+Vector((.36,-.66,.84)))
        z=eout(t/4,1.6); setcam(cam,lerp((-.7,-7.4,1.5),(.1,-5.7,1.95),z),(0,0,2.0))
    return up
def FL(sc): # players run in, fire light
    world('#3a1206',0.5); floor('#3a1608',rough=.4); arch_wall(6.2,tex='girih_red.png',glow='#ff8a2a',emit=1.0); P=[]; r=random.Random(9)
    ms=[bake(lambda k=k,ph=ph:hero(k,lite=True).pose(R=(-.40,-.45,1.15) if ph else (-.40,.2,.7),L=(.40,.2,.7) if ph else (.40,-.45,1.15),mouth=.09,smile=.06,browa=.3,lean=(.16,0,0))) for k in('toshvil','qashqa','sirdaryo','samarqand') for ph in(0,1)]
    for i in range(26): P.append((inst(ms[r.randrange(8)],(0,0,0),0,.95),r.uniform(-1.5,1.5),i*.62+r.uniform(-.15,.15),r.random()))
    area((-2.5,-4,4),(0,0,1),520,1.6,'#ffc07a'); area((2.5,-4,3),(0,0,1),320,1.4,'#ff8a3a'); area((0,4,4.5),(0,0,1),500,2,'#ff6a1a'); fl=point((0,-3,.5),0,'#ff7a1a',.5); cam=camera((0,-6.4,1.7),(0,0,1.25),44)
    def up(t):
        for o,x,y0,p in P: Y=((y0-t*3.0+5)%16.1)-5; o.location=(x,Y,.13*abs(math.sin(t*11+p*6.3))); o.rotation_euler=(0,.10*math.sin(t*11+p*6.3),0); hide(o,Y<-4.3 or Y>5.8)
        fl.data.energy=60+30*math.sin(t*23)+20*math.sin(t*37)
    return up
def FR(sc): # the one who only watches
    world('#2a2e36',0.35); floor('#1c1f25',rough=.5); arch_wall(5.0,glow='#5a6270',emit=.35); c=hero('sirdaryo',robe='robe_quilt.png',hat='doppi_black.png'); area((-2.4,-3.8,3.6),(0,0,1.2),210,1.6,'#cfd8e6'); area((1.8,2.4,3),(0,0,1.3),160,1,'#93a3bd'); cam=camera((0,-6.4,1.6),(0,0,1.35),44)
    def up(t):
        k=ss(.8,1.4,t); c.pose(head=(.22*k,.25*wob(t,.22)*(1-k),.05),gaze=(.3*wob(t,.4)*(1-k),-.3*k),browa=-.55,brow=.3,mouth=.006,smile=-.045,mw=.07,blink=blinkf(t,.3),L=(.16,-.40,.66),R=(-.16,-.40,.66),bob=-.03*k,lean=(.04*k,0,0))
    return up
def G(sc): # freeze, burst, king points
    world('#171034',0.45); palace(5.2); bd,tx=board3d((0,3.0,3.75),3.5); k=king(loc=(0,-.4,0)); stage_lights(330,340,140,(0,-.4,1.5)); bu=area((0,1.6,3.0),(0,-.6,1.4),0,2.2,'#ffc24a'); bu2=point((0,1.4,1.6),0,'#ffb030',.5); cam=camera((0,-7.2,1.8),(0,0,2.2),47)
    seq=[(0,'sc70'),(.18,'sc71'),(.36,'sc70'),(.54,'sc71'),(.72,'sc7q')]
    for _,n in seq: img('scr_'+n+'.png')
    def up(t):
        s=[n for a,n in seq if t>=a][-1]; tx.image=img('scr_'+s+'.png'); z=ss(.72,.82,t); j=max(0,1-(t-.72)/.3) if t>.72 else 0; bd.scale=(1+.06*j,)*3; bd.rotation_euler=(0,.02*math.sin(t*50)*(t<.72),0)
        bu.data.energy=900*z*(1+.6*j); bu2.data.energy=150*z; p=ss(1.5,1.72,t)
        k.pose(R=lerp((-.34,-.30,.62),(-.04,-.70,1.02),back(p)),hR='point' if p>.35 else 'fist',Rd=lerp((-.2,-.8,-.2),(.04,-1,.02),p),L=(.36,-.16,.62),head=(0,lerp(-.35,0,ss(1.1,1.4,t)),.05*wob(t,.5)),browd=.6,squint=.3,smile=.055,skew=.02,mw=.10,mouth=.015+.06*abs(wob(t,2.1))*(t<4.6),blink=blinkf(t,.6),lean=(.05*p,0,0)); zz=ss(1.45,1.8,t); setcam(cam,lerp((0,-7.6,1.9),(0,-6.0,1.75),zz),lerp((0,0,2.35),(0,0,1.95),zz))
    return up
SHOTS=dict(A=(2.0,A),B=(4.4,B),C=(2.5,C),Q=(3.1,Q),E=(4.0,E),FL=(5.8,FL),FR=(5.4,FR),G=(5.2,G))
if __name__=='__main__': cli('s7',SHOTS)
