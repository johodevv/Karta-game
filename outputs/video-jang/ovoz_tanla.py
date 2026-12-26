import json, re, numpy as np, librosa, soundfile as sf
from lines import L
K=json.load(open("tanlov_kesh0.json"))
# "Maxsus karta dizayni" gift_32 dan, davomi gift_31 dan
def cutat(f,b):
    y,sr=librosa.load(f,sr=48000); w=[x for x in K[b]["w"]]; i=[k for k,z in enumerate(w) if z[0].lower().startswith("va")][0]; t0,t1=w[i-1][1],w[i][1]; a,b2=int((t0-.25)*sr),int((t1+.2)*sr); e=np.convolve(np.abs(y[max(0,a):b2]),np.ones(960)/960,"same"); return y,max(0,a)+int(e.argmin()),sr
y1,c1,sr=cutat("l/gift_32.wav","gift_32"); y2,c2,_=cutat("l/gift_31.wav","gift_31"); r=lambda z:np.sqrt((z[np.abs(z)>.02]**2).mean()); a,b=y1[:c1],y2[c2:]; b=b*r(a)/r(b); f=480; a[-f:]*=np.linspace(1,0,f); b[:f]*=np.linspace(0,1,f); g=np.concatenate([a,b]); sf.write("l/giftmix.wav",g,sr); print("ulangan joy",round(c1/sr,2),round(c2/sr,2))
W1=[z for z in K["gift_32"]["w"] if z[1]<c1/sr-.02]; W2=[(z[0],z[1]-c2/sr+c1/sr,z[2]) for z in K["gift_31"]["w"] if z[1]>=c2/sr-.12]; K["giftmix"]=dict(w=W1+W2)
pick=dict(open="open_2",karta="karta_1",title="title_1",s12="s12_2",s3="s3_1",play="play_2",days="days_2",pod="pod_32",gift="giftmix",rest="rest_2",fight="fight_1",end="end_41",izoh="izoh_2")
T=dict(open=1.08,karta=1.14,title=1.0,s12=1.1,s3=1.08,play=1.1,days=1.12,pod=1.12,gift=1.1,rest=1.12,fight=1.04,end=1.12,izoh=1.06)
out={}
for k,b in pick.items():
    ws=[]
    for z in K[b]["w"]:
        if ws and z[0][0] in "'‘’ʻ": ws[-1][0]+=z[0]
        else: ws.append([z[0],z[1]])
    n=len(L[k].split()); y,sr=librosa.load(f"l/{b}.wav",sr=16000); e=np.convolve(np.abs(y),np.ones(320)/320,"same"); on=np.where(e>.05*e.max())[0]/sr; s0,s1=on[0],on[-1]
    if len(ws)!=n:
        ln=[len(re.sub("[^a-zA-Z]","",w))+1.2 for w in L[k].split()]; c=np.cumsum([0]+ln[:-1])/sum(ln); ws=[[w,s0+(s1-s0)*q] for w,q in zip(L[k].split(),c)]; m="taxminiy"
    else: m="aniq"
    ws[0][1]=s0; out[k]=dict(f=f"l/{b}.wav",tempo=T[k],w=[round(max(s0,x[1]),3) for x in ws]); print(k,b,m,round(s0,2),round(s1,2),[(x[0],round(x[1],2)) for x in ws])
json.dump(out,open("tanlov.json","w"))
