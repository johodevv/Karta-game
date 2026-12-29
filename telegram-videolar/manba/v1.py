from vc import *
PH=[("Andijonda 3 million odam bor...","Andijonda uch million odam bor..."),"ochko bitta!","Viloyatlar jangida Andijon eng oxirida.","Bitta odam yolgʻiz kurashyapti.",
("Qashqadaryo esa 89 ochko bilan taxtda.","Qashqadaryo esa sakson toʻqqiz ochko bilan taxtda."),("Toshkent viloyati 69,","Toshkent viloyati oltmish toʻqqiz,"),("Samarqand 61.","Samarqand oltmish bir."),"Qoraqalpogʻiston taxtdan yiqilib,","toʻrtinchi oʻringa tushdi!",
("Sirdaryo 5,","Sirdaryo besh,"),("Surxondaryo 5...","Surxondaryo besh..."),("Andijon 1.","Andijon bir."),"Bu uyat emasmi?",
"Profil havolasidan Kartaxona botga kir,","viloyatingni tanla,","Bura yoki Durakda bitta yut.",("Viloyatingga +1 ochko.","Viloyatingga plus bir ochko."),
("Andijon 1 ochkoda qoladimi,","Andijon bir ochkoda qoladimi,"),"yoki bugun uygʻonadimi?","Izohga viloyatingni yoz!"]
SEGS=[('A',0,2,dict(anchors=[(1.55,1,'s')],cam=zsh(1,1,lambda:VV[0].P(1)[0]),dust=.25,cap=0)),
('B',2,4,dict(cam=zin(1,1.08))),
('C1',4,5,dict(cam=zin(1.0,1.05))),('C2',5,7,dict(anchors=[(1.2,6,'s')],cam=zin(1,1.05),capy=1570)),('C3',7,9,dict(anchors=[(0.45,7,'s'),(1.6,8,'s')],cam=zsh(1,1.03,lambda:VV[0].segs[4][1]+1.25,34))),
('D',9,12,dict(anchors=[(1.75,11,'s')],cam=zin(1,1.04),capy=1560)),('D2',12,13,dict(cam=zin(1,1.1))),
('E',13,17,dict(anchors=[(1.95,13,'e'),(3.25,14,'e'),(4.35,15,'s'),(6.45,16,'s')],cam=zin(1.06,1.10),capy=1545)),
('F',17,20,dict(anchors=[(2.1,18,'s')],cam=zin(1,1.06)))]
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]
    if s=='A':
        t1=P(1)[0]
        head(f,t,0.0,t1-.02,'ANDIJONDA\n3 MILLION\nODAM BOR',400,190,'#ff6a4a','#e0101c',glow='#5a0008',sl=False)
        if t<t1: put(f,emoji('😱',180),925,740,pop(t,.45,.3),.12*math.sin(t*9))
        head(f,t,t1-.05,1e9,'OCHKO: 1 TA',440,200,'#ff6a4a','#e0101c',glow='#5a0008',sl=True); flash(f,.5*(1-ss(t1,t1+.18,t)) if t>=t1 else 0,(.3,.3,1))
    elif s=='B':
        head(f,t,g[1]+.1,P(3)[0]-.06,'ANDIJON OXIRIDA',215,120,'#ffffff','#ffd0b0'); head(f,t,P(3)[0]-.06,1e9,'1 KISHI YOLGʻIZ',215,124,'#ffe08a','#ffb52e')
    elif s=='C1': head(f,t,g[1]+.05,1e9,'QASHQADARYO',225,124,'#fff0b8','#ffb52e',glow='#6a3000'); put(f,emoji('👑',120),W/2,110,pop(t,g[1]+.35),.08*math.sin(t*6))
    elif s=='C2':
        head(f,t,g[1]+.02,1e9,'TAʼQIB QILYAPTI',190,96,'#ffffff','#cfe3ff')
        a=pop(t,g[1]+.25); pill(f,'Toshkent v.',W*.285,1330-10,42,'#123a7a','#ffffff','#59b4ff',scale=max(.01,a)); a=pop(t,P(6)[0]); 
        if a>0: pill(f,'Samarqand',W*.735,1420-10,42,'#0f4a26','#ffffff','#5fe08a',scale=max(.01,a))
    elif s=='C3':
        head(f,t,g[1]+.02,1e9,'QORAQALPOGʻISTON',150,104,'#ffffff','#ffd0b0'); head(f,t,P(8)[0]-.02,1e9,'4-OʻRINGA TUSHDI',265,88,'#ff8a5a','#ff3a1c',sl=True,glow='#4a0a00')
    elif s=='D': board(f,t,g[1],P(9)[0]+.55,None,560,500,red_from=P(11)[0]-.05)
    elif s=='D2': head(f,t,g[1]+.05,1e9,'BU UYAT EMASMI?',190,124,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True)
    elif s=='E':
        steps(f,t,[g[1]+.05,P(14)[0]-.1,P(15)[0]-.1,P(16)[0]-.05],['1. BOTGA KIR','2. VILOYATINGNI TANLA','3. BITTA YUT','+1 OCHKO!'])
        pill(f,'👆 Havola profilda',W/2,1700,44,'#12351a','#ffffff','#7be05a',ss(0,.3,lt))
        if t>P(16)[0]: confetti(f,t-P(16)[0],W/2,900)
    elif s=='F':
        head(f,t,g[1]+.02,P(19)[0]-.05,'ANDIJON 1 OCHKODA\nQOLADIMI?',250,132,'#ff6a4a','#e0101c',glow='#5a0008'); head(f,t,P(19)[0]-.05,1e9,'IZOHGA\nVILOYATINGNI YOZ!',250,126,'#fff3c4','#ffc233',glow='#7a2a00')
        if t>P(19)[0]: put(f,emoji('👇',130),W/2,1730+18*math.sin(t*9),pop(t,P(19)[0]+.1))
def music(v,out):
    P=v.P; S={g[0]:g for g in v.segs}; m=au.Mix(v.total)
    a1=P(1)[0]; m.sfx(au.crowd(a1+.2),0,.55); m.sfx(au.slam(),0,.8); m.sfx(au.riser(max(.6,a1-.1)),.05,.5); m.sfx(au.boom(),a1,1.2); m.sfx(au.slam(),a1,.9); 
    for q in(.55,1.35): 
        if a1+q<P(2)[0]: m.sfx(au.heart(),a1+q,.9)
    au.groove(m,S['B'][1],S['C1'][1]-.02,112,'tense',.8); au.groove(m,S['C1'][1],S['D'][1],126,'epic',.95); au.groove(m,S['D'][1],P(11)[0],126,'tense',.9)
    au.groove(m,S['E'][1],S['F'][1],126,'playful',.9); au.groove(m,S['F'][1],P(18)[0]-.05,100,'sad',.9); au.groove(m,P(18)[0],v.total,126,'epic',1)
    for i in range(6): m.sfx(au.whoosh(.25),S['B'][1]+.25+i/1.15,.35,pan=(-1)**i*.4)
    for k in('C1','C2','C3','D2','E'): m.sfx(au.whoosh(.35),S[k][1]-.2,.5)
    m.sfx(au.brass([220,277,330],.9),S['C1'][1]+.05,.5); m.sfx(au.popn(),S['C2'][1]+.05,.7); m.sfx(au.popn(),P(6)[0],.7); m.sfx(au.crowd(1.2),P(6)[0],.3)
    m.sfx(au.whoosh(.8,up=False),P(7)[0],.7); m.sfx(au.slam(),S['C3'][1]+1.25,.8); m.sfx(au.tromb(.7),P(8)[0]+.35,.55)
    for i in range(12): m.sfx(au.tick(.6),S['D'][1]+.55*(1-(1-i/12)**.5)*1.6,.5)
    m.sfx(au.slam(),P(11)[0]-.05,.8); m.sfx(au.laugh(.7,300,6),P(11)[0]+.35,.35,pan=-.5); m.sfx(au.laugh(.7,230,6),P(11)[0]+.55,.35,pan=.5)
    e=S['E'][1]
    for q in(P(13)[1]-.15,P(14)[1],P(15)[0]+.9): m.sfx(au.tap(),q,.8)
    m.sfx(au.cardflip(),P(15)[0]+.95,1); m.sfx(au.coin(),P(16)[0],.7); m.sfx(au.crowd(1.6),P(16)[0],.4); m.sfx(au.boom(.7),P(16)[0],.5)
    m.sfx(au.riser(.7),P(18)[0]-.75,.5); m.sfx(au.slam(),P(18)[0],.8); m.sfx(au.crowd(v.total-P(18)[0]),P(18)[0],.4); m.sfx(au.popn(),P(19)[0],.6)
    m.render(out,v.voice)
if __name__=='__main__': main('s1',PH,SEGS,35.0,over,music)
