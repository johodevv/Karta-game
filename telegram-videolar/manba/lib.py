import bpy, bmesh, math, os, random
from mathutils import Vector, Matrix, Euler, Quaternion, noise
import numpy as np
TEX=os.path.join(os.path.dirname(os.path.abspath(__file__)),'tex')

def reset(w=720,h=1280,spp=12,fps=24):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc=bpy.context.scene
    sc.render.engine='CYCLES'
    c=sc.cycles
    c.device='CPU'; c.samples=spp; c.use_adaptive_sampling=False
    c.use_denoising=True
    try: c.denoiser='OPENIMAGEDENOISE'
    except Exception as e: print(e)
    c.denoising_input_passes='RGB_ALBEDO_NORMAL'
    try: c.denoising_quality='BALANCED'
    except Exception: pass
    c.max_bounces=4; c.diffuse_bounces=2; c.glossy_bounces=2; c.transmission_bounces=2
    c.transparent_max_bounces=6; c.volume_bounces=0
    c.caustics_reflective=False; c.caustics_refractive=False
    c.sample_clamp_indirect=4; c.sample_clamp_direct=12
    c.seed=7
    c.blur_glossy=1.0
    sc.render.use_persistent_data=True
    sc.render.resolution_x=w; sc.render.resolution_y=h; sc.render.resolution_percentage=100
    sc.render.fps=fps
    sc.render.image_settings.file_format='JPEG'; sc.render.image_settings.quality=95
    sc.view_settings.view_transform='AgX'
    try: sc.view_settings.look='AgX - Medium High Contrast'
    except Exception as e: print('look',e)
    wd=bpy.data.worlds.new('w'); sc.world=wd
    wd.use_nodes=True
    MATS.clear(); IMGS.clear()
    return sc

def world(col,strength=1.0):
    bg=bpy.context.scene.world.node_tree.nodes.get('Background')
    bg.inputs[0].default_value=(*lin(col),1); bg.inputs[1].default_value=strength

def lin(c):
    if isinstance(c,str):
        c=c.lstrip('#'); c=tuple(int(c[i:i+2],16)/255 for i in (0,2,4))
    return tuple((x/12.92 if x<=0.04045 else ((x+0.055)/1.055)**2.4) for x in c)

MATS={}; IMGS={}
def mat(name,col='#ffffff',rough=0.5,metal=0,sss=0,coat=0,sheen=0,emit=0,emit_col=None,tex=None,alpha=1,spec=0.5,bump=0,bump_scale=40,emit_tex=False,interp='Linear'):
    if name in MATS: return MATS[name]
    m=bpy.data.materials.new(name); m.use_nodes=True
    nt=m.node_tree; b=nt.nodes.get('Principled BSDF')
    I=b.inputs
    I['Base Color'].default_value=(*lin(col),1); I['Roughness'].default_value=rough; I['Metallic'].default_value=metal
    I['Specular IOR Level'].default_value=spec
    if sss:
        I['Subsurface Weight'].default_value=sss; I['Subsurface Radius'].default_value=(1,0.35,0.2); I['Subsurface Scale'].default_value=0.06
    if coat: I['Coat Weight'].default_value=coat; I['Coat Roughness'].default_value=0.12
    if sheen: I['Sheen Weight'].default_value=sheen; I['Sheen Roughness'].default_value=0.4
    if emit:
        I['Emission Color'].default_value=(*lin(emit_col or col),1); I['Emission Strength'].default_value=emit
    if tex:
        t=nt.nodes.new('ShaderNodeTexImage'); t.image=img(tex); t.interpolation=interp
        nt.links.new(t.outputs['Color'],I['Base Color'])
        if emit_tex: nt.links.new(t.outputs['Color'],I['Emission Color'])
        if alpha=='tex': nt.links.new(t.outputs['Alpha'],I['Alpha'])
    if alpha!='tex' and alpha<1: I['Alpha'].default_value=alpha
    if bump:
        n=nt.nodes.new('ShaderNodeTexNoise'); n.inputs['Scale'].default_value=bump_scale
        bp=nt.nodes.new('ShaderNodeBump'); bp.inputs['Strength'].default_value=bump; bp.inputs['Distance'].default_value=0.02
        nt.links.new(n.outputs[0],bp.inputs['Height']); nt.links.new(bp.outputs['Normal'],I['Normal'])
    MATS[name]=m
    return m
def img(p):
    if not os.path.isabs(p): p=os.path.join(TEX,p)
    if p not in IMGS: IMGS[p]=bpy.data.images.load(p)
    return IMGS[p]

def link(o,parent=None,loc=None,rot=None,scale=None):
    bpy.context.scene.collection.objects.link(o)
    if parent is not None: o.parent=parent
    if loc is not None: o.location=loc
    if rot is not None: o.rotation_euler=rot
    if scale is not None: o.scale=scale if hasattr(scale,'__len__') else (scale,)*3
    return o
def empty(name='e',parent=None,loc=(0,0,0),rot=(0,0,0),scale=1):
    o=bpy.data.objects.new(name,None); return link(o,parent,loc,rot,scale)
def mesh_obj(name,verts,faces,material=None,parent=None,loc=(0,0,0),rot=(0,0,0),scale=1,smooth=True,uvs=None):
    me=bpy.data.meshes.new(name); me.from_pydata([tuple(v) for v in verts],[],faces)
    if uvs is not None:
        ul=me.uv_layers.new(name='uv')
        for p in me.polygons:
            for li in p.loop_indices: ul.data[li].uv=uvs[me.loops[li].vertex_index] if not callable(uvs) else uvs(me.loops[li].vertex_index,p.index)
    if smooth:
        me.polygons.foreach_set('use_smooth',[True]*len(me.polygons))
    if material: me.materials.append(material)
    me.update()
    o=bpy.data.objects.new(name,me); return link(o,parent,loc,rot,scale)
def dup(o,parent=None,loc=None,rot=None,scale=None):
    n=bpy.data.objects.new(o.name,o.data); return link(n,parent,loc,rot,scale)

_sph={}
def sphere(r=1,material=None,parent=None,loc=(0,0,0),rot=(0,0,0),scale=(1,1,1),seg=32,name='sph'):
    rings=seg//2
    V=[];F=[]
    for i in range(rings+1):
        th=math.pi*i/rings
        for j in range(seg):
            ph=2*math.pi*j/seg
            V.append((r*math.sin(th)*math.cos(ph),r*math.sin(th)*math.sin(ph),r*math.cos(th)))
    for i in range(rings):
        for j in range(seg):
            a=i*seg+j;b=i*seg+(j+1)%seg;c=(i+1)*seg+(j+1)%seg;d=(i+1)*seg+j
            F.append((a,d,c,b))
    o=mesh_obj(name,V,F,material,parent,loc,rot,scale)
    return o
def lathe(profile,material=None,parent=None,loc=(0,0,0),rot=(0,0,0),scale=(1,1,1),seg=48,name='lathe',cap=True,sx=lambda a:1.0,arc=(0,2*math.pi),smooth=True):
    """profile: list (r,z) from bottom to top. UV u around (0 at back, .5 at front -Y), v along length"""
    L=[0]
    for i in range(1,len(profile)): L.append(L[-1]+math.dist(profile[i],profile[i-1]))
    tot=L[-1] or 1
    V=[];F=[];UV=[]
    n=seg+1
    for i,(r,z) in enumerate(profile):
        for j in range(n):
            a=arc[0]+(arc[1]-arc[0])*j/seg
            k=sx(a) if callable(sx) else sx
            V.append((r*k*math.sin(a),r*k*math.cos(a),z)); UV.append((1-j/seg,L[i]/tot))
    for i in range(len(profile)-1):
        for j in range(seg):
            a=i*n+j;b=a+1;c=b+n;d=a+n
            F.append((a,d,c,b))
    o=mesh_obj(name,V,F,material,parent,loc,rot,scale,uvs=UV,smooth=smooth)
    return o
def rprof(pts,n=6):
    """catmull-rom smooth profile"""
    P=[pts[0]]+list(pts)+[pts[-1]]; out=[]
    for i in range(1,len(P)-2):
        p0,p1,p2,p3=[np.array(P[k],float) for k in (i-1,i,i+1,i+2)]
        for s in range(n):
            t=s/n
            out.append(tuple(0.5*((2*p1)+(-p0+p2)*t+(2*p0-5*p1+4*p2-p3)*t*t+(-p0+3*p1-3*p2+p3)*t**3)))
    out.append(tuple(pts[-1])); return [(max(0,r),z) for r,z in out]
def box(sx,sy,sz,material=None,parent=None,loc=(0,0,0),rot=(0,0,0),bevel=0.02,name='box',seg=3,scale=1):
    bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1)
    for v in bm.verts: v.co.x*=sx; v.co.y*=sy; v.co.z*=sz
    if bevel>0: bmesh.ops.bevel(bm,geom=bm.edges[:],offset=bevel,segments=seg,profile=0.5,affect='EDGES')
    me=bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
    me.polygons.foreach_set('use_smooth',[True]*len(me.polygons))
    if material: me.materials.append(material)
    o=bpy.data.objects.new(name,me); link(o,parent,loc,rot,scale)
    if bevel>0:
        m=o.modifiers.new('wn','WEIGHTED_NORMAL')
    return o
def plane(w,h,material=None,parent=None,loc=(0,0,0),rot=(0,0,0),name='plane'):
    """XZ plane facing -Y, uv upright"""
    V=[(-w/2,0,-h/2),(w/2,0,-h/2),(w/2,0,h/2),(-w/2,0,h/2)]
    return mesh_obj(name,V,[(0,1,2,3)],material,parent,loc,rot,smooth=False,uvs=[(0,0),(1,0),(1,1),(0,1)])
def tube(pts,r,material=None,parent=None,name='tube',taper=None,res=6,loc=(0,0,0),rot=(0,0,0),cyclic=False):
    cu=bpy.data.curves.new(name,'CURVE'); cu.dimensions='3D'; cu.bevel_depth=r; cu.bevel_resolution=res; cu.use_fill_caps=True; cu.resolution_u=8
    s=cu.splines.new('BEZIER'); s.bezier_points.add(len(pts)-1); s.use_cyclic_u=cyclic
    for i,p in enumerate(pts):
        b=s.bezier_points[i]; b.co=p; b.handle_left_type=b.handle_right_type='AUTO'
        if taper: b.radius=taper[i]
    if material: cu.materials.append(material)
    o=bpy.data.objects.new(name,cu); return link(o,parent,loc,rot)
def text3d(s,size=1,depth=0.08,material=None,parent=None,loc=(0,0,0),rot=(math.pi/2,0,0),bevel=0.015,font=None,name='txt',align='CENTER'):
    cu=bpy.data.curves.new(name,'FONT'); cu.body=s; cu.size=size; cu.extrude=depth; cu.bevel_depth=bevel; cu.bevel_resolution=2
    cu.align_x=align; cu.align_y='CENTER'
    if font:
        cu.font=bpy.data.fonts.load(font,check_existing=True)
    if material: cu.materials.append(material)
    o=bpy.data.objects.new(name,cu); return link(o,parent,loc,rot)

def area(loc,target,power,size=1,col='#ffffff',parent=None,sizey=None,name='area'):
    l=bpy.data.lights.new(name,'AREA'); l.energy=power; l.size=size; l.color=lin(col)
    if sizey: l.shape='RECTANGLE'; l.size_y=sizey
    o=bpy.data.objects.new(name,l); link(o,parent,loc); aim(o,target); return o
def spot(loc,target,power,angle=40,blend=0.4,col='#ffffff',rad=0.1,parent=None):
    l=bpy.data.lights.new('spot','SPOT'); l.energy=power; l.spot_size=math.radians(angle); l.spot_blend=blend; l.color=lin(col); l.shadow_soft_size=rad
    o=bpy.data.objects.new('spot',l); link(o,parent,loc); aim(o,target); return o
def point(loc,power,col='#ffffff',rad=0.1,parent=None):
    l=bpy.data.lights.new('pt','POINT'); l.energy=power; l.color=lin(col); l.shadow_soft_size=rad
    o=bpy.data.objects.new('pt',l); return link(o,parent,loc)
def aim(o,target):
    d=Vector(target)-Vector(o.location); o.rotation_euler=d.to_track_quat('-Z','Y').to_euler()
def camera(loc=(0,-6,1.2),target=(0,0,1),lens=50,fstop=None,focus=None):
    c=bpy.data.cameras.new('cam'); c.lens=lens; c.sensor_fit='VERTICAL'; c.sensor_height=36
    o=bpy.data.objects.new('cam',c); link(o,None,loc); aim(o,target); bpy.context.scene.camera=o
    if fstop: c.dof.use_dof=True; c.dof.aperture_fstop=fstop; c.dof.focus_distance=focus or (Vector(target)-Vector(loc)).length
    return o
def setcam(o,loc,target,lens=None,roll=0,focus=None):
    o.location=loc; d=Vector(target)-Vector(loc)
    q=d.to_track_quat('-Z','Y'); o.rotation_euler=(q@Quaternion((0,0,1),roll)).to_euler()
    if lens: o.data.lens=lens
    if o.data.dof.use_dof: o.data.dof.focus_distance=focus or d.length

# easing
def clamp(x,a=0,b=1): return max(a,min(b,x))
def ss(a,b,x):
    t=clamp((x-a)/(b-a)) if b!=a else float(x>=a); return t*t*(3-2*t)
def lerp(a,b,t):
    if hasattr(a,'__len__'): return tuple(lerp(x,y,t) for x,y in zip(a,b))
    return a+(b-a)*t
def eout(x,p=3): x=clamp(x); return 1-(1-x)**p
def back(x,s=1.9): x=clamp(x); return 1+(s+1)*(x-1)**3+s*(x-1)**2
def bounce(x):
    x=clamp(x); n=7.5625;d=2.75
    if x<1/d: return n*x*x
    if x<2/d: x-=1.5/d; return n*x*x+.75
    if x<2.5/d: x-=2.25/d; return n*x*x+.9375
    x-=2.625/d; return n*x*x+.984375
def wob(t,f,ph=0): return math.sin(2*math.pi*f*t+ph)
def nz(t,seed=0): return noise.noise(Vector((t,seed*7.3+0.31,seed*1.7)))
def hide(o,h=True):
    o.hide_render=h
def hide_tree(o,h=True):
    o.hide_render=h
    for c in o.children: hide_tree(c,h)
