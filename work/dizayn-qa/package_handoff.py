from pathlib import Path
import shutil,json,hashlib,html

source=Path.cwd().resolve()
target=Path(r'C:\Users\johodev\Desktop\kartaxona').resolve()
assert source.name=='te'
assert target==Path(r'C:\Users\johodev\Desktop\kartaxona').resolve()
assert target.is_dir()
assert not any(target.iterdir()),'Target is no longer empty. Preserve its contents before changing the copy layout.'

# Preserve all current files and their relative paths. No deletion or move is used.
for folder in ['outputs','work']:
    shutil.copytree(source/folder,target/folder,dirs_exist_ok=False,copy_function=shutil.copy2)
for name in ['SUHBAT-VA-QARORLAR.md','LOYIHA-QOLLANMA.md']:
    shutil.copy2(source/'outputs'/name,target/name)

attachments=[
    Path(r'C:\Users\johodev\AppData\Local\Temp\codex-clipboard-fd6f48db-f3f8-4900-ab74-0f5e88ab8915.png'),
    Path(r'C:\Users\johodev\AppData\Local\Temp\codex-clipboard-7645fe5a-f0fe-4cf5-bceb-c2682675ef98.png'),
]
dest=target/'work'/'foydalanuvchi-rasmlari'
dest.mkdir()
attachment_status=[]
for item in attachments:
    exists=item.is_file()
    if exists:shutil.copy2(item,dest/item.name)
    attachment_status.append({'file':item.name,'copied':exists})

style='''*{box-sizing:border-box}body{margin:0;background:#20170f;color:#f3e4c5;font:15px/1.6 "Segoe UI",Arial,sans-serif;padding:30px;max-width:1500px;margin:auto}h1{font:700 32px Georgia,serif}h2{font-size:19px}a{color:#f2cb7a}p{max-width:1000px;color:#d1bfa0}.links{display:flex;gap:12px;flex-wrap:wrap}.links a{display:block;padding:12px 18px;border:1px solid #a88148;border-radius:9px;text-decoration:none;background:#312417}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:20px}.grid figure{margin:0;padding:10px;border:1px solid #715537;border-radius:9px;background:#120e09}.grid img{width:100%;height:220px;object-fit:contain;background:#0b0906}.grid figcaption{font-size:12px;color:#cbb593;padding-top:8px}input{font:inherit;width:min(500px,100%);padding:12px;background:#120f0b;color:#f3e4c5;border:1px solid #a88148;border-radius:8px;margin:15px 0 22px}.section{margin:30px 0}small{color:#b8a287}button{font:inherit}'''
head=lambda title:'<!doctype html><html lang="uz"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>'+title+'</title><style>'+style+'</style></head><body>'
start=head('KartaXona · loyiha to‘plami')+'''<h1>KartaXona</h1><p>Burkozel uslubidagi yotiq karta o‘yini. Bu papkada suhbatdan kelib chiqqan reja, amaldagi prototip, ilovalar tahlili, rasmlar, manbalar va tekshiruvlar jamlangan.</p>
<div class="links"><a href="outputs/KartaXona-dizayn/index.html">Dizaynni ochish</a><a href="outputs/KartaXona-dizayn/koloda.html">36 ta karta</a><a href="SKRINSHOTLAR.html">Ilovalar rasmlari</a><a href="outputs/KartaXona-TZ.md">To‘liq TZ</a><a href="SUHBAT-VA-QARORLAR.md">Suhbat va qarorlar</a><a href="LOYIHA-QOLLANMA.md">Papka qo‘llanmasi</a></div>
<section class="section"><h2>Amaldagi ko‘rinishlar</h2><div class="grid">'''
for name,label in [('desktop.png','Bosh menyu'),('oyin-stoli.png','Yotiq o‘yin stoli'),('onlayn.png','Onlayn zal')]:
    href='outputs/KartaXona-dizayn/'+name
    start+='<figure><a href="'+href+'"><img src="'+href+'" alt="'+label+'"></a><figcaption>'+label+'</figcaption></figure>'
start+='''</div></section><section class="section"><h2>Hozirgi holat</h2><p>Frontend dizayn va o‘quv ssenariysi ishlaydi. Haqiqiy Telegram bot, jonli multiplayer, Rust serveri, baza va to‘lovlar hali ulanmagan. Eski minimalistik dizayn tarix uchun saqlangan, amaldagi tanlov Burkozel uslubidir.</p><p>Qoidalar, bonuslar, texnik arxitektura, bepul hosting, UptimeRobot, til tanlash va keyingi bosqichlar TZ hamda suhbat hujjatida. Suratlarni ochish uchun internet kerak emas.</p></section></body></html>'''
(target/'BOSHLASH.html').write_text(start,encoding='utf8')

durak={'dhome','dcreate','d2setup','d2start','dhelp','dhold','dprivate','dready','dturn','dattack','ddrag','ddef','ddone','dtheir','dinvalid','dbeat','dtake','dend','dback','dpassingcreate','dpstart','dpready','dpready2','dpdeal','drules','drules2','dpass3','dpwait','dpgame','dcre2','dmode','dloaded','dloaded2','dloaded3','drestart','drestart2','drestart3','dreturn','dloaded','dnow','dwait','dwait2'}
important={'home':'Burkozel bosh menyusi','start':'Oflayn stol sozlamalari','lobby':'Onlayn zal va reyting','game':'Ikki kishilik stol','fourGame':'To‘rt kishilik yopiq stol','real3':'Uch kishilik stol','premium':'Premium tariflari','premiumBottom':'Premium imtiyozlari','free':'Video uchun bepul tangalar','tasks2':'Kunlik vazifalar','wk':'Haftalik vazifalar','epic':'Muddatsiz vazifalar','create':'Onlayn stol yaratish','dhome':'Durak bosh sahifasi','dcreate':'Durak stol yaratish','dready':'Durak tayyorlik va tarqatish','dinvalid':'Noto‘g‘ri yurish izohi','dbeat':'Kozir bilan yopish','dtake':'Raqib chiqishi va balans'}
gallery=head('Burkozel va Durak · skrinshotlar')+'<a href="BOSHLASH.html">← Loyiha bosh sahifasi</a><h1>Telefon ilovalari skrinshotlari</h1><p>USB orqali olingan asl kuzatuv suratlari. Rasmlar kattalashtirib ochiladi. Ilovalardagi yozuvlar va hisoblar kuzatuv vaqtiga tegishli.</p><input id="search" type="search" placeholder="Burkozel, Durak yoki fayl nomini qidirish" aria-label="Suratlarni qidirish"><div class="grid">'
images=list((target/'work'/'telefon').glob('*.png'))
images.sort(key=lambda f:(0 if f.stem in important else 1,0 if f.stem in durak else 1,f.name))
for f in images:
    category='Durak' if f.stem in durak else 'Burkozel'
    label=important.get(f.stem,f.stem)
    href='work/telefon/'+f.name
    gallery+='<figure data-search="'+html.escape((category+' '+label+' '+f.name).lower(),quote=True)+'"><a href="'+href+'"><img loading="lazy" src="'+href+'" alt="'+html.escape(label,quote=True)+'"></a><figcaption><b>'+category+'</b> · '+html.escape(label)+'<br><small>'+f.name+'</small></figcaption></figure>'
gallery+='</div><script>document.getElementById("search").addEventListener("input",function(){let v=this.value.toLowerCase();document.querySelectorAll("figure").forEach(f=>f.hidden=!f.dataset.search.includes(v));});</script></body></html>'
(target/'SKRINSHOTLAR.html').write_text(gallery,encoding='utf8')

def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda:stream.read(1024*1024),b''):h.update(block)
    return h.hexdigest()
verified=[]
for folder in ['outputs','work']:
    for item in sorted((source/folder).rglob('*')):
        if item.is_file():
            rel=item.relative_to(source)
            copy=target/rel
            sha=digest(item)
            assert copy.is_file() and sha==digest(copy),str(rel)
            verified.append({'path':rel.as_posix(),'bytes':item.stat().st_size,'sha256':sha})
report={'source':str(source),'destination':str(target),'mode':'copy; originals preserved','verifiedFileCount':len(verified),'verifiedBytes':sum(x['bytes'] for x in verified),'phoneScreenshotCount':len(images),'userAttachments':attachment_status,'files':verified}
(target/'NUSXA-TEKSHIRUVI.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf8')
# A short workspace-side receipt is available as a deliverable.
(source/'outputs'/'TOPSHIRISH-NATIJASI.md').write_text('# KartaXona to‘plami tayyor\n\nManzil '+str(target)+'\n\n'+str(len(verified))+' loyiha fayli SHA-256 orqali tekshirildi. '+str(len(images))+' telefon skrinshoti galereyaga kiritildi. Asl nusxalar saqlandi.\n\nBOSHLASH.html — papkaning bosh sahifasi. SUHBAT-VA-QARORLAR.md — batafsil suhbat bayoni. Bu so‘zma-so‘z chat eksporti emas. NUSXA-TEKSHIRUVI.json — fayllar ro‘yxati va nazorat summalari.\n',encoding='utf8')
print(json.dumps({k:v for k,v in report.items() if k!='files'},ensure_ascii=False,indent=2))
