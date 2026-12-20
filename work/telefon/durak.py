import subprocess as sp,sys,io,time,re,struct
from pathlib import Path
from PIL import Image
base=Path(__file__).parent
adb=[r'C:\Users\johodev\Desktop\trading indikator\.tools\android-sdk\platform-tools\adb.exe','-s','RF8Y40WAQ4X']
def run(*args):
    return sp.check_output(adb+list(args),timeout=15)
def check():
    return any('com.rstgames.durak/' in s and 'mCurrentFocus=' in s for s in run('shell','dumpsys window | grep mCurrentFocus').decode(errors='replace').splitlines())
for step in sys.argv[1:]:
    tag,_,cmd=step.partition(':')
    if not check():
        print('outside',run('shell','dumpsys','window').decode(errors='replace').split('mCurrentFocus=')[-1][:110]);break
    if cmd:
        ops=[]
        for part in cmd.split(';'):
            if part.startswith('w'):ops.append('sleep '+part[1:])
            elif part=='b':ops.append('input keyevent 4')
            else:
                nums=[int(float(v)*3) for v in part.split(',')]
                ops.append('input '+('tap ' if len(nums)==2 else 'swipe ')+' '.join(map(str,nums))+(' 360' if len(nums)>2 else ''))
        run('shell','; '.join(ops))
        time.sleep(.55)
        if not check():
            print('outside',run('shell','dumpsys','window').decode(errors='replace').split('mCurrentFocus=')[-1][:110]);break
    data=run('exec-out','screencap')
    width,height=struct.unpack('<II',data[:8]); im=Image.frombytes('RGBA',(width,height),data[-width*height*4:]).convert('RGB')
    im.resize((im.width//3,im.height//3),Image.Resampling.LANCZOS).save(base/(tag+'.png'))
    print(tag,flush=True)



