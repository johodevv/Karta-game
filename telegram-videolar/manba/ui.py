from PIL import Image, ImageDraw, ImageFont, ImageFilter
import os, math
T='/home/user/kx/tex/'; F='/usr/share/fonts/opentype/inter/'
def f(sz,w='Bold'): return ImageFont.truetype(F+('InterDisplay-' if w in('Black','ExtraBold') else 'Inter-')+w+'.otf',sz)
W,H=720,1500
def grad(c1,c2,w=W,h=H):
    im=Image.new('RGB',(1,h)); 
    for y in range(h): im.putpixel((0,y),tuple(int(a+(b-a)*y/h) for a,b in zip(c1,c2)))
    return im.resize((w,h))
def btn(d,box,c1,txt,sz=40,fg='#ffffff',out='#f0cd78',r=26):
    d.rounded_rectangle(box,r,fill=c1,outline=out,width=5); d.text(((box[0]+box[2])/2,(box[1]+box[3])/2),txt,font=f(sz,'Black'),fill=fg,anchor='mm')
def goat(d,cx,cy,s,shield=True):
    g='#e8b64a'; dk='#8a5a14'; nv='#142a5e'
    if shield: d.polygon([(cx-s,cy-s*0.95),(cx,cy-s*1.15),(cx+s,cy-s*0.95),(cx+s*0.92,cy+s*0.3),(cx,cy+s*1.2),(cx-s*0.92,cy+s*0.3)],fill=nv,outline=g,width=max(2,int(s*0.09)))
    for q in(-1,1):
        d.arc([cx+q*s*0.42-s*0.36,cy-s*0.62,cx+q*s*0.42+s*0.36,cy+s*0.12],0 if q>0 else 0,360,fill=g,width=max(3,int(s*0.17)))
    d.polygon([(cx-s*0.36,cy-s*0.5),(cx+s*0.36,cy-s*0.5),(cx+s*0.27,cy+s*0.2),(cx+s*0.1,cy+s*0.68),(cx-s*0.1,cy+s*0.68),(cx-s*0.27,cy+s*0.2)],fill=g)
    for q in(-1,1): d.ellipse([cx+q*s*0.18-s*0.07,cy-s*0.2,cx+q*s*0.18+s*0.07,cy-s*0.06],fill=dk)
    d.polygon([(cx-s*0.09,cy+s*0.42),(cx+s*0.09,cy+s*0.42),(cx,cy+s*0.55)],fill=dk)
def chat(press=False,n=''):
    im=grad((23,33,50),(14,20,33)); d=ImageDraw.Draw(im)
    for i in range(60):
        x=(i*173)%W; y=(i*331)%H; d.ellipse([x,y,x+7,y+7],fill='#22314c')
    d.rectangle([0,0,W,170],fill='#1d2a40'); d.ellipse([40,48,130,138],fill='#7d1420',outline='#f0cd78',width=5); goat(d,85,92,30)
    d.text((155,58),'KartaXona',font=f(42,'Black'),fill='#fff'); d.text((155,110),'bot',font=f(30,'Medium'),fill='#8fa5c8')
    d.rounded_rectangle([40,230,640,980],36,fill='#26364f')
    d.rounded_rectangle([60,250,620,640],24,fill='#5b1a12'); 
    w=Image.open(T+'wood.png').crop((300,0,700,280)).resize((560,390)); m=Image.new('L',(560,390),0); ImageDraw.Draw(m).rounded_rectangle([0,0,559,389],24,fill=255); im.paste(w,(60,250),m); d=ImageDraw.Draw(im)
    d.text((340,360),'KARTAXONA',font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf',70),fill='#f4dca0',anchor='mm',stroke_width=5,stroke_fill='#2b1206'); goat(d,340,510,66)
    d.text((70,680),'Xush kelibsan!',font=f(44,'Black'),fill='#fff'); d.text((70,745),'Bura va Durak.\nJonli raqiblar bilan o‘yna.',font=f(36,'Medium'),fill='#d5e0f2',spacing=12)
    d.text((70,880),'Viloyatlar jangi ketyapti!',font=f(36,'Bold'),fill='#ffcf5a')
    btn(d,[40,1010,640,1130],'#3f8a2a' if not press else '#6cc24a','O‘YNASH',56)
    d.rounded_rectangle([40,1360,680,1450],45,fill='#1d2a40'); d.text((90,1405),'Xabar',font=f(34,'Medium'),fill='#6f84a8',anchor='lm')
    im.save(T+f'scr_chat{int(press)}.png')
REG=['Andijon','Buxoro','Farg‘ona','Jizzax','Namangan','Navoiy','Qashqadaryo','Qoraqalpog‘iston','Samarqand','Sirdaryo','Surxondaryo','Toshkent shahri','Toshkent viloyati','Xorazm']
def region(sel=None,name='region'):
    w=Image.open(T+'wood.png').resize((2667,1500)).crop((900,0,1620,1500)); im=Image.blend(w,Image.new('RGB',(W,H),'#160e08'),0.55); d=ImageDraw.Draw(im)
    d.text((W/2,110),'Viloyatingni tanla',font=f(56,'Black'),fill='#f1ce79',anchor='mm')
    for i,r in enumerate(REG):
        x=36+(i%2)*330; y=190+(i//2)*178; on=i==sel
        d.rounded_rectangle([x,y,x+318,y+156],24,fill='#3f8a2a' if on else '#2a1a0c',outline='#9bea6a' if on else '#c58d2c',width=6 if on else 4)
        sz=36
        if len(r)>14: sz=32
        d.text((x+159,y+78),r.replace('Toshkent ','Toshkent\n') if 'Toshkent' in r else r,font=f(sz,'Black'),fill='#fff' if on else '#f0e0b5',anchor='mm',align='center')
        if on: d.ellipse([x+262,y-14,x+320,y+44],fill='#9bea6a'); d.line([(x+277,y+14),(x+288,y+27),(x+306,y+2)],fill='#143c08',width=8)
    im.save(T+f'scr_{name}.png')
def cardimg(n,h):
    c=Image.open(T+'cards/'+n+'.png').convert('RGB'); w=int(h*480/698); c=c.resize((w,h),Image.LANCZOS); m=Image.new('L',(w*2,h*2),0); ImageDraw.Draw(m).rounded_rectangle([0,0,w*2-1,h*2-1],int(h*0.09),fill=255); return c,m.resize((w,h),Image.LANCZOS)
def pastec(im,n,cx,cy,h,ang=0,back=False):
    if back: 
        c=Image.open(T+'back_red.png').convert('RGB'); w=int(h*480/698); c=c.resize((w,h),Image.LANCZOS); m=Image.new('L',(w,h),0); ImageDraw.Draw(m).rounded_rectangle([0,0,w-1,h-1],int(h*0.05),fill=255)
    else: c,m=cardimg(n,h)
    sh=Image.new('RGBA',(c.width+40,c.height+40),(0,0,0,0)); a=Image.new('L',sh.size,0); a.paste(m,(20,24)); a=a.filter(ImageFilter.GaussianBlur(8)).point(lambda v:int(v*.5)); 
    r=Image.new('RGBA',sh.size,(0,0,0,0)); r.putalpha(a); t=Image.new('RGBA',sh.size,(0,0,0,0)); t.paste(c,(20,20),m); r.alpha_composite(t); r=r.rotate(ang,expand=True,resample=Image.BICUBIC)
    im.paste(r.convert('RGB'),(int(cx-r.width/2),int(cy-r.height/2)),r.getchannel('A'))
def table(state,name):
    im=grad((22,82,88),(10,44,52)); d=ImageDraw.Draw(im)
    for (x,y,s) in((60,330,46),(660,300,40),(70,1010,50),(655,1060,44),(610,120,30)):
        for k in range(5):
            a=k*2*math.pi/5; d.ellipse([x+s*.6*math.cos(a)-s*.42,y+s*.6*math.sin(a)-s*.42,x+s*.6*math.cos(a)+s*.42,y+s*.6*math.sin(a)+s*.42],fill='#b5503c')
        d.ellipse([x-s*.25,y-s*.25,x+s*.25,y+s*.25],fill='#f0cd78')
    d.ellipse([20,330,700,1010],fill='#4a2a12',outline='#c58d2c',width=6); d.ellipse([62,372,658,968],fill='#ecd9a6'); d.ellipse([92,402,628,938],outline='#cdb06c',width=4)
    d.rounded_rectangle([300,60,420,180],24,fill='#4c5a6e',outline='#f0cd78',width=5); d.text((360,120),'R',font=f(64,'Black'),fill='#fff',anchor='mm'); d.text((360,212),'Raqib',font=f(36,'Bold'),fill='#fff',anchor='mm')
    nb=2 if state<2 else 1
    for i in range(nb): pastec(im,'',360-40*(nb-1)+80*i,290,150,8-16*i if nb>1 else 0,back=True)
    if state==0:
        pastec(im,'10H',360,640,300,-4); hand=['6S','AH','KH']
    elif state==1:
        pastec(im,'10H',340,640,300,-4); pastec(im,'KH',410,690,300,9); hand=['6S','AH']
    else:
        pastec(im,'10H',340,640,300,-4); pastec(im,'KH',410,690,300,9); hand=['AH']
    n=len(hand)
    for i,c in enumerate(hand): pastec(im,c,360+(i-(n-1)/2)*190,1270,330,-(i-(n-1)/2)*7)
    d=ImageDraw.Draw(im)
    if state<2:
        d.rounded_rectangle([190,1010,530,1080],35,fill='#3f8a2a',outline='#9bea6a',width=4); d.text((360,1045),'Sening navbating',font=f(34,'Bold'),fill='#fff',anchor='mm')
    im.save(T+f'scr_{name}.png')
def win(plus=True,name='win'):
    im=Image.open(T+'scr_table2.png').filter(ImageFilter.GaussianBlur(7)); im=Image.blend(im,Image.new('RGB',im.size,'#0a1c10'),0.45); d=ImageDraw.Draw(im)
    for k in range(24):
        a=k*math.pi/12; 
        if k%2==0: d.polygon([(360,620),(360+1100*math.cos(a),620+1100*math.sin(a)),(360+1100*math.cos(a+.13),620+1100*math.sin(a+.13))],fill='#2f5a24')
    d.text((360,430),'YUTDING!',font=f(118,'Black'),fill='#ffd85a',anchor='mm',stroke_width=9,stroke_fill='#3a1c05')
    d.ellipse([170,560,550,940],fill='#3f8a2a',outline='#ffd85a',width=14); d.text((360,745),'+1' if plus else 'GG',font=f(220,'Black'),fill='#fff',anchor='mm',stroke_width=8,stroke_fill='#143c08')
    d.text((360,1020),'viloyatingga ochko' if plus else 'Zo‘r o‘yin!',font=f(52,'Black'),fill='#fff',anchor='mm'); im.save(T+f'scr_{name}.png')
def score(name,rows,hot=None):
    W2,H2=1400,1000; im=Image.new('RGB',(W2,H2),'#0a0a1e'); d=ImageDraw.Draw(im); d.rounded_rectangle([14,14,W2-14,H2-14],40,outline='#e8a92f',width=14); d.text((W2/2,120),'VILOYATLAR JANGI',font=f(104,'Black'),fill='#ffd76a',anchor='mm')
    for i,(n,s,c) in enumerate(rows):
        y=230+i*250; d.rounded_rectangle([60,y,W2-60,y+214],34,fill='#b3201f' if hot==i else '#1c1a44',outline='#ffb13a' if hot==i else '#4a4690',width=8); d.text((120,y+107),n,font=f(92,'Black'),fill='#ffffff',anchor='lm'); d.text((W2-120,y+107),s,font=f(170,'Black'),fill=c,anchor='rm')
    im.save(T+f'scr_{name}.png')
def scores():
    Y='#ffd23f'; 
    for k in('69','70','71','7?'): score('sc'+k.replace('?','q'),[('Qashqadaryo','89',Y),('Toshkent v.',k,'#7bff8a' if k!='69' else Y),('Samarqand','61',Y)],1 if k!='69' else None)
if __name__=='__main__':
    scores()
    chat(False);chat(True);region();
    region(0,'region_and'); region(6,'region_qash'); region(13,'region_xor')
    table(0,'table0');table(1,'table1');table(2,'table2');win();win(False,'win2')
