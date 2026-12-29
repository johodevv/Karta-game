from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageChops
import math, random, numpy as np
S=2
def paisley(d,cx,cy,s,ang,col,inner=None,flip=1):
    # qalampir (almond with curl)
    pts=[]
    for i in range(60):
        t=i/59*2*math.pi
        x=math.sin(t)*0.5*(1-0.0*math.cos(t)); y=-math.cos(t)
        w=(1-(y+1)/2)**0.8
        X=math.sin(t)*0.55*(0.35+0.65*(1-(y*-1+1)/2)) ; Y=y
        X+= flip*0.35*max(0,(-Y))**2
        pts.append((X,Y))
    ca,sa=math.cos(ang),math.sin(ang)
    P=lambda k:[(cx+s*k*(x*ca-y*sa),cy+s*k*(x*sa+y*ca)) for x,y in pts]
    d.polygon(P(1),fill=col)
    if inner:
        d.polygon(P(0.72),fill=inner); d.polygon(P(0.42),fill=col)
def star8(d,cx,cy,r,col,rot=0,inner=0.62):
    pts=[]
    for i in range(16):
        a=math.pi*i/8+rot; k=r if i%2==0 else r*inner
        pts.append((cx+k*math.cos(a),cy+k*math.sin(a)))
    d.polygon(pts,fill=col)
def doppi(fn,base,pat,alt):
    W,H=2048,640; im=Image.new('RGB',(W,H),base); d=ImageDraw.Draw(im)
    # v=0 bottom -> image bottom. side = lower 45%
    for k in range(4):
        cx=(k+0.5)*W/4 ; cx=(cx+W/8)%W
        for xo in (-W,0,W):
            paisley(d,cx-95+xo,H*0.36,105,-0.35,pat,base,1); paisley(d,cx+95+xo,H*0.36,105,0.35,pat,base,-1)
            star8(d,cx+xo,H*0.52,30,alt)
    n=32
    for i in range(n):
        cx=(i+0.5)*W/n
        d.pieslice([cx-26,H*0.74-10,cx+26,H*0.74+80],180,360,fill=pat); d.ellipse([cx-9,H*0.79,cx+9,H*0.79+18],fill=base)
        d.ellipse([cx-7,H*0.9,cx+7,H*0.9+14],fill=alt)
    d.rectangle([0,H*0.84,W,H*0.87],fill=pat); d.rectangle([0,H*0.955,W,H],fill=pat); d.rectangle([0,H*0.655,W,H*0.67],fill=pat)
    im.save('tex/'+fn)
doppi('doppi_black.png','#15161c','#f4f1e6','#d23b3b')
doppi('doppi_green.png','#0f3b30','#f1d27a','#e85a4a')
doppi('doppi_blue.png','#14285e','#f4f1e6','#f1c33b')
doppi('doppi_red.png','#6d1020','#f6d679','#36b7a7')
doppi('doppi_violet.png','#3a1460','#ffd86b','#ff5fa2')

def robe(fn,base,trim,motif,motif2,stripes=None,kind='emb'):
    W,H=2048,1024; im=Image.new('RGB',(W,H),base); d=ImageDraw.Draw(im); rnd=random.Random(4)
    if kind=='ikat':
        n=16; cols=stripes
        for i in range(n):
            x0=i*W/n
            c=cols[i%len(cols)]
            for y in range(0,H,2):
                j=10*math.sin(y/37+i)+rnd.uniform(-7,7)
                d.line([(x0+j,y),(x0+W/n+j,y)],fill=c,width=3)
        for i in range(n):
            cx=(i+0.5)*W/n
            for r in range(5):
                cy=(r+0.5*(i%2))*H/4.5
                for y in range(-90,91,2):
                    hw=(1-abs(y)/90)*52
                    j=rnd.uniform(-8,8)
                    d.line([(cx-hw+j,cy+y),(cx+hw+j,cy+y)],fill=motif,width=3)
                    if abs(y)<50:
                        hw2=(1-abs(y)/50)*26; d.line([(cx-hw2+j,cy+y),(cx+hw2+j,cy+y)],fill=motif2,width=3)
        im=im.filter(ImageFilter.GaussianBlur(1.2)); d=ImageDraw.Draw(im)
    elif kind=='stripe':
        n=40
        for i in range(n):
            d.rectangle([i*W/n,0,(i+0.5)*W/n,H],fill=stripes[i%len(stripes)])
            d.rectangle([(i+0.5)*W/n,0,(i+0.56)*W/n,H],fill=motif)
    elif kind=='quilt': # classic chust chapan quilting
        n=48
        for i in range(n): d.line([(i*W/n,0),(i*W/n,H)],fill=motif,width=3)
    else:
        for r in range(6):
            for c in range(14):
                cx=(c+0.5*(r%2))*W/14; cy=(r+0.5)*H/6
                star8(d,cx,cy,30,motif); star8(d,cx,cy,16,base); d.ellipse([cx-6,cy-6,cx+6,cy+6],fill=motif2)
                for k in range(4):
                    a=k*math.pi/2+math.pi/4; d.ellipse([cx+48*math.cos(a)-5,cy+48*math.sin(a)-5,cx+48*math.cos(a)+5,cy+48*math.sin(a)+5],fill=motif)
        for x in range(0,W,128):
            pass
    # front opening at u=.5
    c=W/2; w=78
    d.rectangle([c-w,0,c+w,H],fill=trim)
    d.rectangle([c-6,0,c+6,H],fill='#0b0b10')
    for y in range(30,H,96):
        for s in (-1,1):
            star8(d,c+s*w*0.52,y,24,base); star8(d,c+s*w*0.52,y,12,trim)
            d.ellipse([c+s*w*0.52-7,y+42,c+s*w*0.52+7,y+56],fill=base)
    d.line([(c-w,0),(c-w,H)],fill=motif2,width=6); d.line([(c+w,0),(c+w,H)],fill=motif2,width=6)
    # hem
    d.rectangle([0,H-70,W,H],fill=trim)
    for x in range(0,W,72):
        star8(d,x+36,H-35,22,base); 
    d.line([(0,H-70),(W,H-70)],fill=motif2,width=6)
    im.save('tex/'+fn)
robe('robe_king.png','#10235c','#d9a02c','#e2b04a','#fff0c0')
robe('robe_andijon.png','#1b7f6b','#e9d9a8','#f2ead0','#e0533d',['#1b7f6b','#f0e7cc','#d9483b','#f0e7cc'],'ikat')
robe('robe_qashqa.png','#8d1b1b','#e0a93a','#e9bb52','#fff0c0')
robe('robe_quilt.png','#17213f','#2c3a66','#2a3a6b','#8b97c4',kind='quilt')
robe('robe_green.png','#1d6b3a','#e8d79c','#bfe0a0','#f6f0cf',['#1d6b3a','#25834a'],'stripe')
robe('robe_orange.png','#d9721e','#f4e2b0','#8a2c12','#fff0c0',['#d9721e','#efb03e','#b5371f'],'stripe')
robe('robe_blue.png','#1f5fae','#f0e2b6','#ffffff','#f6c945',['#1f5fae','#3f8be0','#f0f0f0'],'stripe')
robe('robe_purple.png','#5b2a91','#f0d690','#f0d690','#ff9fd0',['#5b2a91','#7d43bd'],'stripe')
robe('robe_atlas.png','#e23b6d','#f8e08a','#ffd23f','#1d1d3a',['#e23b6d','#19a39b','#f6f3e6','#7a2fb0'],'ikat')
robe('robe_khorezm.png','#a8202c','#1c1c22','#7a1018','#f0d690',['#a8202c','#8d1420'],'stripe')

def back(fn,base,col,col2):
    W,H=480,698; im=Image.new('RGB',(W,H),'#efe3c2'); d=ImageDraw.Draw(im)
    d.rounded_rectangle([22,22,W-22,H-22],18,fill=base); d.rounded_rectangle([34,34,W-34,H-34],12,outline=col,width=4)
    m=Image.new('L',(W,H),0); ImageDraw.Draw(m).rounded_rectangle([42,42,W-42,H-42],10,fill=255)
    p=im.copy(); pd=ImageDraw.Draw(p)
    for r in range(16):
        for c in range(12):
            cx=c*44+(22 if r%2 else 0); cy=r*46+10
            star8(pd,cx,cy,17,col2); star8(pd,cx,cy,9,base)
    im.paste(p,(0,0),m); d=ImageDraw.Draw(im)
    d.ellipse([W/2-92,H/2-92,W/2+92,H/2+92],fill=base,outline=col,width=6); star8(d,W/2,H/2,74,col); star8(d,W/2,H/2,44,base)
    f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf',46); d.text((W/2,H/2),'K',font=f,fill=col,anchor='mm')
    im.save('tex/'+fn)
back('back_red.png','#7d1420','#f0cd78','#a32a34'); back('back_blue.png','#12255f','#f0cd78','#24409a')

# girih wall pattern (tile) grayscale-ish color
def girih(fn,base,line,fill):
    N=2048; im=Image.new('RGB',(N,N),base); d=ImageDraw.Draw(im); c=N/4
    for i in range(-1,6):
        for j in range(-1,6):
            cx=i*c; cy=j*c
            if (i+j)%2==0:
                star8(d,cx,cy,c*0.80,line,0,0.68); star8(d,cx,cy,c*0.74,fill,0,0.68); star8(d,cx,cy,c*0.36,line,math.pi/8,0.6); star8(d,cx,cy,c*0.30,base,math.pi/8,0.6)
            else:
                d.regular_polygon((cx,cy,c*0.28),4,fill=line); d.regular_polygon((cx,cy,c*0.22),4,fill=base); d.ellipse([cx-32,cy-32,cx+32,cy+32],fill=line)
    im=im.resize((1024,1024),Image.LANCZOS); im.save('tex/'+fn)
girih('girih_dark.png','#0d1330','#c8963a','#17204a'); girih('girih_red.png','#2a0b12','#d0a044','#4a1420'); girih('girih_teal.png','#0b2f38','#e0c06a','#0f4a55')
# carpet
def carpet():
    W,H=1024,2048; im=Image.new('RGB',(W,H),'#7c1322'); d=ImageDraw.Draw(im)
    for k,(m,c) in enumerate([(0,'#e2b34f'),(18,'#1a1f45'),(90,'#e2b34f'),(102,'#7c1322')]): d.rectangle([m,m,W-m,H-m],fill=c)
    for x in range(54,W,76):
        for y in (54,H-54): star8(d,x,y,26,'#e2b34f'); star8(d,x,y,13,'#7c1322')
    for y in range(54,H,76):
        for x in (54,W-54): star8(d,x,y,26,'#e2b34f'); star8(d,x,y,13,'#7c1322')
    for r in range(4):
        cy=(r+0.5)*H/4; star8(d,W/2,cy,200,'#1a1f45'); star8(d,W/2,cy,165,'#e2b34f'); star8(d,W/2,cy,150,'#a52433'); star8(d,W/2,cy,80,'#f2e3b8'); star8(d,W/2,cy,40,'#1a1f45')
        for s in (-1,1):
            for t in (-1,1): star8(d,W/2+s*280,cy+t*190,60,'#e2b34f'); star8(d,W/2+s*280,cy+t*190,34,'#1a1f45')
    im.save('tex/carpet.png')
carpet()
w=Image.open('/home/user/karta-game/server/web/assets/wood.webp').convert('RGB'); print(w.size); w.save('tex/wood.png')

# plain sleeves etc
def atlas_plain():
    im=Image.open('tex/robe_atlas.png'); a=im.crop((0,0,900,950)).resize((1024,1024)); W=Image.new('RGB',(2048,1024)); W.paste(a,(0,0)); W.paste(a,(1024,0)); W.save('tex/dress_atlas.png')
atlas_plain()
def dress(fn,base,c1,c2):
    W,H=2048,1024; im=Image.new('RGB',(W,H),base); d=ImageDraw.Draw(im); rnd=random.Random(9)
    for i in range(170):
        x,y=rnd.randrange(W),rnd.randrange(H-90); r=rnd.choice([18,24,30]); 
        for k in range(6):
            a=k*math.pi/3; d.ellipse([x+r*math.cos(a)-r*.6,y+r*math.sin(a)-r*.6,x+r*math.cos(a)+r*.6,y+r*math.sin(a)+r*.6],fill=c1)
        d.ellipse([x-r*.6,y-r*.6,x+r*.6,y+r*.6],fill=c2)
    d.rectangle([0,H-70,W,H],fill=c2); im.save('tex/'+fn)
dress('dress_teal.png','#0f8f8a','#ffd9ec','#ffcf4a'); dress('dress_red.png','#c21f4a','#ffe3b0','#ffcf4a')
def shirt(fn,a,b):
    W,H=2048,1024; im=Image.new('RGB',(W,H),a); d=ImageDraw.Draw(im)
    for x in range(0,W,128): d.rectangle([x,0,x+30,H],fill=b)
    for y in range(0,H,128): d.rectangle([0,y,W,y+30],fill=b)
    c=W/2; d.rectangle([c-14,0,c+14,H],fill='#f4f4f4'); 
    for y in range(40,H,120): d.ellipse([c-10,y,c+10,y+20],fill='#222')
    im.save('tex/'+fn)
shirt('shirt_blue.png','#2d5fa8','#173a72')
def vest():
    W,H=2048,1024; im=Image.new('RGB',(W,H),'#ff7a1a'); d=ImageDraw.Draw(im); c=W/2
    d.rectangle([c-150,0,c+150,H],fill='#3c4a5e'); d.rectangle([c-8,0,c+8,H],fill='#222')
    for y in (360,560): d.rectangle([0,y,W,y+70],fill='#f3f7c8')
    d.rectangle([c-150,0,c+150,H],fill='#3c4a5e')
    for x in (c-420,c+350): d.rectangle([x,0,x+70,H],fill='#f3f7c8')
    d.rectangle([0,H-300,W,H],fill='#2b3a55')
    im.save('tex/vest.png')
vest()

def felt():
    N=1024; im=Image.new('RGB',(N,N),'#12666a'); d=ImageDraw.Draw(im); c=N/2
    d.ellipse([0,0,N,N],fill='#0e5a5e'); d.ellipse([60,60,N-60,N-60],fill='#17777a'); d.ellipse([84,84,N-84,N-84],outline='#f0cd78',width=6)
    star8(d,c,c,300,'#12686b'); star8(d,c,c,190,'#1b8487'); star8(d,c,c,90,'#f0cd78'); star8(d,c,c,70,'#17777a')
    for k in range(16):
        a=k*math.pi/8; star8(d,c+405*math.cos(a),c+405*math.sin(a),26,'#f0cd78')
    im.save('tex/felt.png')
felt()
def brick(fn,a,b,m):
    W=H=1024; im=Image.new('RGB',(W,H),m); d=ImageDraw.Draw(im); rnd=random.Random(3)
    for r in range(16):
        for c in range(-1,9):
            x=c*128+(64 if r%2 else 0); y=r*64; k=rnd.uniform(.85,1.12); col=tuple(int(min(255,v*k)) for v in a); d.rounded_rectangle([x+4,y+4,x+124,y+60],6,fill=col)
    im.save('tex/'+fn)
brick('brick_red.png',(150,70,50),None,'#6d6a68'); brick('brick_clay.png',(196,142,88),None,'#a87642')
def windows(fn,seed,wall,n=6,m=9):
    W,H=768,1152; im=Image.new('RGB',(W,H),wall); d=ImageDraw.Draw(im); rnd=random.Random(seed)
    for i in range(n):
        for j in range(m):
            x=i*W/n; y=j*H/m; c=rnd.choice(['#ffcf73','#ffe3a0','#1b2742','#1b2742','#22304f','#8fb7ff']); d.rectangle([x+26,y+28,x+W/n-26,y+H/m-24],fill=c)
    im.save('tex/'+fn)
windows('win1.png',1,'#2a3550'); windows('win2.png',2,'#36425f',5,8); windows('win3.png',7,'#24304a',7,11)
