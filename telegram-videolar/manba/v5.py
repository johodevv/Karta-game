from vc import *
PH=["Qizlar Durak oʻynay olmaydi deganlar,","qayerdasizlar?","U uch marta yutdi.","Yigit esa hali ham oʻzini chempion","deb oʻylaydi.","Bugun qizlar va yigitlar jangi.","Kim koʻp yutadi?","Izohga yoz: qizlar yoki yigitlar.","Botga kirib","oʻz tomonini himoya qil."]
P_=lambda i,k=0:VV[0].P(i)[k]
SEGS=[('A',0,2,dict(anchors=[(2.0,1,'s')],cam=zin(1,1.05),cap=0)),('B',2,3,dict(cam=zsh(1.0,1.05,lambda:VV[0].segs[1][1]+.34,16))),('B2',3,5,dict(anchors=[(2.05,4,'s')],cam=zsh(1,1.04,lambda:P_(4)+.05,18))),('C',5,8,dict(anchors=[(2.75,7,'s')],cam=zin(1,1.07),capy=1500)),('D',8,10,dict(anchors=[(.95,8,'e'),(1.95,9,'s')],cam=zin(1.06,1.10),capy=1545))]
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]
    if s=='A':
        head(f,t,0,P(1)[0]-.05,'QIZLAR DURAK\nOʻYNAY OLMAYDI?',230,132,'#ffffff','#ffd0ea',glow='#5a0a3a'); head(f,t,P(1)[0]-.05,1e9,'QAYERDASIZLAR?',235,132,'#ffd23f','#ff8a1c',glow='#5a0a3a',sl=True)
    elif s=='B':
        n=sum(lt>x for x in(.34,.72,1.10)); head(f,t,g[1],1e9,'QIZ     YIGIT',190,96,'#ffffff','#ffd0ea'); put(f,text(f'{n} : 0',200,'#fff3c4','#ffb000',stroke='#3a0a20',glow='#5a0a3a'),W/2,350,1+.25*max(0,1-(lt-(.34,.72,1.10)[n-1])/.2) if n else 1)
    elif s=='B2':
        head(f,t,g[1]+.05,P(4)[0]-.03,'“MEN CHEMPIONMAN”',200,104,'#fff3c4','#ffb000',glow='#5a3a00')
        if t>P(4)[0]-.03: head(f,t,P(4)[0]-.03,1e9,'3 : 0  YUTQAZDING',200,110,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True); put(f,emoji('😂',150),190,430,pop(t,P(4)[0]+.15),.15*math.sin(t*8))
    elif s=='C':
        head(f,t,g[1]+.03,P(6)[0]-.05,'QIZLAR {#ffffff|VS} YIGITLAR',195,118,'#ff9ad0','#ffd23f',glow='#2a0a3a',sl=True); head(f,t,P(6)[0]-.05,P(7)[0]-.05,'KIM KOʻP YUTADI?',195,120,'#fff3c4','#ff9a1c',glow='#4a1a00'); head(f,t,P(7)[0]-.05,1e9,'IZOHGA YOZ:',195,130,'#ffffff','#ffe2b0',glow='#4a1a00')
        if t>P(7)[0]: k=pop(t,P(7)[0]+.25); pill(f,'💃 QIZLAR',W*.26,1335,54,'#7a1f5a','#ffffff','#ff9ad0',scale=max(.01,k)); k=pop(t,P(7)[0]+.65); pill(f,'💪 YIGITLAR',W*.74,1335,54,'#173f86','#ffffff','#9fc4ff',scale=max(.01,k))
    elif s=='D': steps(f,t,[g[1]+.03,P(9)[0]-.05],['BOTGA KIR','TOMONINGNI HIMOYA QIL']); pill(f,'👆 Havola profilda',W/2,1700,44,'#12351a','#ffffff','#7be05a',ss(0,.3,lt))
def music(v,out):
    P=v.P; S={g[0]:g for g in v.segs}; m=au.Mix(v.total); b,b2,c,d=(S[k][1] for k in('B','B2','C','D'))
    m.sfx(au.slam(.7),0,.6); au.groove(m,0,b-.02,120,'playful',.9); m.sfx(au.slam(),P(1)[0]-.05,.7); au.groove(m,b,P(4)[0]-.02,126,'epic',.85); m.sfx(au.whoosh(.35),b-.2,.5)
    for i,x in enumerate((.34,.72,1.10)):
        if b+x<b2: m.sfx(au.cardflip(1.4),b+x-.05,1); m.sfx(au.slam(.7),b+x,.7); m.sfx(au.ding(1046*1.19**i,1,.5),b+x,.4)
    m.sfx(au.brass([196,247,294],.8),b2+.05,.4); q=P(4)[0]; m.sfx(au.slam(),q,.8); m.sfx(au.whoosh(.5,up=False),q,.5); m.sfx(au.tromb(.8),q+.12,.55); m.sfx(au.laugh(1,340,6),q+.35,.35)
    m.sfx(au.slam(),c,.9); m.sfx(au.brass([220,277,330,440],1.2),c+.03,.5); au.groove(m,c,d-.02,130,'epic',1.0); m.sfx(au.crowd(d-c),c,.3); m.sfx(au.popn(),P(7)[0]+.25,.7); m.sfx(au.popn(),P(7)[0]+.65,.7)
    au.groove(m,d,v.total,126,'playful',.95); m.sfx(au.tap(),P(8)[1]-.05,.8); m.sfx(au.cardflip(),P(9)[0],.9); m.sfx(au.coin(),P(9)[0]+.4,.7); m.sfx(au.crowd(1.2),P(9)[0]+.4,.35); m.render(out,v.voice)
if __name__=='__main__': main('s5',PH,SEGS,17.0,over,music)
