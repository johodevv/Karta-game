# Vaqt jadvali: tanlangan gaplarni (tts/tanlov.json) zarbga moslab teradi -> cues.json, ovoz.npy (toza ovoz), voice.json
import numpy as np, subprocess, json, re
SR=48000; TT="../tts/"; BEAT=60/128; H=BEAT/2
P=json.load(open(TT+"tanlov.json")) # gap -> {f, w:[so'z boshlanishi], tempo}
def load(f,tempo,extra=""):
    af=f"highpass=f=85,equalizer=f=250:t=q:w=1:g=-1.5,equalizer=f=2800:t=q:w=1.2:g=2.5,equalizer=f=8500:t=q:w=1:g=2,acompressor=threshold=-22dB:ratio=4:attack=4:release=70:makeup=3,atempo={tempo:.4f}{extra}"
    r=subprocess.run(["ffmpeg","-v","error","-i",f,"-af",af,"-ar",str(SR),"-ac","1","-f","f32le","-"],capture_output=True); return np.frombuffer(r.stdout,"<f4").copy()
def edges(x):
    w=480; e=np.sqrt(np.convolve(x**2,np.ones(w)/w,"same")); on=np.where(e>.035*e.max())[0]; return max(0,on[0]-600),min(len(x),on[-1]+1800)
V={}
for k,p in P.items():
    x=load(TT+p["f"],p["tempo"]); i,j=edges(x); y=x[i:j]; y[:200]*=np.linspace(0,1,200); y[-900:]*=np.linspace(1,0,900); y*=.18/np.sqrt((y[np.abs(y)>.02]**2).mean()); V[k]=(y,[max(0,w/p["tempo"]-i/SR) for w in p["w"]])
Q={"stop":0.0,"w":{}}; at={}; t=.07
up=lambda t:np.ceil((t-1e-6)/H)*H
# gap -> sahna(lar); sahna ovozdan LEAD oldin boshlanadi
LEAD=.05; GAP=.05
order=[("open",["stop","who"]),("karta",["cards"]),("title",["title"]),("s12",["s1","s2"]),("s3",["s3"]),("play",["play"]),("days",["days"]),("pod",["podium"]),("gift",["gift"]),("rest",["rest"]),("fight",["fight"]),("end",["end"]),("izoh",["izoh"])]
TAIL=dict(title=.45,s3=.3,play=.12,pod=.35,gift=.4,rest=.3,fight=.3,days=.1,end=.12)
for k,sc in order:
    y,w=V[k]; d=len(y)/SR
    if k!="open": c=up(t+GAP-.02); Q[sc[0]]=round(float(c),4); t=c+LEAD
    at[k]=t; Q["w"][k]=[round(float(t+z),3) for z in w]
    if k=="open": Q["who"]=round(Q["w"][k][1]-.08,4)
    if k=="s12": Q["s2"]=round(Q["w"][k][2]-.07,4)
    t+=d+TAIL.get(k,0)
Q["fin"]=round(float(up(t+1.05)),4); W=Q["w"]
Q["hits"]=[round(z,3) for z in (.13,W["open"][3],W["karta"][2],W["title"][1],W["s12"][1],W["s12"][3],W["s3"][3],W["s3"][4],W["play"][0],W["play"][2],W["days"][2]+.06,W["pod"][6],W["gift"][2],W["gift"][4],W["gift"][6],W["rest"][1],W["rest"][5],W["fight"][2],W["end"][3],W["izoh"][0])]
N=int(round(Q["fin"]*30))*SR//30; v=np.zeros(N+SR)
for k,(y,_) in V.items(): s=int(at[k]*SR); v[s:s+len(y)]+=y
v=np.tanh(v*1.15)/1.0; np.save("ovoz.npy",v[:N].astype("f4")); json.dump(Q,open("cues.json","w"))
F=SR//30; n=N//F; m=np.array([np.sqrt((v[i*F:(i+1)*F]**2).mean()) for i in range(n)]); m=np.clip(m/np.percentile(m[m>.01],85),0,1)**.7; m[m<.14]=0; json.dump([round(float(z),2) for z in m],open("voice.json","w"))
print({k:(round(z,2) if isinstance(z,float) else "") for k,z in Q.items()}); print("kadr",n)
