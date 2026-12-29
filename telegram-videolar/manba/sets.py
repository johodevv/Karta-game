from chars import *
FONT='/usr/share/fonts/opentype/inter/InterDisplay-Black.otf'
def tmat(name,tex,rep=(1,1),rough=0.6,emit=0,coat=0,metal=0):
    if name in MATS: return MATS[name]
    m=mat(name,tex=tex,rough=rough,coat=coat,metal=metal); nt=m.node_tree
    t=[n for n in nt.nodes if n.type=='TEX_IMAGE'][0]; uv=nt.nodes.new('ShaderNodeTexCoord'); mp=nt.nodes.new('ShaderNodeMapping')
    mp.inputs['Scale'].default_value=(rep[0],rep[1],1); nt.links.new(uv.outputs['UV'],mp.inputs['Vector']); nt.links.new(mp.outputs['Vector'],t.inputs['Vector'])
    b=nt.nodes.get('Principled BSDF')
    if emit: nt.links.new(t.outputs['Color'],b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value=emit
    return m
def floor(col='#15132b',rough=0.22,coat=0.3,size=40,z=0):
    return plane(size,size,mat('floor'+col,col,rough=rough,coat=coat),loc=(0,0,z),rot=(-math.pi/2,0,0))
def num3d(s,size,loc,col='#ffb92e',emit=2.5,parent=None,rot=(math.pi/2,0,0),depth=0.10):
    m=mat('num'+col,tuple((int(col[i:i+2],16)/255)**1.35*0.8 for i in(1,3,5)),rough=0.35,emit=0.55,emit_col=tuple((int(col[i:i+2],16)/255)**1.5 for i in(1,3,5)),coat=0.3)
    o=text3d(s,size,depth*size,m,parent,loc,rot,bevel=0.010*size,font=FONT); o.data.space_character=1.12
    side=mat('nums'+col,tuple(c*0.45 for c in (int(col[i:i+2],16)/255 for i in(1,3,5))),rough=0.35,metal=0.3)
    b=text3d(s,size,depth*size*0.9,side,o,(0,0,-0.03*size),(0,0,0),bevel=0.022*size,font=FONT); b.data.space_character=1.12
    return o
def bake(chars_fn):
    """build a posed lite char with chars_fn(), join into one mesh datablock, delete the parts; returns mesh"""
    before=set(bpy.data.objects); chars_fn(); new=[o for o in bpy.data.objects if o not in before]
    bpy.context.view_layer.update(); dg=bpy.context.evaluated_depsgraph_get()
    bm=bmesh.new(); mats=[]; uvl=None
    me=bpy.data.meshes.new('baked'); V=[];F=[];MI=[];UV=[]
    for o in new:
        if o.type not in('MESH','CURVE','FONT') or o.hide_render: continue
        e=o.evaluated_get(dg); m=e.to_mesh(); 
        base=len(V); M=o.matrix_world; V+= [tuple(M@v.co) for v in m.vertices]
        slots=[s.material for s in o.material_slots] or [None]
        ul=m.uv_layers.active
        for p in m.polygons:
            F.append(tuple(base+i for i in p.vertices)); mm=slots[min(p.material_index,len(slots)-1)]
            if mm not in mats: mats.append(mm)
            MI.append(mats.index(mm)); UV+=[tuple(ul.data[l].uv) if ul else (0,0) for l in p.loop_indices]
        e.to_mesh_clear()
    me.from_pydata(V,[],F); u=me.uv_layers.new(name='uv'); u.data.foreach_set('uv',[c for x in UV for c in x])
    for m in mats: me.materials.append(m)
    me.polygons.foreach_set('material_index',MI); me.polygons.foreach_set('use_smooth',[True]*len(F)); me.update()
    for o in new: bpy.data.objects.remove(o,do_unlink=True)
    return me
def inst(me,loc,rot=0,scale=1,parent=None):
    o=bpy.data.objects.new('inst',me); return link(o,parent,loc,(0,0,rot),scale)

HERO=dict(
 andijon=dict(robe='robe_andijon.png',hat='doppi_black.png',skin='#e8ad84',belt='#1b7f6b',cuff='#e9d9a8',eye='#4a2a14'),
 qashqa=dict(robe='robe_qashqa.png',hat='doppi_green.png',skin='#d79a6e',belt='#20180f',mustache=True,brow_w=1.35,fat=1.12,eye='#33200f'),
 toshvil=dict(robe='robe_blue.png',hat='doppi_blue.png',skin='#e6ab82',belt='#c98a22',eye='#3b2413'),
 samarqand=dict(robe='robe_green.png',hat='doppi_violet.png',skin='#dfa277',belt='#7b1f5a',mustache=True,eye='#2e3f1c'),
 qoraqal=dict(robe='robe_khorezm.png',hat='fur',skin='#d99d72',belt='#1c1c22',eye='#2a1a0e',brow_w=1.2),
 sirdaryo=dict(robe='robe_orange.png',hat='doppi_red.png',skin='#e5a97f',belt='#145c56',eye='#4a2a14'),
 surxon=dict(robe='robe_purple.png',hat='doppi_black.png',skin='#d5966a',belt='#d08a1e',eye='#33200f',mustache=True),
)
def hero(k,**kw):
    d=dict(HERO[k]); d.update(kw); return Char(k,**d)
KING=dict(robe='robe_king.png',sleeve='#10235c',beard=True,mustache=True,crown=True,belt='#8f1524',hat=None,brow_w=1.5,cuff='#e8a92f')
def king(**kw):
    d=dict(KING); d.update(kw); return Char('king',**d)
def crowd_meshes(pose=None,keys=('sirdaryo','toshvil','samarqand','surxon','qashqa','andijon','qoraqal')):
    out=[]
    for i,k in enumerate(keys):
        def f():
            c=hero(k,lite=True); (pose or (lambda c,i:c.pose()))(c,i)
        out.append(bake(f))
    return out

def column(x,y,h=5,r=0.32,parent=None,col='#2a2f66'):
    g=mat('gold','#e8a92f',rough=0.25,metal=1); m=mat('col'+col,col,rough=0.35,coat=0.4)
    lathe(rprof([(r*1.5,0),(r*1.5,0.18),(r*1.15,0.3),(r,0.5),(r*0.92,h*0.6),(r*0.85,h-0.5),(r*1.2,h-0.25),(r*1.5,h)],4),m,parent,(x,y,0),seg=32)
    for z in(0.42,h-0.42): lathe([(r*1.02,z-0.05),(r*1.18,z-0.03),(r*1.18,z+0.03),(r*1.02,z+0.05)],g,parent,(x,y,0),seg=32)
def niche_mat(glow,emit):
    fn=f"niche_{glow.strip('#')}.png"; p=os.path.join(TEX,fn)
    if not os.path.exists(p):
        c=[int(glow[i:i+2],16) for i in(1,3,5)]; H=512;W=256; yy,xx=np.mgrid[0:H,0:W]; v=1-yy/H; r=np.hypot((xx/W-.5)*1.5,(v-0.28)*1.5); g=np.clip(1.05-r*1.15,0.10,1)**1.5
        a=np.stack([g*k for k in c],-1).astype('uint8'); Image.fromarray(a).save(p)
    return mat('niche'+glow,'#000000',rough=0.9,emit=emit,tex=fn,emit_tex=True)
def arch_wall(y=4,w=11,h=8,parent=None,tex='girih_dark.png',n=3,glow='#ff9a3a',emit=1.2):
    plane(w,h,tmat('wall'+tex,tex,(w/2.2,h/2.2),rough=0.5),parent,(0,y,h/2))
    g=mat('gold','#e8a92f',rough=0.25,metal=1); ins=niche_mat(glow,emit)
    sp=w/n
    for i in range(n):
        x=(i-(n-1)/2)*sp; aw=sp*0.27; ah=2.6
        pts=[(x-aw,y-0.06,0.0),(x-aw,y-0.06,ah),(x-aw*0.72,y-0.06,ah+0.55),(x,y-0.06,ah+1.15),(x+aw*0.72,y-0.06,ah+0.55),(x+aw,y-0.06,ah),(x+aw,y-0.06,0)]
        cu=tube(pts,0.075,g,parent)
        V=[(x-aw,y-0.03,0),(x+aw,y-0.03,0),(x+aw,y-0.03,ah),(x+aw*0.72,y-0.03,ah+0.55),(x,y-0.03,ah+1.12),(x-aw*0.72,y-0.03,ah+0.55),(x-aw,y-0.03,ah)]
        mesh_obj('niche',V,[tuple(range(7))],ins,parent,smooth=False,uvs=[((v[0]-x)/(2*aw)+.5,v[2]/(ah+1.12)) for v in V])
def lantern(x,y,z,parent=None,s=1.0,power=0):
    g=mat('gold','#e8a92f',rough=0.25,metal=1); gl=mat('lglow','#ffb24a',emit=9)
    e=empty('lan',parent,(x,y,z),scale=s)
    lathe(rprof([(0.0,-0.30),(0.07,-0.24),(0.16,-0.05),(0.15,0.10),(0.06,0.22),(0,0.26)],4),gl,e,seg=8,smooth=False,scale=(0.85,)*3)
    for k in range(8):
        a=k*math.pi/4; tube([(0,0,-0.31),(0.075*math.sin(a),0.075*math.cos(a),-0.24),(0.165*math.sin(a),0.165*math.cos(a),-0.05),(0.155*math.sin(a),0.155*math.cos(a),0.10),(0.06*math.sin(a),0.06*math.cos(a),0.23)],0.012,g,e,res=2)
    tube([(0,0,0.24),(0,0,4)],0.008,g,e,res=1); sphere(0.03,g,e,(0,0,-0.33),seg=10)
    if power: point((x,y,z),power,'#ffb24a',0.15,parent)
    return e
def throne(parent=None,loc=(0,0,0)):
    e=empty('throne',parent,loc); g=mat('gold','#e8a92f',rough=0.25,metal=1); v=mat('velvetR','#8c1026',rough=0.8,sheen=0.8); st=mat('step','#231a4a',rough=0.3,coat=0.4)
    for i,(w,d,z) in enumerate(((3.4,2.6,0.0),(2.6,2.1,0.16),(1.9,1.6,0.32))):
        box(w,d,0.16,st,e,(0,-0.1,z+0.08),bevel=0.02); box(w+0.02,0.03,0.05,g,e,(0,-0.1-d/2,z+0.13),bevel=0.01)
    b=empty('tb',e,(0,0,0.48))
    box(1.15,0.95,0.12,g,b,(0,0.0,0.30),bevel=0.04); box(1.0,0.85,0.14,v,b,(0,-0.03,0.41),bevel=0.06)
    # back
    pts=[(-0.55,0.42,0.3),(-0.60,0.44,1.2),(-0.52,0.45,1.85),(-0.25,0.46,2.05),(0,0.46,2.4),(0.25,0.46,2.05),(0.52,0.45,1.85),(0.60,0.44,1.2),(0.55,0.42,0.3)]
    tube(pts,0.075,g,b); V=[(p[0]*0.97,p[1],p[2]*0.985+0.0) for p in pts]; mesh_obj('tbk',V,[tuple(range(9))],v,b,smooth=False)
    V2=[(p[0]*0.99,p[1]+0.09,p[2]) for p in pts]; mesh_obj('tbk2',V2,[tuple(range(9))],g,b,smooth=False)
    for q in(-1,1):
        tube([(q*0.56,0.40,0.78),(q*0.60,0.0,0.80),(q*0.60,-0.40,0.76)],0.062,g,b); sphere(0.095,g,b,(q*0.60,-0.44,0.76)); tube([(q*0.58,-0.40,0.74),(q*0.56,-0.42,0.5),(q*0.56,-0.42,0.0)],0.055,g,b)
        sphere(0.085,g,b,(q*0.52,0.45,1.95)); sphere(0.05,mat('gemb','#1c58d8',rough=0.05,coat=1,emit=0.2),b,(q*0.52,0.40,1.95))
    sphere(0.12,g,b,(0,0.46,2.46)); sphere(0.085,mat('gemr','#d11d3a',rough=0.05,coat=1),b,(0,0.36,2.12),scale=(1,.6,1.3))
    return e
SEAT=(0,-0.05,0.80)   # char root offset on throne (robe hides legs)
def palace(back=4.0,red=False,cols=True):
    floor('#14122c' if not red else '#240a10',rough=0.18)
    arch_wall(back,tex='girih_red.png' if red else 'girih_dark.png',glow='#ff3a22' if red else '#ff9a3a',emit=0.9 if red else 0.75)
    if cols:
        for x in(-2.4,2.4): column(x,back-0.9,6)
        for x in(-3.6,3.6): column(x,back-2.6,6)
    plane(1.7,9,mat('carpet',tex='carpet.png',rough=0.9,sheen=0.3),loc=(0,-1.6,0.012),rot=(-math.pi/2,0,0))
def card(name='AS',back='back_red.png',parent=None,loc=(0,0,0),rot=(0,0,0),h=0.36,glow=0):
    """card object facing -Y, upright"""
    w=h*0.688; e=empty('card',parent,loc,rot)
    fm=mat('cf_'+name+str(glow),tex='cards/'+name+'.png',rough=0.35,coat=0.3,emit=glow,emit_tex=glow>0) ; bm_=mat('cb_'+back,tex=back,rough=0.35,coat=0.3)
    ed=mat('cedge','#e9e2d0',rough=0.6)
    n=5; r=h*0.045
    def rr(y):
        P=[]
        for cx,cz,a0 in((w/2-r,-h/2+r,-math.pi/2),(w/2-r,h/2-r,0),(-w/2+r,h/2-r,math.pi/2),(-w/2+r,-h/2+r,math.pi)):
            for i in range(n+1):
                a=a0+math.pi/2*i/n; P.append((cx+r*math.cos(a),y,cz+r*math.sin(a)))
        return P
    t=0.004; A=rr(-t); B=rr(t); N=len(A); uv=lambda P,f:[((p[0]/w+.5) if f else (.5-p[0]/w),p[2]/h+.5) for p in P]
    mesh_obj('cf',A,[tuple(range(N))],fm,e,smooth=False,uvs=uv(A,1)); mesh_obj('cb',B,[tuple(reversed(range(N)))],bm_,e,smooth=False,uvs=uv(B,0))
    mesh_obj('ce',A+B,[(i,(i+1)%N,N+(i+1)%N,N+i) for i in range(N)][:0]+[(i,N+i,N+(i+1)%N,(i+1)%N) for i in range(N)],ed,e,smooth=False)
    return e
def fan(names,parent,loc=(0,0,0),rot=(0,0,0),h=0.30,spread=0.30,back=False):
    e=empty('fan',parent,loc,rot); n=len(names)
    for i,nm in enumerate(names):
        a=(i-(n-1)/2)*spread; piv=empty('p',e,(0,0,0),(0,a,0)); card(nm,parent=piv,loc=(0,0.006*i*(-1),h*0.62),h=h)
    return e
def phone(parent=None,loc=(0,0,0),rot=(0,0,0),h=2.2,emit=1.0):
    e=empty('phone',parent,loc,rot); w=h*0.49
    box(w,h*0.045,h,mat('phb','#17181f',rough=0.2,metal=0.8),e,bevel=h*0.05,seg=6) if False else None
    # rounded slab
    n=10; r=h*0.065
    def rr(y,k=1.0,inset=0):
        W=w/2-inset; Hh=h/2-inset; R=max(0.001,r-inset); P=[]
        for sx,sz,a0 in((1,-1,-math.pi/2),(1,1,0),(-1,1,math.pi/2),(-1,-1,math.pi)):
            for i in range(n+1):
                a=a0+math.pi/2*i/n; P.append((sx*(W-R)+R*math.cos(a),y,sz*(Hh-R)+R*math.sin(a)))
        return P
    d=h*0.022; rings=[rr(-d,inset=h*0.006),rr(-d*0.6),rr(d*0.6),rr(d,inset=h*0.006)]; V=sum(rings,[]); N=len(rings[0]); F=[]
    for k in range(3):
        for i in range(N): a=k*N+i;b=k*N+(i+1)%N; F.append((a,a+N,b+N,b))
    F.append(tuple(range(N))); F.append(tuple(reversed(range(3*N,4*N))))
    mesh_obj('phb',V,F,mat('phb','#23252f',rough=0.2,metal=0.9),e,smooth=False)
    S=rr(-d-0.002*h,inset=h*0.018); W=w-2*h*0.018; Hh=h-2*h*0.018
    sm=bpy.data.materials.new('screen'); sm.use_nodes=True; nt=sm.node_tree; b=nt.nodes.get('Principled BSDF'); t=nt.nodes.new('ShaderNodeTexImage')
    b.inputs['Base Color'].default_value=(0,0,0,1); b.inputs['Roughness'].default_value=0.1; b.inputs['Coat Weight'].default_value=0.0; b.inputs['Specular IOR Level'].default_value=0.2
    nt.links.new(t.outputs['Color'],b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value=emit
    so=mesh_obj('scr',S,[tuple(range(N))],sm,e,smooth=False,uvs=[(p[0]/W+.5,p[2]/Hh+.5) for p in S])
    e['w']=W; e['h']=Hh
    return e,t
def stage_lights(key=260,rim=260,fill=110,tgt=(0,0,1.2),warm='#ffd9a8',cool='#5f8dff',rimc='#ffb347'):
    x,y,z=tgt
    return [area((x-2.5,y-3.5,z+2.6),tgt,key,1.8,warm),area((x+2.8,y-1.8,z+1.0),tgt,fill,1.4,cool),area((x+1.6,y+2.5,z+2.0),tgt,rim,1.0,rimc),area((x-2,y+2.4,z+0.9),tgt,rim*0.6,1,cool)]

# ---------------- render driver
def render_shot(out,setup,dur,fps=24,w=720,h=1280,spp=4,only=None,skip=True):
    """setup()-> dict(update=f(t), bg?)"""
    import time
    os.makedirs(out,exist_ok=True); n=int(round(dur*fps))
    todo=[i for i in (range(n) if only is None else only) if not(skip and only is None and os.path.exists(f'{out}/{i:04d}.jpg'))]
    if not todo: return
    sc=reset(w,h,spp,fps); c=sc.cycles; c.denoising_quality='FAST' if only is None else 'FAST'
    c.max_bounces=3; c.diffuse_bounces=1; c.glossy_bounces=2; c.denoising_prefilter='FAST'; c.use_light_tree=False
    up=setup(sc)
    t0=time.time()
    if os.environ.get('REV'): todo=todo[::-1]
    for i in todo:
        if only is None and os.path.exists(f'{out}/{i:04d}.jpg'): continue
        up(i/fps); tmp=f'{out}/_{i:04d}.jpg'; sc.render.filepath=tmp; bpy.ops.render.render(write_still=True); os.replace(tmp,f'{out}/{i:04d}.jpg')
    print('SHOT',out,len(todo),round((time.time()-t0)/len(todo),2),'s/f',flush=True)
