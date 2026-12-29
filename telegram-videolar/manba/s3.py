import sys; sys.path.insert(0,'/home/user/kx')
from common import *
# trump hearts, deck empty. Opponent: 9D.  A=7D  B=AH  C=7C  -> only C wins (checked with a full search)
MY=('7D','AH','7C')
def base(sc,cam_=True):
    world('#140f2c',0.45); arch_wall(4.6,glow='#ff9a3a',emit=.6); floor('#141031',rough=.3); table3d((0,0,0),1.55,.78); lantern(0,.9,4.0,power=30,s=1.2)
    r=Char('raqib',loc=(0.12,1.75,0.36),**RAQIB)
    ex=[]
    for i,n in enumerate(MY): ex.append(card(n,loc=((i-1)*.78,-1.02,.78+.40),rot=(-0.42,0,0),h=.92))
    op=card('9D',h=.56,back='back_red.png')
    area((-2.4,-4.2,4.2),(0,0,1.0),360,1.6,'#ffe0b8'); area((2.8,-2.5,2.6),(0,.5,1.2),130,1.3,'#6f9dff'); area((1.8,3.6,3.4),(0,1.6,1.4),260,1,'#ffb347'); area((-2,3.4,2.4),(0,1.6,1.4),160,1,'#7aa0ff')
    return r,ex,op
def letters(): return [num3d(k,.40,((i-1)*.78,-1.40,.98),'#ffb92e') for i,k in enumerate('ABC')]
def opcard(op,r,t,rev,dz=0):
    """held beside the head; rev 0 back to camera, 1 face to camera"""
    op.location=(-.66,1.16,1.80+dz); op.rotation_euler=(-0.08,.10,math.pi*(1-rev))
def rpose(r,t,talk=0,**k):
    d=dict(L=(.40,-.62,.80),R=(-.62,-.42,1.12),Rd=(0,-.1,1),Rp=(0,1,0),head=(.10,.10*wob(t,.27),.05*wob(t,.4)),squint=.45,browd=.5*ss(.5,.8,t),browa=.25,smile=.05,mouth=.012+talk,mw=.10,skew=.022,blink=blinkf(t,.6),gaze=(.05,-.12),bob=.01*wob(t,1.1)); d.update(k); r.pose(**d)
def A(sc):
    r,ex,op=base(sc); cam=camera((0,-6.6,2.9),(0,0.3,1.25),50)
    def up(t):
        opcard(op,r,t,0,.02*wob(t,.6)); rpose(r,t)
        for i,c in enumerate(ex): c.location.z=.78+.40+.03*wob(t,.5,i*1.2); c.rotation_euler=(-.42,0,.05*wob(t,.4,i))
        z=eout(t/5,2); setcam(cam,lerp((0.5,-7.4,3.2),(0,-6.5,2.75),z),(0,0.35,1.22))
    return up
def B(sc):
    r,ex,op=base(sc); cam=camera((0,-6.5,2.75),(0,0.35,1.22),50); LT=letters()
    T=(3.75,4.25,4.95)
    def up(t):
        rev=ss(.35,.75,t); opcard(op,r,t,rev,.10*math.sin(rev*math.pi)); rpose(r,t,talk=.05*abs(wob(t,1.7))*(t<2),browa=.35,R=(-.62,-.42,1.12+.08*math.sin(rev*math.pi)))
        f=ss(0,.4,t)*(1-ss(1.7,2.2,t)); setcam(cam,lerp((0,-6.5,2.75),(0,-4.7,2.35),f),lerp((0,.35,1.22),(-.12,1.2,1.72),f))
        for i,c in enumerate(ex):
            x=(t-T[i])/.5; j=math.sin(clamp(x)*math.pi); c.location=((i-1)*.78,-1.02-.12*j,.78+.40+.26*j+.02*wob(t,.5,i)); c.scale=(1+.10*j,)*3; c.rotation_euler=(-.42,0,.25*math.sin(clamp(x)*2*math.pi)); LT[i].scale=(max(.001,back((t-T[i])/.3,2.6) if t>T[i] else 0),)*3
    return up
def C(sc):
    r,ex,op=base(sc); cam=camera((0,-6,2.4),(0,0,1.3),50); LT=letters()
    def up(t):
        a=lerp(-.38,.38,ss(0,5.2,t)); opcard(op,r,t,1,.02*wob(t,.6)); tap=abs(math.sin(t*9)); rpose(r,t,L=(.42,-.66,.78+.05*tap),smile=.06,mouth=.02+.03*abs(wob(t,1.3)),head=(.02,.22*wob(t,.23),.06*wob(t,.5)),squint=.6,browd=.6)
        for i,c in enumerate(ex): k=max(0,math.cos(t*math.pi*1.4-i*2.1)); c.location=((i-1)*.78,-1.02,.78+.40+.07*k); c.scale=(1+.05*k,)*3; LT[i].scale=(1+.18*k,)*3; LT[i].rotation_euler=(math.pi/2,0,a*.9)
        setcam(cam,(6.3*math.sin(a),-6.3*math.cos(a),2.55),(0,.3,1.22))
    return up
D=phone_shot([(0,'chat0',None),(1.7,'chat1',(0.47,0.285)),(1.95,'table0',None),(2.9,'table1',(0.78,0.155)),(3.5,'table2',None)])
SHOTS=dict(A=(5.3,A),B=(5.6,B),C=(4.8,C),D=(5.8,D))
if __name__=='__main__': cli('s3',SHOTS)
