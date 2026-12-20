from pathlib import Path
p=Path('outputs/KartaXona-dizayn/app.js')
s=p.read_text(encoding='utf8')
s=s.replace("let focusReturn=null, modalName=null, toastTimer, dragIndex=null;","let focusReturn=null, modalName=null, toastTimer, dragIndex=null, languageReturn=null;")
s=s.replace("function modal(name,content){if(!modalName)","function modal(name,content){$('#app').inert=true;document.body.style.overflow='hidden';if(!modalName)")
s=s.replace("function closeModal(){modalName=null;","function closeModal(){$('#app').inert=false;document.body.style.overflow='';modalName=null;")
s=s.replace("function languageModal(){modal(","function languageModal(){if(modalName==='lobby')languageReturn='lobby';modal(")
s=s.replace("+actionButton('share',t('share'),'primary','share')", """+'<div class="center">'+actionButton('language',t('language'),'textbtn','globe')+'</div>'+actionButton('share',t('share'),'primary','share')""")
s=s.replace("save();render();languageModal();toast(t('languageChanged'));break;","save();render();if(languageReturn==='lobby'){languageReturn=null;lobby();}else{closeModal();}toast(t('languageChanged'));break;")
s=s.replace("function result(){if(!state.goal)","function result(){const bonus=state.goal?0:200;if(!state.goal)")
s=s.replace("<b>+200 ♠</b><small>'+t('reward')", "<b>+'+bonus+' ♠</b><small>'+t('reward')")
# Use the new language for the skip link too.
s=s.replace("document.documentElement.lang=state.lang;","document.documentElement.lang=state.lang;$('.skip').textContent=t('backHome');")
# A keyboard escape from language selection should return to the pending invitation.
s=s.replace("function closeModal(){$('#app').inert=false;", "function closeModal(){if(modalName==='language'&&languageReturn==='lobby'){languageReturn=null;lobby();return;}$('#app').inert=false;")
p.write_text(s,encoding='utf8')
