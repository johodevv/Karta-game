from vc import *
PH=[("Bu 1 ochkoni kim olgan?","Bu bir ochkoni kim olgan?"),("Andijonda 3 million odam bor.","Andijonda uch million odam bor."),"Viloyatlar jangida esa atigi bitta ochko.","Uni bitta odam olgan.","Kim u?",
("Qashqadaryoda 89 ochko,","Qashqadaryoda sakson toʻqqiz ochko,"),"odamlar armiyasi bor.",("Toshkent viloyati 69,","Toshkent viloyati oltmish toʻqqiz,"),("Samarqand 61.","Samarqand oltmish bir."),"Hammada jamoa bor.","Andijonda esa...","bitta odam.","Yolgʻiz.","Hamma viloyat kulib turibdi.",
"Bugun soat oʻn ikkigacha Andijon Sirdaryodan oʻtmasa,","ertaga shu bitta qahramonni hammasiga koʻrsatamiz.","Uyat boʻladi.","Andijonlik boʻlsang,","profildagi havoladan botga kir,","bitta yut,","qahramonni yolgʻiz qoldirma.","Boshqa viloyat boʻlsang,","izohga yoz:","sening viloyating nechanchi?"]
P_=lambda i,k=0:VV[0].P(i)[k]
SEGS=[('A',0,1,dict(cam=zin(1,1.05),dust=.3,cap=0)),('B',1,5,dict(anchors=[(1.75,2,'s'),(3.4,3,'s')],cam=zin(1.12,1.16))),('C',5,7,dict(cam=zin(1,1.05))),('C2',7,10,dict(anchors=[(1.2,8,'s')],cam=zin(1,1.06))),
('D',10,13,dict(cam=zin(1,1.08))),('D2',13,14,dict(cam=zsh(1,1.05,lambda:P_(13),14))),('F',14,17,dict(cam=zsh(1,1.05,lambda:P_(16),22),capy=1545)),('G',17,20,dict(anchors=[(1.55,18,'s'),(2.55,18,'e'),(3.55,19,'s')],cam=zin(1.06,1.10),capy=1545)),('H',20,24,dict(anchors=[(1.45,21,'s'),(2.0,23,'s')],cam=zin(1,1.06),capy=1500))]
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]
    if s=='A': head(f,t,0,1e9,'BU {#ff4a34|1 OCHKONI}\nKIM OLGAN?',300,168,'#ffffff','#ffe2b0',glow='#4a1a00',sl=False); put(f,emoji('🕵️',170),900,520,pop(t,.35),.1*math.sin(t*5))
    elif s=='B':
        head(f,t,P(1)[0]-.05,P(2)[0]-.05,'ANDIJON:\n3 MILLION ODAM',290,128,'#ffffff','#cfe0ff'); head(f,t,P(2)[0]-.05,P(3)[0]-.05,'ATIGI {#ffd23f|1 OCHKO}',250,140,'#ffffff','#cfe0ff',sl=True); head(f,t,P(3)[0]-.05,1e9,'1 KISHI OLGAN',235,132,'#fff0b8','#ffb52e'); 
        if t>P(4)[0]-.05: head(f,t,P(4)[0]-.05,1e9,'KIM U?',400,170,'#ff7a5a','#ff2a1c',sl=True,glow='#4a0000')
    elif s=='C': head(f,t,g[1]+.05,1e9,'QASHQADARYO',190,120,'#fff0b8','#ffb52e',glow='#6a3000'); 
    elif s=='C2':
        head(f,t,g[1]+.02,P(9)[0]-.05,'ULARDA HAM JAMOA',215,104,'#ffffff','#cfe3ff'); head(f,t,P(9)[0]-.05,1e9,'HAMMADA JAMOA BOR',215,108,'#fff0b8','#ffb52e')
        a=pop(t,g[1]+.25); pill(f,'Toshkent v.',W*.235,1500,42,'#123a7a','#ffffff','#59b4ff',scale=max(.01,a)) if a>0 else 0; a=pop(t,P(8)[0]); pill(f,'Samarqand',W*.765,1500,42,'#0f4a26','#ffffff','#5fe08a',scale=max(.01,a)) if a>0 else 0
    elif s=='D':
        head(f,t,g[1]+.1,P(12)[0]-.03,'ANDIJONDA ESA...',210,112,'#d8e6ff','#8fb4ff'); head(f,t,P(12)[0]-.03,1e9,'YOLGʻIZ',215,170,'#d8e6ff','#7fa6ff')
    elif s=='D2': head(f,t,g[1]+.03,1e9,'HAMMA KULYAPTI',215,120,'#fff0b8','#ffb52e'); [put(f,emoji('😂',150),x,390+18*math.sin(t*9+i),pop(t,g[1]+.1*i),.2*math.sin(t*7+i)) for i,x in enumerate((180,900))]
    elif s=='F':
        k=t<P(15)[0]-.05; head(f,t,g[1]+.05,P(15)[0]-.05,'BUGUN {#ff5a3a|23:59} GACHA',150,120,'#ffffff','#ffe2b0',glow='#4a0000'); head(f,t,P(15)[0]-.05,P(16)[0]-.05,'ERTAGA HAMMAGA\nKOʻRSATAMIZ',165,110,'#fff0b8','#ffb52e',glow='#4a0000'); head(f,t,P(16)[0]-.05,1e9,'UYAT BOʻLADI!',165,140,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True)
    elif s=='G':
        steps(f,t,[g[1]+.03,P(19)[0]-.1],['1. BOTGA KIR','2. BITTA YUT']); pill(f,'👆 Havola profilda',W/2,1700,44,'#12351a','#ffffff','#7be05a',ss(0,.3,lt))
    elif s=='H':
        head(f,t,g[1]+.02,P(21)[0]-.05,'YOLGʻIZ QOLDIRMA!',250,112,'#fff0b8','#ffb52e'); head(f,t,P(21)[0]-.05,1e9,'SENING VILOYATING\nNECHANCHI?',275,124,'#ffffff','#ffe2b0',glow='#4a1a00')
        if t>P(22)[0]: pill(f,'👇 Izohga yoz',W/2,1690+10*math.sin(t*7),54,'#4a1a00','#ffffff','#ffc233',scale=max(.01,pop(t,P(22)[0])))
def music(v,out):
    P=v.P; S={g[0]:g for g in v.segs}; m=au.Mix(v.total); e=S['B'][1]
    m.sfx(au.boom(),0,.9); m.sfx(au.strings([110,116.5,164.8],e+.4,.5,700,.05),0,.9); [m.sfx(au.heart(),x,.7) for x in(.45,1.3) if x<e]; m.sfx(au.whoosh(.4),e-.25,.6)
    au.groove(m,e,P(4)[0]-.05,108,'tense',.7); m.sfx(au.whoosh(.9),e+.3,.5); m.sfx(au.ding(1318,1),P(2)[0]+.15,.6); m.sfx(au.slam(),P(4)[0]-.05,.7)
    au.groove(m,S['C'][1],S['D'][1]-.02,126,'epic',.95); m.sfx(au.brass([220,277,330],.9),S['C'][1]+.03,.5); m.sfx(au.crowd(P(10)[0]-S['C'][1]),S['C'][1],.35); m.sfx(au.popn(),S['C2'][1]+.05,.7); m.sfx(au.popn(),P(8)[0],.7)
    d0,d1=S['D'][1],S['D2'][1]; m.sfx(au.rain(d1-d0+.2),d0,1.0,rev=0); m.sfx(au.boom(.6),d0,.6)   # the music stops here, only rain
    m.add(au.pluck(110,2.0,1),P(11)[0],.35,rev=.6); m.add(au.pluck(116.5,2.0,1),P(12)[0],.35,rev=.6)
    m.sfx(au.laugh(1,300,7),d1+.02,.55,pan=-.5); m.sfx(au.laugh(1,230,7),d1+.15,.55,pan=.5); m.sfx(au.laugh(1,180,6),d1+.1,.5); m.sfx(au.crowd(S['F'][1]-d1),d1,.35)
    f0=S['F'][1]; q=f0
    while q<S['G'][1]-.1: m.sfx(au.tick(1,2300 if int((q-f0)*2)%2 else 1700),q,.55); q+=.5
    m.sfx(au.strings([110,116.5,164.8],S['G'][1]-f0,.5,900,.4),f0,.8); m.sfx(au.riser(1.4),P(16)[0]-1.45,.4); m.sfx(au.slam(),P(16)[0]-.05,.9); [m.sfx(au.heart(),x,.6) for x in np.arange(f0+.3,P(16)[0]-.5,1.0)]
    au.groove(m,S['G'][1],v.total,126,'playful',.95); 
    for q in(P(18)[0]-.1,P(18)[1],P(19)[0]+.1): m.sfx(au.tap(),q,.8)
    m.sfx(au.coin(),P(19)[0]+.45,.6); m.sfx(au.whoosh(.35),S['H'][1]-.2,.5); m.sfx(au.crowd(1.5),S['H'][1]+.2,.35); m.sfx(au.popn(),P(22)[0],.7); m.sfx(au.ding(1568,1),P(23)[0],.4)
    m.render(out,v.voice)
if __name__=='__main__': main('s2',PH,SEGS,37.0,over,music)
