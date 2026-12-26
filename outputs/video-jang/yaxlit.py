# Yaxlit ovoz yozuvidan vaqt jadvali: ovoz cho'zilmaydi va bo'laklanmaydi, faqat uzun pauzalar qisqaradi va gaplar oralig'i
# sahnalar zarbga (128 BPM) tushishi uchun bir oz suriladi. python3 yaxlit.py ../tts/yaxlit.json -> cues.json, ovoz.npy, voice.json
import numpy as np, subprocess, json, sys
SR=48000; BEAT=60/128; H=BEAT/2; Y=json.load(open(sys.argv[1])); L=Y["lines"]; NAFAS=Y.get("nafas",{}); # gap oldida nafas/kulgi bo'lsa: birinchi so'z aslida boshlangan soniya
TEMPO=float(sys.argv[2]) if len(sys.argv)>2 else 1.0
def raw(f,af): r=subprocess.run(["ffmpeg","-v","error","-i",f,"-af",af,"-ar",str(SR),"-ac","1","-f","f32le","-"],capture_output=True); return np.frombuffer(r.stdout,"<f4").copy()
x=raw(Y["f"],"highpass=f=70"); w=480; e=np.sqrt(np.convolve(x**2,np.ones(w)/w,"same"))[::w]; db=20*np.log10(e+1e-7); hi=np.percentile(db,95); lo=np.percentile(db,4)
# shovqin baland bo'lsagina (telefon yozuvi) yengil tozalash; ishlov yumshoq: ovoz tabiiy qolsin
dn=f"afftdn=nr={min(14,max(6,lo-hi+58)):.0f}:nf={max(-70,min(-25,lo)):.0f}," if lo-hi>-52 and not Y.get("toza") else "" # "toza": studiya/dastur yozuvi, tozalash shart emas
sp=f",rubberband=tempo={TEMPO:.3f}:pitchq=quality" if TEMPO!=1 else ""
x=raw(Y["f"],f"{dn}highpass=f=70,equalizer=f=3600:t=q:w=1:g=1.5,acompressor=threshold=-20dB:ratio=2:attack=8:release=140:makeup=1.5{sp}"); x*=.16/np.sqrt((x[np.abs(x)>.02*np.abs(x).max()]**2).mean()); print("tozalash:",dn or "kerak emas","| shovqin darajasi",round(lo-hi,1),"dB")
for v in L.values():
    for z in v: z[1]/=TEMPO; z[2]/=TEMPO
for k,z in NAFAS.items(): # gap oldidagi hayajonli nafas musiqa ostida ham eshitilsin
    i,j=int(L[k][0][1]*SR),int((z/TEMPO-.015)*SR); r=x[i:j]; q=np.sqrt((r**2).mean()); f=np.ones(j-i)*min(2.6,.05/max(q,1e-6)) if q<.05 else np.ones(j-i); n=min(720,(j-i)//3); u=np.linspace(0,1,n); f[:n]=1+(f[:n]-1)*u; f[-n:]=1+(f[-n:]-1)*u[::-1]; x[i:j]=r*f
w=480; e=np.sqrt(np.convolve(x**2,np.ones(w)/w,"same"))[::w]; pk=np.percentile(e,95)
order=[k for k in ("open","karta","title","s12","s3","play","days","pod","gift","rest","fight","end","izoh") if k in L]
scene=dict(open=["stop","who"],karta=["cards"],title=["title"],s12=["s1","s2"],s3=["s3"],play=["play"],days=["days"],pod=["podium"],gift=["gift"],rest=["rest"],fight=["fight"],end=["end"],izoh=["izoh"])
TAIL=dict(title=.4,pod=.3,gift=.3,rest=.2,fight=.25) # tomosha uchun qo'shimcha joy (musiqa va effektlar)
INMAX=.34; GAPMIN,GAPMAX=.1,.4; LEAD=.05
def low(t0,t1): i,j=int(t0*100),max(int(t0*100)+1,int(t1*100)); return (i+int(np.argmin(np.convolve(e[i:j],np.ones(3)/3,"same"))))/100
out=np.zeros(int((Y["d"]/TEMPO+20)*SR)); Q={"stop":0.0,"w":{}}; t=.05; up=lambda z:np.ceil((z-1e-6)/H)*H
def add(s0,s1,at): # manba bo'lagini joyiga qo'yish, chetlari yumshoq
    y=x[int(s0*SR):int(s1*SR)].copy(); f=min(480,len(y)//4); y[:f]*=np.linspace(0,1,f); y[-f:]*=np.linspace(1,0,f); i=int(at*SR); out[i:i+len(y)]+=y
prev=None
for n,k in enumerate(order):
    P=L[k]; a,b=P[0][1],P[-1][2]; nx=L[order[n+1]][0][1] if n+1<len(order) else len(x)/SR; pv=L[order[n-1]][-1][2] if n else 0.
    # gap oldidagi nafas ham o'zi bilan ko'chadi: pauzaning eng jim joyidan kesiladi
    c0=max(0,a-.05) if n==0 else max(pv+.01,low(max(pv,a-.34),max(a-.02,pv+.02))); c1=min(len(x)/SR,low(b+.02,max(b+.05,min(nx,b+.4))) if n+1<len(order) else b+.35)
    if n==0: st=t
    else:
        gap=min(GAPMAX,max(GAPMIN,a-pv))+TAIL.get(order[n-1],0); c=up(prev+gap-LEAD-H*.45); Q[scene[k][0]]=round(float(c),4); st=c+LEAD # sahna zarbda, gap undan LEAD keyin
    seg=[[c0,c1]]; shift=[] # ichki uzun pauzalarni qisqartirish
    for p,q in zip(P,P[1:]):
        g=q[1]-p[2]
        if g>INMAX:
            m=low(p[2]+.04,q[1]-.02); cut=g-INMAX; u=max(p[2]+.03,m-cut/2); seg[-1][1]=u; seg.append([u+cut,c1]); shift.append((u,cut))
    mp=lambda z:st+(z-a)-sum(c for u,c in shift if z>u)
    for s0,s1 in seg: add(s0,s1,mp(s0+1e-6) if s0>c0 else st-(a-c0))
    Q["w"][k]=[round(float(mp(z[1])),3) for z in P]; Q["w"][k][0]=round(float(mp(NAFAS[k]/TEMPO)),3) if k in NAFAS else Q["w"][k][0]; prev=float(mp(b))
    if k=="open": Q["who"]=round(Q["w"][k][1]-.08,4)
    if k=="s12": Q["s2"]=round(Q["w"][k][2]-.07,4)
Q["fin"]=round(float(up(prev+1.05)),4); W=Q["w"]
Q["hits"]=[round(z,3) for z in (.13,W["open"][3],W["karta"][2],W["title"][1],W["s12"][1],W["s12"][3],W["s3"][3],W["s3"][4],W["play"][0],W["play"][2],W["days"][2]+.06,W["pod"][6],W["gift"][2],W["gift"][4],W["gift"][6],W["rest"][1],W["rest"][5],W["fight"][2],W["end"][3],W["izoh"][0])]
N=int(round(Q["fin"]*30))*SR//30; v=np.tanh(out[:N]*1.05); np.save("ovoz.npy",v.astype("f4")); json.dump(Q,open("cues.json","w"))
F=SR//30; m=np.array([np.sqrt((v[i*F:(i+1)*F]**2).mean()) for i in range(N//F)]); m=np.clip(m/np.percentile(m[m>.01],85),0,1)**.7; m[m<.14]=0; json.dump([round(float(z),2) for z in m],open("voice.json","w"))
import wave
with wave.open("yaxlit_ovoz.wav","wb") as f: f.setnchannels(1); f.setsampwidth(2); f.setframerate(SR); f.writeframes((np.clip(v,-1,1)*32767).astype("<i2").tobytes())
print({k:(round(z,2) if isinstance(z,float) else "") for k,z in Q.items()}); print("kadr",N//F,"davomiyligi",round(N/SR,2),"| yozuvda",round(Y["d"],2))
