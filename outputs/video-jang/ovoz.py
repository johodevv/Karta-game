# Ovozni vaqtiga qo'yish: sukutni kesish, sig'dirish (ohang o'zgarmaydi), musiqani pasaytirish, og'iz harakati (voice.json).
import numpy as np, subprocess, json, sys, wave
SR=48000; N=int(33.5*SR); TT="../tts/"
pick=json.load(open("pick.json"))
Q=dict(open=(.36,5.42),title=(5.52,7.46),s1=(7.55,9.46),s2=(9.55,11.95),s3=(12.05,15.4),play=(15.55,18.42),days=(18.55,20.95),podium=(21.05,24.92),rest=(25.05,26.95),fight=(27.05,29.45),end=(29.75,33.2))
def load(f,tempo):
    af=f"highpass=f=75,equalizer=f=220:t=q:w=1:g=-2,equalizer=f=3600:t=q:w=1.1:g=3.5,acompressor=threshold=-20dB:ratio=3.2:attack=6:release=90:makeup=2,atempo={tempo:.4f}"
    r=subprocess.run(["ffmpeg","-v","error","-i",f,"-af",af,"-ar",str(SR),"-ac","1","-f","f32le","-"],capture_output=True); return np.frombuffer(r.stdout,"<f4").copy()
def edges(x):
    w=480; e=np.sqrt(np.convolve(x**2,np.ones(w)/w,"same")); on=np.where(e>.02*e.max()+.004)[0]; return max(0,on[0]-1200),min(len(x),on[-1]+2400)
v=np.zeros(N)
for k,(a,b) in Q.items():
    f=TT+pick[k]; x=load(f,1); i,j=edges(x); d=(j-i)/SR; tempo=min(1.28,max(1,d/(b-a)))
    if tempo>1.001: x=load(f,tempo); i,j=edges(x)
    x=x[i:j]; fd=240; x[:fd]*=np.linspace(0,1,fd); x[-fd:]*=np.linspace(1,0,fd); x*=.17/np.sqrt((x[np.abs(x)>.02]**2).mean()); s=int(a*SR); x=x[:N-s]; v[s:s+len(x)]+=x
    print(k,pick[k],round(d,2),"-> x%.2f"%tempo,"tugaydi",round(a+len(x)/SR,2),"chegara",b, "SIG'MADI" if a+len(x)/SR>b+.12 else "")
v=np.tanh(v*1.5)/1.15
st=np.load("stems.npz"); mus,fx=st["mus"][:N].astype(float),st["fx"][:N].astype(float)
w=int(.05*SR); e=np.sqrt(np.convolve(v**2,np.ones(w)/w,"same")); g=np.clip(e/.07,0,1)
# silliq pasayish: tez tushadi, sekin ko'tariladi
o=np.zeros(N//48+1); c=0
for i,z in enumerate(g[::48]): c+= (z-c)*(.03 if z>c else .0045); o[i]=c
o=np.interp(np.arange(N),np.arange(len(o))*48,o)[:,None]
mix=mus*.6*(1-.66*o)+fx*.55*(1-.45*o)+v[:,None]*1.12; mix=np.tanh(mix*1.2)/np.tanh(1.2)*.93
def save(n,x):
    with wave.open(n,"wb") as f: f.setnchannels(x.shape[1]); f.setsampwidth(2); f.setframerate(SR); f.writeframes((np.clip(x,-1,1)*32767).astype("<i2").tobytes())
save("ovozli.wav",mix); save("faqat_ovoz.wav",v[:,None])
F=SR//30; m=np.array([np.sqrt((v[i*F:(i+1)*F]**2).mean()) for i in range(1005)]); m=np.clip(m/np.percentile(m[m>.01],88),0,1)**.7; m[m<.12]=0; json.dump([round(float(z),2) for z in m],open("voice.json","w"))
