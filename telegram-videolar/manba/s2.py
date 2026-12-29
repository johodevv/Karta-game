import sys; sys.path.insert(0,'/home/user/kx')
from common import *
import json
def uzmap(parent=None,s=0.30,hi='Andijon'):
    d=json.load(open('/home/user/kx/uz_regions.json')); e=empty('map',parent); cx,cy=64.9,41.0; out={}
    pal=['#2f5fb3','#2a7f86','#3d6fc0','#266f9a','#3a58a8','#2f8a7a','#4a66b8']
    for i,(n,rings) in enumerate(d.items()):
        col='#ff4a2a' if n==hi else pal[i%len(pal)]
        cu=bpy.data.curves.new(n,'CURVE'); cu.dimensions='2D'; cu.fill_mode='BOTH'; cu.extrude=0.10; cu.bevel_depth=0.008; cu.bevel_resolution=1; cu.offset=-0.008
        xs=[];ys=[]
        for r in rings:
            r=r[:-1]; sp=cu.splines.new('POLY'); sp.points.add(len(r)-1); sp.use_cyclic_u=True
            for p,(x,y) in zip(sp.points,r): X=(x-cx)*0.755*s; Y=(y-cy)*s; p.co=(X,Y,0,1); xs.append(X); ys.append(Y)
        cu.materials.append(mat('reg'+col,col,rough=0.35,coat=0.5,emit=0.6 if n==hi else 0.05)); o=bpy.data.objects.new(n,cu); link(o,e); out[n]=(o,((min(xs)+max(xs))/2,(min(ys)+max(ys))/2))
    return e,out
def star3d(r,m,parent,loc,rot=(math.pi/2,0,0),d=0.06):
    P=[]
    for i in range(10): a=math.pi/2+i*math.pi/5; k=r if i%2==0 else r*0.45; P.append((k*math.cos(a),k*math.sin(a)))
    V=[(x,y,-d*.4) for x,y in P]+[(x,y,d*.4) for x,y in P]+[(0,0,-d*1.6),(0,0,d*1.6)]; F=[(i,(i+1)%10,10+(i+1)%10,10+i) for i in range(10)]+[(20,(i+1)%10,i) for i in range(10)]+[(21,10+i,10+(i+1)%10) for i in range(10)]
    return mesh_obj('star',V,F,m,parent,loc,rot,smooth=False)
def A(sc): # silhouette + ?
    world('#0a0a18',0.12); floor('#0c0a16',rough=0.25)
    h=hero('andijon'); q=num3d('?',2.6,(0,1.1,2.35),'#ffb02e'); one=num3d('1',0.62,(0,-0.75,0.55),'#ff3a2a')
    r1=area((-1.9,2.2,2.6),(0,0,1.2),260,.8,'#ffb040'); r2=area((1.9,2.2,2.6),(0,0,1.2),260,.8,'#5f8dff'); sw=spot((0,-4.5,5),(0,0,1.2),0,16,0.5,'#ffe6c4',.2)
    cam=camera((0,-7.6,1.6),(0,0,1.75),52)
    def up(t):
        h.pose(head=(0.12,0,0),L=(0.30,-0.40,0.62),R=(-0.30,-0.40,0.62)); q.rotation_euler=(math.pi/2,0,0.35*wob(t,.35)); q.scale=(back(t/.5),)*3; hide(one,True)
        sx=1.6*math.sin(t*2.1); sw.location=(sx*0.4,-4.5,5); aim(sw,(sx,0,0.4)); sw.data.energy=900
        z=ss(0,3,t); setcam(cam,lerp((0,-8.2,1.6),(0,-7.0,1.6),z),(0,0,1.75))
    return up
def B(sc): # map
    world('#0a1030',0.45); plane(30,30,mat('sea','#101a45',rough=0.9,spec=0.05),loc=(0,0,-0.12),rot=(-math.pi/2,0,0))
    e,o=uzmap(); ax,ay=o['Andijon'][1]; st=star3d(0.24,mat('starm','#ffc21a',rough=0.3,emit=0.9,emit_col='#ff9a00'),None,(ax,ay,0.55),d=0.035); lt=point((ax,ay,0.6),0,'#ffb347',0.1)
    area((-3,-4,6),(0,0,0),420,3,'#ffe0b8'); area((4,3,4),(0,0,0),260,2,'#6f9dff'); area((0,5,3),(0,0,0),200,2,'#ffb060')
    beam=lathe([(0.055,0),(0.012,2.2)],mat('beam','#ffb52e',emit=0.8,alpha=0.22),None,(ax,ay,0.1),seg=20)
    cam=camera((0,-3,6),(0,0,0),45)
    def up(t):
        z=ss(0.1,2.6,t); z2=ss(2.6,6,t)
        setcam(cam,lerp(lerp((-0.05,-3.0,9.6),(ax-0.4,ay-1.9,2.9),z),(ax-0.05,ay-1.6,2.1),z2),lerp(lerp((-0.05,0.0,0),(ax-0.10,ay+0.10,0.22),z),(ax,ay+0.08,0.36),z2),42)
        o['Andijon'][0].location.z=0.10*ss(0.6,1.1,t)+0.03*wob(t,.8)*z; k=ss(1.7,2.0,t); st.location.z=0.55+0.05*wob(t,.7)+1.2*(1-back((t-1.7)/.5) if t>1.7 else 1); st.scale=(max(.001,k),)*3; st.rotation_euler=(math.pi/2-0.75,0,0.7*math.sin(t*2.2)); lt.data.energy=22*k; beam.scale=(k*(1+.15*wob(t,2)),)*2+(1,); hide(beam,k<.05)
    return up
def C(sc): # Qashqadaryo and army
    world('#1a1030',0.45); palace(5.2); throne(loc=(0,1.4,0)); q=hero('qashqa',loc=(0,1.35,0.80)); n=num3d('89',1.45,(0,2.6,3.85),'#ffb92e')
    ms=crowd_meshes(lambda c,i:c.pose(R=(-0.40,-0.25,1.25),L=(0.3,-0.3,0.6),mouth=0.07,smile=0.05,browa=0.3),('qashqa','qashqa')); P=[]; rnd=random.Random(2)
    ms2=[bake(lambda hh=hh:Char('g',lite=True,robe='robe_qashqa.png',hat=hh,skin='#d79a6e',mustache=hh!='doppi_red.png',belt='#20180f').pose(R=(-0.42,-0.2,1.40),L=(0.3,-0.3,0.6),mouth=0.07,smile=0.05,browa=0.3)) for hh in('doppi_green.png','doppi_red.png','doppi_black.png')]
    for r in range(3):
        for c in(-3,-2,-1,1,2,3):
            x=c*0.86+(0.1*r)*(1 if c>0 else -1); y=-0.5+r*0.95
            if abs(x)<1.15 and r>0: continue
            P.append((inst(ms2[rnd.randrange(3)],(x,y,0),-0.12*c),rnd.random(),r))
    stage_lights(420,360,170,(0,0.5,1.5)); point((0,1.8,4.0),120,'#ffb347',0.5); cam=camera((0,-8.0,2.4),(0,0.5,1.95),46)
    def up(t):
        q.pose(R=lerp((-0.36,-0.42,0.9),(-0.5,-0.25,1.45),ss(.3,.6,t)),hR='open',L=(0.52,-0.42,0.42),mouth=0.03+0.07*abs(wob(t,1.8)),smile=0.05,browa=0.25,squint=.2,mw=0.12,head=(-.05,.1*wob(t,.4),0),blink=blinkf(t))
        for o,p,r in P: o.location.z=0.13*abs(math.sin(t*5.2+(0 if r%2 else .5))); o.rotation_euler.y=0.05*math.sin(t*5.2+p)
        n.scale=(back((t-.1)/.5) if t>.1 else .001,)*3; z=eout(t/3.2); setcam(cam,lerp((0,-7.0,2.2),(0,-8.2,2.5),z),(0,0.5,1.95))
    return up
def C2(sc): # two teams
    world('#1a1030',0.45); palace(5.0); P=[]
    for q,k,rb in((-1,'toshvil','robe_blue.png'),(1,'samarqand','robe_green.png')):
        m=[bake(lambda hh=hh:hero(k,lite=True,hat=hh,mustache=hh!='doppi_black.png').pose(R=(-0.42,-0.2,1.40) ,L=(0.42,-0.2,1.40),mouth=0.08,smile=0.05)) for hh in('doppi_blue.png','doppi_black.png')]
        for r in range(3):
            for c in range(3-(r==0)):
                x=q*(0.62+c*0.62+0.12*r); y=-0.2+r*0.9; P.append((inst(m[(r+c)%2],(x,y,0.0),-0.1*q,0.88),q,(r*3+c)*.17))
    n1=num3d('69',0.95,(-0.92,-0.2,2.55),'#4aa8ff'); n2=num3d('61',0.95,(0.92,-0.2,2.55),'#4fe07f')
    stage_lights(420,360,170,(0,0.3,1.3)); cam=camera((0,-7.8,2.2),(0,0.2,1.65),46)
    def up(t):
        for o,q,p in P:
            t0=0.0 if q<0 else 1.15; a=ss(t0,t0+.3,t); o.location.z=0.16*a*abs(math.sin((t-p*.3)*5.5)); o.location.x=o.location.x
        n1.scale=(back(t/.4),)*3; n2.scale=(back((t-1.15)/.4) if t>1.15 else .001,)*3
    return up
def D(sc): # rain
    world('#1a2438',0.28); floor('#10151f',rough=0.12)
    h=hero('andijon'); n=num3d('1',1.0,(0,0.3,2.65),'#ff3a2a'); rm=mat('rain','#b8d4ff',rough=.2,emit=0.9,alpha=0.5); rnd=random.Random(4)
    dr=[(tube([(0,0,0),(0.01,0,0.24)],0.0045,rm,res=1),rnd.uniform(-2.2,2.2),rnd.uniform(-3.2,2.5),rnd.random(),rnd.uniform(.9,1.25)) for _ in range(120)]
    rg=mat('ring','#9fc4ff',rough=.1,emit=.5,alpha=.45); rs=[(lathe([(0.09,0.003),(0.10,0.006),(0.11,0.003)],rg,seg=20),rnd.uniform(-1.7,1.7),rnd.uniform(-3,1),rnd.random()) for _ in range(26)]
    area((-2.4,-3.6,3.6),(0,0,1.1),150,1.4,'#a9c6ff'); area((1.8,2.4,3.2),(0,0,1.3),320,.8,'#6f9dff'); area((0,-4,1.6),(0,0,1.2),40,1.5,'#ffd9b0'); 
    cam=camera((0,-7.2,1.6),(0,0,1.5),54)
    def up(t):
        h.pose(head=(0.30,0.06*wob(t,.3),0.03),gaze=(0.1*wob(t,.3),-0.3),browa=-0.6,brow=0.35,mouth=0.004,smile=-0.05,mw=0.06,blink=blinkf(t,.5),L=(0.24,-0.34,0.60),R=(-0.24,-0.34,0.60),bob=-0.012+0.012*wob(t,.45))
        for o,x,y,p,v in dr: z=(1-((t*v*1.7+p)%1))*4.6-0.2; o.location=(x,y,z)
        for o,x,y,p in rs: k=(t*1.6+p)%1; o.location=(x,y,0.004); o.scale=(.3+1.4*k,.3+1.4*k,1-k)
        n.rotation_euler=(math.pi/2,0,.25*wob(t,.3)); z=eout(t/5,1.5); setcam(cam,lerp((0,-7.6,1.7),(0,-6.4,1.5),z),(0,0,1.5))
    return up
def D2(sc): # all laugh
    world('#1a1030',0.45); palace(4.4,cols=False); L=[]
    for k,x,y,s,r in(('qashqa',0,0.1,1.0,0),('toshvil',-0.98,0.45,.95,.25),('samarqand',0.98,0.45,.95,-.25)): L.append(hero(k,loc=(x,y,0),scale=s,rot=r))
    ms=crowd_meshes(lambda c,i:c.pose(mouth=.09,smile=.06,R=(-0.4,-.2,1.3)),('sirdaryo','surxon','qoraqal')); P=[(inst(ms[i%3],((i-1.5)*1.0,1.6,.1)),i*.3) for i in range(4)]
    stage_lights(420,360,170,(0,0.3,1.3)); cam=camera((0,-5.6,0.75),(0,0,1.45),50)
    def up(t):
        for i,c in enumerate(L):
            b=abs(math.sin(t*9+i)); c.pose(R=lerp((-0.34,-.2,.55),(0.02,-0.62,0.98),1.0) if i!=1 else (-.30,-.35,.62),hR='point' if i!=1 else 'fist',Rd=(0.05,-1,-0.1) if i!=1 else None,L=(0.20,-0.36,0.62) if i!=1 else (0.10,-0.60,0.95),hL='open' if i!=1 else 'point',Ld=(-1,0,0) if i!=1 else (0,-1,-.1),Lp=(0,1,0),mouth=0.07+0.05*b,smile=0.06,mw=0.13,squint=0.9,brow=.5,head=(-0.12+0.06*b,0.06*math.sin(t*3+i),0.07*math.sin(t*4.5+i)),bob=0.03*b,lean=(-0.05-0.03*b,0,0))
        for o,p in P: o.location.z=0.1+0.07*abs(math.sin(t*8+p*5))
    return up
def F(sc): # clock + covered figure
    world('#140c22',0.4); palace(4.6,red=True,cols=True)
    g=mat('gold','#e8a92f',rough=.25,metal=1); fc=mat('face','#f7eed6',rough=.5,emit=.25); dk=mat('dkh','#1a1022',rough=.9,spec=.05); rd=mat('rdh','#e0202a',rough=.3,emit=.4)
    ck=empty('clock',None,(0,1.6,3.55)); R=1.22; lathe([(0,0),(R,0),(R,0.06)],fc,ck,rot=(math.pi/2,0,0),seg=72); lathe([(R*.98,-.05),(R*1.13,-.05),(R*1.16,.08),(R*1.05,.16),(R*.98,.10)],g,ck,rot=(math.pi/2,0,0),seg=72)
    for i in range(12):
        a=i*math.pi/6; tt=text3d(str(12 if i==0 else i),.24,.012,dk,ck,(R*.78*math.sin(a),-.075,R*.78*math.cos(a)),bevel=.002,font=FONT)
    for i in range(60):
        a=i*math.pi/30; box(.012 if i%5 else .026,.01,.05 if i%5 else .08,dk,ck,(R*.93*math.sin(a),-.065,R*.93*math.cos(a)),rot=(0,a,0),bevel=0)
    hh=empty('hh',ck,(0,-.09,0)); box(.07,.02,.62,dk,hh,(0,0,.26),bevel=.008); mh=empty('mh',ck,(0,-.12,0)); box(.05,.02,.95,dk,mh,(0,0,.40),bevel=.008); shh=empty('sh',ck,(0,-.145,0)); box(.018,.012,1.1,rd,shh,(0,0,.42),bevel=0); sphere(.06,g,ck,(0,-.15,0),seg=16)
    lathe([(0,0),(.80,0),(.80,.30),(.76,.34),(0,.34)],mat('pod2','#3a1420',rough=.3,coat=.5),None,(0,-.1,0),seg=48); lathe([(.81,.22),(.825,.26),(.81,.30)],g,None,(0,-.1,0),seg=48)
    def cl(dx,dy,dz):
        a=math.atan2(dx,dy); z=(dz+1)/2; r=float(np.interp(z,[0,.02,.12,.3,.46,.54,.62,.72,.82,.9,.96,.99,1],[0,.66,.60,.52,.46,.44,.47,.485,.44,.36,.24,.12,0])); f=1+.07*math.sin(a*9+z*2)*(1-z)+.02*math.sin(a*17); return (r*f*math.sin(a),r*f*math.cos(a),z*1.86)
    V,Fc=shell_mesh(cl,120,60); cloth=mesh_obj('cloth',V,Fc,mat('cloth','#b0122a',rough=.7,sheen=.8),None,(0,-.1,.34)); q=num3d('?',.62,(0,-.66,1.45),'#ffd23f')
    stage_lights(330,300,120,(0,0,1.5)); sp=spot((0,-4.2,6),(0,0,1.2),1600,24,.4,'#ffe2b8',.4); cam=camera((0,-7.6,2.0),(0,0,2.25),46)
    def up(t):
        m=57.2+2.8*clamp(t/5.6)*1.0; s=(t*2)%60; mh.rotation_euler=(0,m*math.pi/30,0); hh.rotation_euler=(0,(23+m/60)*math.pi/6,0); j=int(t*2)+back((t*2%1)/.3); shh.rotation_euler=(0,(j*6)*math.pi/180,0)
        k=.5+.5*abs(math.sin(t*math.pi*2)); ck.scale=(1+.012*(1-ss(0,.25,(t*2)%1)),)*3
        cloth.rotation_euler=(0.02*wob(t,.9),.03*wob(t,.7),0.05*wob(t,.5)); cloth.location.x=.012*math.sin(t*22)*(1 if (t%1.6)<.5 else 0); q.rotation_euler=(math.pi/2,0,.3*wob(t,.5)); z=ss(2.8,5.2,t); setcam(cam,lerp((0,-7.6,2.0),(0,-6.9,1.7),z),lerp((0,0,2.25),(0,0,2.05),z))
    return up
G=phone_shot([(0,'chat0',None),(1.55,'chat1',(0.47,0.285)),(1.75,'region',None),(2.45,'region_and',(0.27,0.82)),(2.95,'table0',None),(3.6,'table1',(0.78,0.155)),(4.0,'win',None)])
def H(sc): # not alone: others join, question
    world('#0f1024',0.35); floor('#12101f',rough=0.2); h=hero('andijon'); q=num3d('?',2.2,(0,1.9,2.95),'#ffb02e')
    fr=[hero(k,loc=(x,y,0),scale=.96,rot=r) for k,x,y,r in(('sirdaryo',-1.15,.35,.2),('surxon',1.15,.35,-.2))]
    area((-2.6,-3.6,3.8),(0,0,1.2),330,1.5,'#ffd9a8'); area((2.8,-1.8,2.2),(0,0,1.2),130,1.2,'#5f8dff'); area((1.6,2.6,3.2),(0,0,1.4),300,1,'#ffb347'); area((-2,2.6,2.6),(0,0,1.4),200,1,'#7aa0ff')
    cam=camera((0,-7.6,1.8),(0,0,1.85),50)
    def up(t):
        for i,c in enumerate(fr):
            a=ss(.15+.25*i,.55+.25*i,t); c.root.location.x=(-1,1)[i]*lerp(3.2,1.12,a); c.pose(bob=.08*abs(math.sin(t*10))*(1-a),R=lerp((-0.34,-.2,.55),(-0.46,-.2,1.35),a),L=lerp((0.34,-.2,.55),(0.46,-.2,1.35),a),mouth=.05*a,smile=.05,blink=blinkf(t,i+1),head=(0,(.2,-.2)[i]*a,0))
        k=ss(.6,1.0,t); u=ss(1.6,2.0,t)
        h.pose(head=(lerp(.25,-.03,k),.25*wob(t,.6)*k*(1-u),0),gaze=(.3*wob(t,.6)*(1-u),lerp(-.3,0,k)),mouth=lerp(.005,.05,k),smile=lerp(-.05,.05,k),mw=lerp(.06,.11,k),browa=lerp(-.5,0,k),brow=.4,R=lerp((-0.3,-.3,.55),(0.0,-.62,.95),u),hR='point' if u>.3 else 'fist',Rd=lerp((-.2,-.8,-.3),(.05,-1,.05),u),L=(.32,-.25,.55),blink=blinkf(t,.2))
        q.rotation_euler=(math.pi/2,0,.35*wob(t,.35)); q.scale=(max(.001,back((t-1.4)/.45) if t>1.4 else 0),)*3
    return up
SHOTS=dict(A=(2.0,A),B=(7.8,B),C=(3.8,C),C2=(5.1,C2),D=(3.4,D),D2=(2.2,D2),F=(7.4,F),G=(4.7,G),H=(6.4,H))
if __name__=='__main__': cli('s2',SHOTS)
