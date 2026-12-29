from vc import *
PH=["Jang boshlandi! Hozir!","Toshkent viloyati yaqinlashyapti!",("70,","Yetmish,"),("71...","yetmish bir..."),"Qashqadaryo taxtni yoʻqotyapti!",("Andijon esa hali ham 1.","Andijon esa hali ham bir."),"Sening viloyating qayerda?","Pastdami?","Qirol esa kulib oʻtiribdi.","U aytdi: menga raqib yoʻq.","Ikki yoʻl bor.","Kirib oʻynaysan,","yoki qarab turib viloyating yutqazganini koʻrasan.","Natija shu yerda emas.","Natija botning ichida.","Havola profilda."]
P_=lambda i,k=0:VV[0].P(i)[k]
SEGS=[('A',0,1,dict(cam=zsh(1,1.03,lambda:.12,40),cap=0)),('B',1,4,dict(anchors=[(1.75,2,'s'),(2.5,3,'s')],cam=zsh(1,1.03,lambda:P_(2),12))),('C',4,5,dict(cam=zin(1,1.05))),('D',5,6,dict(cam=zin(1,1.05),capy=1560)),('Q',6,8,dict(cam=zin(1,1.05))),('E',8,10,dict(anchors=[(2.0,9,'s')],cam=zin(1,1.05),capy=1500)),('FL',10,13,dict(capy=1560)),('G',13,16,dict(anchors=[(1.5,14,'s')],cam=zsh(1,1.04,lambda:VV[0].segs[7][1]+.72,20),cap=0))]
def splitv(v,f,t,g,lt):
    P=v.P; e=eout(lt/.35); ch=P(12)[0]; k=ss(ch,ch+.25,t); fade=ss(ch+1.0,P(12)[1],t)
    a=grade(cam(v.shot('FL').get(.2+lt),1.0,-60,60)); b=grade(cam(v.shot('FR').get(.2+lt*.9),1.18,0,40),sat=.35)
    m=W/2+(1-e)*0; xx=np.mgrid[0:H,0:W][1].astype(np.float32); yy=np.arange(H)[:,None]; line=lerp(0,m,e)-(yy-H/2)*.08; a2=np.roll(a,-int(W*.25),1); b2=np.roll(b,int(W*.25),1)
    b2=b2*(1-.82*fade)+cv2.GaussianBlur(b2,(0,0),8)*.0; a2=a2*(1-.35*k*(1-fade))
    f[:]=np.where((xx<line)[...,None],a2,b2); ds=np.abs(xx-line); f+=np.clip(1-ds/44,0,1)[...,None]**2*np.array((.15,.55,1.),np.float32)*.9; f[ds<5]=(.75,.95,1)
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]
    if s=='A':
        if t<.12: f[:]=0
        head(f,t,.10,1e9,'⚠ '.replace('⚠ ','')+'JANG\nBOSHLANDI',250,196,'#ff7a5a','#e0101c',glow='#5a0008',sl=True); put(f,emoji('⚠️',150),W/2,560,pop(t,.35)*(1+.08*math.sin(t*16))) if t>.35 else 0; f[...,2]+=.10*max(0,math.sin(t*16)); flash(f,.7*(1-ss(.12,.3,t)) if t>.12 else 0,(.2,.2,1))
    elif s=='B':
        head(f,t,g[1]+.03,P(2)[0]-.05,'TOSHKENT V. QUVIB YETYAPTI',165,84,'#ffffff','#cfe3ff',glow='#0a1444')
        for i,n in((2,'70!'),(3,'71!')):
            if P(i)[0]-.02<=t<(P(3)[0]-.02 if i==2 else 1e9): head(f,t,P(i)[0]-.02,1e9,n,190,230,'#b8ffc0','#3fe06a',glow='#0a4a1a',sl=True)
    elif s=='C': head(f,t,g[1]+.02,1e9,'TAXT QIMIRLAYAPTI!',195,112,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True)
    elif s=='D': board(f,t,g[1]-.1,P(5)[0]+.75,None,470,500,red_from=P(5)[0]+.75)
    elif s=='Q': head(f,t,g[1]+.03,P(7)[0]-.05,'SENING VILOYATING\nQAYERDA?',235,124,'#ffffff','#ffe2b0',glow='#4a1a00'); head(f,t,P(7)[0]-.05,1e9,'PASTDAMI?',235,170,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True)
    elif s=='E': head(f,t,g[1]+.03,P(9)[0]-.05,'QIROL KULYAPTI',185,120,'#fff3c4','#ffb000',glow='#0a1444'); head(f,t,P(9)[0]-.05,1e9,'“MENGA RAQIB YOʻQ”',185,110,'#ffffff','#ffe2b0',glow='#4a0000')
    elif s=='FL':
        splitv(v,f,t,g,lt); head(f,t,g[1]+.02,P(11)[0]-.05,'IKKI YOʻL BOR',215,132,'#ffffff','#ffe2b0',glow='#4a1a00')
        if t>P(11)[0]-.05: put(f,text('KIRIB\nOʻYNA',118,'#fff3c4','#ff9a1c',stroke='#2a0a00',glow='#7a2a00'),W*.25,300,pop(t,P(11)[0]-.05)); put(f,emoji('🔥',140),W*.25,500,pop(t,P(11)[0]+.1)*(1+.05*math.sin(t*12)))
        if t>P(12)[0]-.05: al=1-.75*ss(P(12)[0]+1.0,P(12)[1],t); put(f,text('QARAB\nTUR',118,'#e8ecf4','#9aa6ba',stroke='#0c1018'),W*.75,300,pop(t,P(12)[0]-.05),0,al); put(f,emoji('👀',130),W*.75,500,pop(t,P(12)[0]+.1),0,al)
    elif s=='G':
        fz=g[1]+.72; 
        if fz<t: flash(f,.6*(1-ss(fz,fz+.25,t)),(.45,.8,1)); rays(f,W/2,760,t,(.12,.42,.8),.16*(1-ss(fz+1.2,fz+2.2,t)))
        head(f,t,g[1]+.75,P(14)[0]-.05,'NATIJA SHU YERDA EMAS',1600,86,'#ffffff','#ffe2b0',glow='#0a1444')
        head(f,t,P(14)[0]-.05,P(15)[0]-.05,'NATIJA\nBOTNING ICHIDA',1600,122,'#fff3c4','#ffb000',glow='#4a1a00',sl=True)
        if t>P(15)[0]-.05: head(f,t,P(15)[0]-.05,1e9,'HAVOLA PROFILDA',1590,118,'#ffffff','#ffe2b0',glow='#4a1a00'); put(f,emoji('👆',140),W/2,1755-16*abs(math.sin(t*6)),pop(t,P(15)[0]+.1))
def music(v,out):
    P=v.P; S={g[0]:g for g in v.segs}; m=au.Mix(v.total); b,c,d,q,e,fl,g=(S[k][1] for k in('B','C','D','Q','E','FL','G'))
    m.sfx(au.boom(),.10,1.3); m.sfx(au.slam(),.10,1.0); m.sfx(au.alarm(b-.15),.15,.5); au.groove(m,.10,d-.02,138,'epic',1.0); m.sfx(au.whoosh(.35),b-.2,.6); m.sfx(au.crowd(d-b),b,.4); [m.sfx(au.ding(1318*(1+.12*(i-2)),1,.8),P(i)[0],.7) for i in(2,3)]; [m.sfx(au.slam(.7),P(i)[0],.6) for i in(2,3)]
    m.sfx(au.alarm(max(.4,d-c-.1),.6),c,.35); m.sfx(au.rain(q-d+.1),d,.8,rev=0); m.sfx(au.strings([110,116.5,164.8],q-d+.1,.5,900,.2),d,.8); m.sfx(au.slam(),P(5)[0]+.75,.8); m.sfx(au.heart(),d+.1,.8)
    m.sfx(au.slam(),q,.7); au.groove(m,q,e-.02,126,'tense',.9); m.sfx(au.whoosh(.3),q+.05,.5); m.sfx(au.slam(),P(7)[0]-.05,.8)
    m.sfx(au.laugh(1.1,150,9),e+.05,.7); m.sfx(au.shuffle(max(.5,fl-e-.2)),e+.1,.5); au.groove(m,e,fl-.02,100,'tense',.8); m.sfx(au.brass([110,165,220,277],1.2),P(9)[0]-.05,.45)
    m.sfx(au.whoosh(.4),fl-.2,.7); m.sfx(au.slam(),fl,.8); au.groove(m,fl,g-.02,130,'epic',.85); m.sfx(au.crowd(P(12)[0]-fl),fl,.4); m.sfx(au.popn(),P(11)[0]-.05,.8); m.sfx(au.tromb(.5),P(12)[0]+.9,.35)
    for i in range(4): m.sfx(au.tick(1,1800),g+.18*i,.7)
    m.sfx(au.freeze(1),g+.72,.8); m.sfx(au.boom(),g+.72,.9); m.add(au.strings([220,277,330],max(.6,P(14)[0]-g-.7),.35,2200,.3),g+.75,.8,rev=.5); m.sfx(au.slam(),P(14)[0]-.05,.9); au.groove(m,P(14)[0]-.05,v.total,130,'epic',1.0); m.sfx(au.coin(),P(15)[0],.5); m.render(out,v.voice)
if __name__=='__main__': main('s7',PH,SEGS,25.0,over,music)
