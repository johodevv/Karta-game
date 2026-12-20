from pathlib import Path
p=Path('outputs/KartaXona-dizayn/app.js')
s=p.read_text(encoding='utf8')
s=s.replace("""<div class="art-ring"></div>'+card('K','S')+card('A','S')+card('A','H')+'""","""'+card('K','S')+card('A','S')+card('A','H')+'<div class="art-ring"></div>""")
p.write_text(s,encoding='utf8')
p=Path('work/dizayn-qa/capture_design.py')
s=p.read_text(encoding='utf8')
s=s.replace('page.screenshot(', 'page.wait_for_timeout(300)\n    page.screenshot(')
p.write_text(s,encoding='utf8')
