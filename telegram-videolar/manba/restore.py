"""loyihani /home/user/kx ga yoyadi va chizilgan sahnalarni kadrlarga ajratadi: python3 restore.py"""
import os,glob,subprocess,shutil
D=os.path.dirname(os.path.abspath(__file__)); B='/home/user/kx'; os.makedirs(B,exist_ok=True)
for f in glob.glob(D+'/*.*'): shutil.copy2(f,B)
shutil.copytree(D+'/tex',B+'/tex',dirs_exist_ok=True)
for m in glob.glob(D+'/kadrlar/*.mp4'):
    v,s=os.path.basename(m)[:-4].split('_',1); d=f'{B}/out/{v}/{s}'; os.makedirs(d,exist_ok=True); subprocess.run(['ffmpeg','-y','-v','error','-i',m,'-start_number','0','-q:v','1','-pix_fmt','yuvj444p',d+'/%04d.jpg'],check=True)
if not os.path.exists(B+'/out/s7/D') and os.path.exists(B+'/out/s2/D'): os.makedirs(B+'/out/s7',exist_ok=True); os.symlink('../s2/D',B+'/out/s7/D')
# shriftlar bo'lmasa, umumiy papkadan
F='/usr/share/fonts/opentype/inter'; os.makedirs(F,exist_ok=True)
for f in glob.glob(D+'/shrift/*.otf'):
    if not os.path.exists(F+'/'+os.path.basename(f)): shutil.copy(f,F)
