from vc import *
PH=["Rossiyadagi oʻzbeklar kuchlimi,","Oʻzbekistondagilarmi?","Bir tomonda Moskvadagi akalar,","ishdan keyin charchab kelib oʻynaydi.","Ikkinchi tomonda uydagilar.",("Bugun kechqurun soat 9 da katta jang.","Bugun kechqurun soat toʻqqizda katta jang."),"Kim yutsa, oʻsha tomon kuchli.","Sen qaysi tomondasan?","Izohga yoz: Rossiya yoki Oʻzbekiston.","Oʻynash uchun havola profilda."]
P_=lambda i,k=0:VV[0].P(i)[k]
SEGS=[('UZ',0,2,dict(cap=0,grade=dict(bloom=.3))),('RU',2,4,dict(cam=zin(1,1.06))),('UZ',4,5,dict(cam=zin(1,1.06))),('VS',5,10,dict(anchors=[(3.75,7,'s')],cam=zsh(1,1.08,lambda:P_(5),20),capy=1500))]
def strip(im,z=1.0,y=0): return cam(im,z,0,y)
def split(v,f,t,p):
    """top: Russia, bottom: Uzbekistan"""
    a=grade(cam(v.shot('RU').get(.4+t*.8),1.12,0,-190)); b=grade(cam(v.shot('UZ').get(.4+t*.8),1.12,0,230)); e=eout(t/.35); h=H//2
    yy=np.mgrid[0:H,0:W][0]; xx=np.arange(W)[None,:]; line=h+(xx-W/2)*.10; top=(yy<line)
    A=np.roll(a,int(-(1-e)*W),1) if e<1 else a; B=np.roll(b,int((1-e)*W),1) if e<1 else b; f[:]=np.where(top[...,None],A,B); ds=np.abs(yy-line); w=9+3*math.sin(t*20); f+=np.clip(1-ds/ (w*4),0,1)[...,None].astype(np.float32)**2*np.array((.2,.6,1.),np.float32)*.9; f[ds<w*.5]=(.75,.95,1)
def over(v,f,t,g,lt,d):
    P=v.P; s=g[0]; first=g is v.segs[0]
    if first:
        split(v,f,t,0); m=P(1)[0]
        head(f,t,.05,1e9,'ROSSIYADAGI\nOʻZBEKLAR',200,118,'#ffffff','#bcd6ff',glow='#0a1c4a'); head(f,t,m-.08,1e9,'OʻZBEKISTONDAGILAR',1660,104,'#fff0b8','#ffb52e',glow='#4a1a00'); 
        a=pop(t,.30); put(f,text('KIM KUCHLI?',130,'#fff3c4','#ff9a1c',stroke='#2a0a00',glow='#7a1a00'),W/2,H/2,a*(1+.03*math.sin(t*8)),-.05) if a>0 else 0
    elif s=='RU': head(f,t,g[1]+.05,P(3)[0]-.05,'MOSKVADAGI AKALAR',190,110,'#ffffff','#bcd6ff',glow='#0a1c4a'); head(f,t,P(3)[0]-.05,1e9,'ISHDAN KEYIN',190,128,'#ffffff','#bcd6ff',glow='#0a1c4a'); put(f,emoji('🥱',150),W*.80,560,pop(t,P(3)[0]+.2),.1*math.sin(t*4))
    elif s=='UZ': head(f,t,g[1]+.05,1e9,'UYDAGILAR',190,140,'#fff0b8','#ffb52e',glow='#4a1a00')
    elif s=='VS':
        head(f,t,g[1]+.03,P(6)[0]-.05,'BUGUN {#ff5a3a|21:00}\nKATTA JANG',205,136,'#ffffff','#ffe2b0',glow='#4a1a00',sl=True); head(f,t,P(6)[0]-.05,P(7)[0]-.05,'KIM KUCHLI?',200,150,'#fff3c4','#ff9a1c',glow='#7a1a00')
        head(f,t,P(7)[0]-.05,1e9,'SEN QAYSI\nTOMONDASAN?',205,136,'#ffffff','#ffe2b0',glow='#4a1a00')
        if t>P(8)[0]-.05:
            k=pop(t,P(8)[0]+.35); pill(f,'🇷🇺 ROSSIYA',W*.25,1340,50,'#16357c','#ffffff','#9fc4ff',scale=max(.01,k)); k=pop(t,P(8)[0]+.75); pill(f,'🇺🇿 OʻZBEKISTON',W*.735,1340,46,'#8c3a12','#ffffff','#ffc48a',scale=max(.01,k))
        if t>P(9)[0]-.05: pill(f,'👆 Havola profilda',W/2,1690,50,'#12351a','#ffffff','#7be05a',scale=max(.01,pop(t,P(9)[0])))
def music(v,out):
    P=v.P; S=v.segs; m=au.Mix(v.total); r,u,w=S[1][1],S[2][1],S[3][1]
    m.sfx(au.slam(),0,.8); m.sfx(au.whoosh(.35),.0,.6); m.sfx(au.brass([220,277,330],.9),.05,.45); au.groove(m,.0,r-.02,126,'epic',.9); m.sfx(au.popn(),.3,.7); m.sfx(au.popn(),P(1)[0]-.05,.7); m.sfx(au.whoosh(.4),r-.25,.6)
    au.groove(m,r,u-.02,96,'sad',1.0); n=int((u-r)*au.SR); wind=au.bp(au.R.normal(0,1,n),250,900)*(.6+.4*np.sin(np.arange(n)/au.SR*2.1)); m.sfx(wind*.35,r,.5,rev=0); m.sfx(au.whoosh(.4),u-.25,.6)
    au.groove(m,u,w-.02,120,'playful',.95); m.sfx(au.slam(),w,.9); m.sfx(au.brass([220,277,330,440],1.2),w+.03,.55); au.groove(m,w,v.total,130,'epic',1.0)
    for i in range(4):
        x=w+.33/1.1+i/1.1
        if x<P(7)[0]: m.sfx(au.cardflip(1.3),x,1); m.sfx(au.ding(2093,1,.3),x,.35)
    m.sfx(au.crowd(v.total-P(6)[0]),P(6)[0],.33); m.sfx(au.popn(),P(8)[0]+.35,.7); m.sfx(au.popn(),P(8)[0]+.75,.7); m.sfx(au.coin(),P(9)[0],.5); m.render(out,v.voice)
if __name__=='__main__': main('s4',PH,SEGS,19.0,over,music)
