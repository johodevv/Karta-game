from vc import *
PH=["Meni Durakda yuta oladigan odam bormi?","Men Kartaxona qiroli.",("Bugun kechqurun soat 9 da botga oʻzim kiraman.","Bugun kechqurun soat toʻqqizda botga oʻzim kiraman."),("Faqat birinchi 100 kishi bilan oʻynayman.","Faqat birinchi yuz kishi bilan oʻynayman."),"Meni yutsang, isming ertangi videoda chiqadi.","Hozircha hech kim yuta olmadi.","Balki sen birinchisi boʻlarsan?","Havola profilda."]
P_=lambda i,k=0:VV[0].P(i)[k]
SEGS=[('A',0,1,dict(cam=zin(1,1.02),capy=1500)),('B',1,3,dict(cam=zin(1,1.06),capy=1500)),('C',3,5,dict(anchors=[(3.4,4,'s')],cam=zsh(1,1.05,lambda:VV[0].P(4)[0]+.9,16))),('D',5,8,dict(anchors=[(1.5,6,'s')],cam=zin(1,1.05),capy=1500))]
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]
    if s=='A': head(f,t,0,1e9,'MENI YUTA OLADIGAN\n{#ffd23f|ODAM BORMI?}',235,120,'#ffffff','#ffe2b0',glow='#0a1444')
    elif s=='B':
        head(f,t,g[1]+.03,P(2)[0]-.05,'KARTAXONA QIROLI',190,112,'#fff3c4','#ffb000',glow='#0a1444'); 
        if t>P(2)[0]-.05: head(f,t,P(2)[0]-.05,1e9,'BUGUN 21:00',215,180,'#ff7a5a','#ff2a1c',glow='#4a0000',sl=True)
    elif s=='C':
        k=ss(.1,1,(t-g[1])/max(.1,P(4)[0]+.6-g[1])); n=int(k*100); head(f,t,g[1]+.03,1e9,'FAQAT 100 KISHI',170,122,'#fff3c4','#ffb000',glow='#0a1444'); full=n>=100
        q=text(f'{n}/100',150,'#ff7a5a' if full else '#ffffff','#ff2a1c' if full else '#cfe3ff',glow='#4a0000' if full else '#0a1444'); put(f,q,W/2,330,1+(.12*max(0,1-(t-P(4)[0]-.6)/.25) if full else .02*math.sin(t*20)))
        if t>P(4)[0]+.2: pill(f,'🏆 Yutsang, isming ertangi videoda',W/2,1560,44,'#3a2405','#ffffff','#ffc233',scale=max(.01,pop(t,P(4)[0]+.2)))
    elif s=='D':
        head(f,t,g[1]+.03,P(6)[0]-.05,'HOZIRCHA HECH KIM\nYUTA OLMADI',225,116,'#ffffff','#ffe2b0',glow='#0a1444'); head(f,t,P(6)[0]-.05,P(7)[0]-.1,'BALKI SEN\nBIRINCHISAN?',235,136,'#fff3c4','#ffb000',glow='#4a1a00')
        # last beat: black with a golden glow
        k=ss(P(7)[0]-.55,P(7)[0]-.05,t)
        if k>0:
            f*=1-k*.94; yy,xx=np.mgrid[0:H//8,0:W//8].astype(np.float32); r=np.hypot(xx*8-W/2,(yy*8-860)); gl=np.clip(1-r/820,0,1)**1.8*(1+.12*math.sin(t*5)); f+=cv2.resize(gl,(W,H))[...,None]*np.array((.10,.42,.78),np.float32)*k*.75; dust(f,t*1.5,(.3,.75,1.),k)
            put(f,text('HAVOLA\nPROFILDA',190,'#fff3c4','#ffb000',stroke='#2a1200',glow='#7a3a00'),W/2,860,pop(t,P(7)[0]-.1,.4)); put(f,emoji('👆',170),W/2,1210-22*abs(math.sin(t*6)),pop(t,P(7)[0]+.15))
def music(v,out):
    P=v.P; S={g[0]:g for g in v.segs}; m=au.Mix(v.total); b,c,d=(S[k][1] for k in 'BCD')
    m.sfx(au.boom(),0,.8); au.groove(m,0,b-.02,100,'tense',.75); m.sfx(au.cardflip(1.3),.35,1); m.sfx(au.whoosh(.35),1.55,.6); m.sfx(au.slam(.8),1.95,.7)
    m.sfx(au.brass([110,165,220,277],1.4),b+.02,.6); m.sfx(au.slam(),b,.7); au.groove(m,b,c-.02,112,'epic',.95); m.sfx(au.shuffle(max(.5,c-b-.3)),b+.1,.55); m.sfx(au.slam(),P(2)[0]-.05,.8)
    au.groove(m,c,d-.05,138,'epic',.95); m.sfx(au.crowd(P(4)[0]+.8-c),c,.4); x=c+.15; e=P(4)[0]+.6
    while x<e: m.sfx(au.tick(1,1500+900*(x-c)/(e-c)),x,.35); x+=.07
    m.sfx(au.ding(1046,1),e,.6); m.sfx(au.slam(),e+.35,.8); m.sfx(au.laugh(1.1,150,8),d+.05,.65); au.groove(m,d,P(7)[0]-.5,112,'tense',.8); m.sfx(au.whoosh(.7),P(6)[0]-.15,.8); m.sfx(au.shuffle(.7,1),P(6)[0],.7); m.sfx(au.riser(.9),P(7)[0]-1.0,.5)
    m.sfx(au.boom(),P(7)[0]-.08,1.1); m.sfx(au.brass([110,165,220,277,330],1.6),P(7)[0]-.05,.6); m.sfx(au.freeze(.6),P(7)[0],.4); m.render(out,v.voice)
if __name__=='__main__': main('s6',PH,SEGS,18.0,over,music,tail=.9)
