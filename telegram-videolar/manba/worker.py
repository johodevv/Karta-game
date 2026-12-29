import os,sys,time,subprocess,fcntl
B='/home/user/kx'; w=sys.argv[1]; wait=sys.argv[2] if len(sys.argv)>2 else None
if wait:
    while subprocess.run(['pgrep','-f',wait],capture_output=True).stdout.strip(): time.sleep(3)
Q=[l.strip() for l in open(f'{B}/queue.txt') if l.strip()]
os.makedirs(f'{B}/claims',exist_ok=True)
while True:
    Q=[l.strip() for l in open(f'{B}/queue.txt') if l.strip()]; got=None
    for q in Q:
        c=f"{B}/claims/{q.replace(':','_')}"
        try: os.close(os.open(c,os.O_CREAT|os.O_EXCL)); got=q; break
        except FileExistsError: continue
    if not got: break
    v,s=got.split(':'); r=subprocess.run(['python3',f'{B}/{v}.py',s],capture_output=True,text=True); o=[l for l in (r.stdout+r.stderr).splitlines() if 'SHOT' in l or 'Error' in l or 'File' in l and 'CUEW' not in l]; open(f'{B}/worker.log','a').write(f"{time.strftime('%H:%M:%S')} w{w} {got} rc={r.returncode} {' | '.join(o[-3:])}\n")
