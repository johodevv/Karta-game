from vc import *
PH=["Durakda shu vaziyatda sen yuta olasanmi?",("100 odamdan 99 tasi xato qiladi.","Yuz odamdan toʻqson toʻqqizi xato qiladi."),"Raqibda bitta karta qoldi.","Sen qaysini tashlaysan?","A,","B","yoki C?","Izohga javobingni yoz.","Toʻgʻri javobni mahkamlangan izohda qoldiraman.","Ishonmasang,","profildagi havoladan botga kirib oʻzing tekshir.","Jonli raqib bilan oʻyna."]
P_=lambda i,k=0:VV[0].P(i)[k]
SEGS=[('A',0,2,dict(cam=zsh(1.0,1.05,lambda:P_(1),18),cap=0)),('B',2,7,dict(anchors=[(.45,2,'s'),(3.75,4,'s'),(4.25,5,'s'),(4.95,6,'s')],cam=zin(1,1.03),capy=1450)),('C',7,9,dict(cam=zin(1,1.05),capy=1450)),('D',9,12,dict(anchors=[(1.7,10,'s'),(2.9,11,'s')],cam=zin(1.06,1.10),capy=1545))]
SUIT={'A':(200,'7♦'),'B':(540,'A♥'),'C':(880,'7♣')}
_get=Shot.get
def _fix(im):
    f=im.astype(np.float32)/255; mx=f.max(2); mn=f.min(2); sat=(mx-mn)/(mx+1e-3); w=((mx>.62)&(sat<.2)).astype(np.uint8); w[:int(.16*w.shape[0])]=0
    q=cv2.resize(w,None,fx=.25,fy=.25,interpolation=cv2.INTER_AREA); q=cv2.morphologyEx(q,cv2.MORPH_OPEN,np.ones((5,5),np.uint8)); q=cv2.copyMakeBorder(q,20,20,20,20,cv2.BORDER_CONSTANT); q=cv2.morphologyEx(q,cv2.MORPH_CLOSE,cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(15,15)))
    cs=cv2.findContours(q,cv2.RETR_EXTERNAL,cv2.CHAIN_APPROX_NONE)[0]; q[:]=0; cv2.drawContours(q,cs,-1,1,-1); q=cv2.dilate(q,np.ones((3,3),np.uint8))[20:-20,20:-20]
    area=cv2.GaussianBlur(cv2.resize(q.astype(np.float32),(w.shape[1],w.shape[0]),interpolation=cv2.INTER_LINEAR),(0,0),1.2)
    b,g,r=f[...,0],f[...,1],f[...,2]; d=(r-g)/(r+1e-3); x=np.clip((d-.075)/.13,0,1); y=np.clip(((g-b)/(r+1e-3)-.11)/.08,0,1); m=x*x*(3-2*x)*(1-y)*area*(r>.5); k=np.clip(r*1.02,0,1)
    for c,to in((0,.13),(1,.10)): f[...,c]=f[...,c]*(1-m)+k*to*m
    f[...,2]=r*(1-m)+k*.86*m; return (np.clip(f,0,1)*255).astype(np.uint8)
def _g(s,t):
    i=int(clamp(round(t*s.f),0,len(s.fs)-1))
    if i in s.c: return s.c[i]
    im=_get(s,t)
    if '/s3/' in s.d and s.d.rstrip('_i')[-1] in 'ABC': im=s.c[i]=_fix(im)
    return im
Shot.get=_g
def info(f,t,a=1):
    pill(f,'♥️ Kozir: yurak',W*.27,1500 if 0 else 1560,38,'#4a0a14','#ffffff','#ff6a6a',a); pill(f,'🚫 Koloda tugagan',W*.735,1560,38,'#0b0820','#ffffff','#e0a63c',a)
def tags(f,t,ts,y=1290):
    for i,(k,x) in enumerate(zip('ABC',(215,540,865))):
        if t>=ts[i]: put(f,text(k,120,'#fff3c4','#ffb000',stroke='#3a1200',sw=.12),x,y,pop(t,ts[i],.3,2.6)*(1+.03*math.sin(t*6+i)))
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]
    if s=='A':
        head(f,t,0,P(1)[0]-.04,'SEN YUTA\nOLASANMI?',215,176,'#ffffff','#ffe2b0',glow='#4a1a00'); head(f,t,P(1)[0]-.04,1e9,'99%\nXATO QILADI',215,176,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True); info(f,t,ss(.2,.5,t))
    elif s=='B':
        head(f,t,g[1]+.02,P(3)[0]-.05,'RAQIBDA 1 KARTA',165,112,'#ffffff','#cfe3ff'); head(f,t,P(3)[0]-.05,1e9,'QAYSINI TASHLAYSAN?',165,112,'#fff0b8','#ffb52e',glow='#4a1a00')
        if t>P(2)[1]-.3 and t<P(3)[1]: pill(f,'♦️ Uning kartasi: 9 gʻisht',W/2,295,42,'#0b0820','#ffffff','#59b4ff',scale=max(.01,pop(t,P(2)[1]-.3))*1.0)
        info(f,t)
    elif s=='C':
        n=5-int(clamp(lt/max(d,.1),0,.999)*5); fr=(lt/max(d,.1)*5)%1; cx,cy=W/2,265; R=130
        yy,xx=np.mgrid[-R-12:R+13,-R-12:R+13].astype(np.float32); r=np.hypot(xx,yy); an=(np.arctan2(xx,-yy)/(2*math.pi))%1; ring=np.clip(1-np.abs(r-R)/9,0,1); on=(an>(lt/max(d,.1))).astype(np.float32); y0,x0=int(cy-R-12),int(cx-R-12); reg=f[y0:y0+2*R+25,x0:x0+2*R+25]
        disc=np.clip((R-r)/2,0,1)[...,None]*.72; reg*=1-disc; col=np.array((.28,.35,1.0) if n<=2 else (.2,.76,1.0),np.float32); reg*=1-ring[...,None]; reg+=ring[...,None]*(on[...,None]*col+(1-on[...,None])*.18)
        put(f,text(str(n),190,'#ffffff','#ffd0c0' if n<=2 else '#ffe9b0',sw=.07),cx,cy-4,1+.35*(1-eout(fr/.35)))
        info(f,t); head(f,t,g[1]+.05,P(8)[0]-.05,'IZOHGA YOZ: {#ffd23f|A, B, C?}',470,92,'#ffffff','#ffffff'); 
        if t>P(8)[0]-.05: head(f,t,P(8)[0]-.05,1e9,'JAVOB: 📌 IZOHDA'.replace('📌 ','MAHKAMLANGAN '),470,72,'#fff0b8','#ffb52e')
    elif s=='D': steps(f,t,[g[1]+.03,P(11)[0]-.05],['BOTDA TEKSHIR','JONLI RAQIB BILAN']); pill(f,'👆 Havola profilda',W/2,1700,44,'#12351a','#ffffff','#7be05a',ss(0,.3,lt))
def music(v,out):
    P=v.P; S={g[0]:g for g in v.segs}; m=au.Mix(v.total); b,c,d=S['B'][1],S['C'][1],S['D'][1]
    m.sfx(au.slam(),0,.7); au.groove(m,0.0,c-.02,112,'tense',.85); m.sfx(au.slam(),P(1)[0]-.04,.9); m.sfx(au.whoosh(.4),b-.25,.6); m.sfx(au.cardflip(1.4),P(2)[0]+.12,1); [m.sfx(au.popn(),P(i)[0],.8) for i in(4,5,6)]; [m.sfx(au.cardflip(),P(i)[0]+.02,.8) for i in(4,5,6)]
    L=d-c; q=0
    while q<L-.05: x=q/L; m.sfx(au.tick(1,1700+700*x),c+q,.6+.3*x); m.sfx(au.heart(),c+q,.35+.5*x) if int(q*4)%2==0 else 0; q+=.5 if x<.6 else .25
    m.sfx(au.strings([110,116.5,164.8],L,.6,1100,.6),c,.9); m.sfx(au.riser(L,1),c,.35); au.groove(m,c,d-.05,132,'tense',.55); m.sfx(au.ding(1046,1),d-.05,.5)
    au.groove(m,d,v.total,126,'playful',.95); [m.sfx(au.tap(),x,.8) for x in(P(10)[0]-.1,P(11)[0]+.35)]; m.sfx(au.cardflip(),P(11)[0]+.45,1); m.sfx(au.crowd(1.2),P(11)[0]+.4,.3)
    m.render(out,v.voice)
if __name__=='__main__': main('s3',PH,SEGS,19.0,over,music)
