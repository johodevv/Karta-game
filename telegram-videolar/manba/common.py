from sets import *
TALK=lambda t,s=0: max(0,0.045+0.055*math.sin(t*17+s)+0.035*math.sin(t*29.3+s*2))
def blinkf(t,s=0):
    p=(t+s*1.37)%2.7; return ss(0,0.07,p)*(1-ss(0.09,0.19,p)) if p<0.2 else 0
def phone_shot(seq,hand=True,spin=True,accent='#ffb347',z=0,hero_k=None):
    """seq: list of (t,screen,tapxy or None)  tap at uv on screen just before the switch"""
    def setup(sc):
        world('#0a0f26',0.5); floor('#141031',rough=0.2)
        arch_wall(4.2,glow=accent,emit=0.6)
        p,tx=phone(loc=(0,-0.2,1.45),h=2.35,emit=1.15); W,Hh=p['w'],p['h']
        stage_lights(150,320,90,(0,0,1.4)); 
        H=None
        if hand:
            sk=mat('skinp_h','#e2a57c',rough=0.5,sss=0.12,spec=.35); H=empty('H'); hand_mesh('point',sk,H,-1); H.scale=(2.1,)*3
            sl=mat('sl_robe_andijon.png',tex='robe_andijon.png',rough=.75,sheen=.25); lathe([(0.0,-0.05),(0.055,-0.03),(0.085,0.02),(0.12,-0.35),(0.13,-0.9)][1:],sl,H,seg=24); lathe([(0.088,0.02),(0.098,0.0),(0.098,-0.05),(0.09,-0.07)],mat('cuffh','#e9d9a8',rough=.4,metal=.6),H,seg=24)
        cs=[card(n,loc=(0,0,0),h=0.62,back='back_red.png') for n in('AS','KH','6D','QC','10S','AH')]
        cam=camera((0,-6.3,1.55),(0,0,1.45),58)
        for s in seq: img('scr_'+s[1]+'.png')
        def up(t):
            cur=seq[0]
            for s in seq:
                if t>=s[0]: cur=s
            tx.image=img('scr_'+cur[1]+'.png')
            e=back(t/0.45,1.6); p.scale=(lerp(0.6,1,e),)*3
            pulse=max(0,1-(t-cur[0])/0.25) if t>=cur[0] and cur[0]>0 else 0
            p.rotation_euler=(0.04*wob(t,0.31)+0.06*pulse,0.03*wob(t,0.4),lerp(1.2,0,e)+0.13*wob(t,0.23)); p.location=(0,-0.2,1.45+0.03*wob(t,0.5)-0.03*pulse)
            if H:
                # next tap target
                tgt=None
                for i in range(1,len(seq)):
                    if seq[i][2] and t<seq[i][0]+0.18: tgt=seq[i]; prev=seq[i-1]; break
                if tgt is None: H.location=(1.2+3*ss(0,0.5,t-seq[-1][0]),-1.0,0.2); 
                else:
                    u,v=tgt[2]; lx=(u-.5)*W*p.scale[0]; lz=(v-.5)*Hh*p.scale[0]
                    M=Matrix.Translation(p.location)@Euler(p.rotation_euler).to_matrix().to_4x4(); w=M@Vector((lx,-0.08,lz))
                    tt=tgt[0]-t; near=ss(0.75,0.12,tt); press=ss(0.12,0.0,tt)*(1 if tt>0 else max(0,1+tt/0.18))
                    d=Vector((-0.45,0.55,0.75)).normalized()
                    tip=Vector(w)+Vector((0.55*(1-near)+0.05,-0.55*(1-near)-0.10*(1-press),-0.75*(1-near)))
                    H.rotation_mode='QUATERNION'; z_=d; pn=Vector((0,0.6,-0.8)); y=-(pn-z_*pn.dot(z_)); y.normalize(); x=y.cross(z_); H.rotation_quaternion=Matrix((x,y,z_)).transposed().to_quaternion()
                    H.location=tip-(d*0.235*2.1)
            for i,c in enumerate(cs):
                a=t*0.55+i*math.pi/3; r=1.55; c.location=(r*math.sin(a)*0.92,0.9+0.7*math.cos(a),1.5+0.95*math.cos(i*2.1)+0.12*wob(t,0.4,i)); c.rotation_euler=(0.3*wob(t,0.3,i),0.4*wob(t,0.25,i*2),a*1.4)
        return up
    return setup
def run(name,shots,only=None,frames=None,fps=24,**kw):
    base=f'/home/user/kx/out/{name}'
    for sn,(dur,setup) in shots.items():
        if only and sn not in only: continue
        render_shot(f'{base}/{sn}' if frames is None else f'/tmp/st/{name}/{sn}',setup,dur,fps,only=frames(dur) if frames else None,**kw)
def cli(name,shots):
    import sys
    a=sys.argv[1:]
    if a and a[0]=='still':   # still shot frac frac ...
        sn=a[1].split(','); fr=[float(x) for x in a[2:]] or [0.5]
        run(name,shots,None if sn==['all'] else sn,frames=lambda d:[int(round(x*(d-0.05)*24)) for x in fr])
    else: run(name,shots,a[0].split(',') if a else None)
def table3d(loc=(0,0,0),r=1.5,h=0.78,parent=None):
    e=empty('table',parent,loc); wd=mat('wood','#5a2f14',rough=.35,coat=.5); g=mat('gold','#e8a92f',rough=0.25,metal=1)
    fm=mat('felt',tex='felt.png',rough=.9,sheen=.3); N=64; V=[(r*.93*math.cos(2*math.pi*i/N),r*.93*math.sin(2*math.pi*i/N),h+.002) for i in range(N)]; mesh_obj('felt',V,[tuple(range(N))],fm,e,smooth=False,uvs=[(v[0]/(2*r*.93)+.5,v[1]/(2*r*.93)+.5) for v in V])
    lathe(rprof([(r*.90,h-.10),(r*1.0,h-.08),(r*1.04,h-.01),(r*1.0,h+.04),(r*.93,h+.02),(r*.92,h)],4),wd,e,seg=72); lathe([(r*1.035,h-.06),(r*1.055,h-.045),(r*1.035,h-.03)],g,e,seg=72); lathe(rprof([(.55,0),(.5,.06),(.2,.2),(.16,h*.6),(.3,h-.12)],4),wd,e,seg=32)
    return e
def smallphone(parent,loc=(0,0,0),rot=(0,0,0),h=0.42,scr='table0',emit=1.6):
    p,tx=phone(parent,loc,rot,h,emit); tx.image=img('scr_'+scr+'.png'); return p
RAQIB=dict(robe='robe_quilt.png',hat='doppi_red.png',skin='#d2946a',mustache=True,brow_w=1.7,belt='#8f1524',cuff='#c9a24a',eye='#20140a',fat=1.08)
