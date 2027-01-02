'use strict';
const Chat=(()=>{
  let room=null,timer=null,generation=0,pending=null,sending=false;
  function stop(){generation++;clearInterval(timer);timer=null;room=null;pending=null;sending=false;}
  async function load(){
    if(!room||document.hidden)return;const current=generation;
    try{
      const data=await api('/rooms/'+encodeURIComponent(room)+'/chat');if(current!==generation)return;
      const list=document.getElementById('room-chat-messages');if(!list)return;
      const atBottom=list.scrollTop+list.clientHeight>=list.scrollHeight-30;
      const content=data.messages.map(m=>`<article class="list-entry"><div><strong>${h(m.name)}</strong> <small class="muted">${m.channel===2?'Mafia · ':''}#${h(m.id)}</small><p style="white-space:pre-wrap;overflow-wrap:anywhere">${h(m.body)}</p></div></article>`).join('')||empty('Hozircha xabar yo‘q.');
      if(list.innerHTML!==content){list.innerHTML=content;if(atBottom)list.scrollTop=list.scrollHeight;}
      const input=document.getElementById('room-chat-body');if(input){input.disabled=!data.can_send;input.maxLength=data.max_length;}
      const submit=document.getElementById('room-chat-send');if(submit)submit.disabled=!data.can_send||sending;
      const note=document.getElementById('room-chat-note');if(note)note.textContent=data.muted?I18n.t("Administrator yozishingizni cheklagan."):!data.enabled?I18n.t("Matnli suhbat vaqtincha o‘chirilgan."):data.channel==='mafia'?I18n.t("Tungi maxfiy Mafia suhbati."):data.can_send?I18n.t("Shu xonadagi tirik o‘yinchilar suhbati."):I18n.t("Bu bosqichda xabar yuborib bo‘lmaydi.");
    }catch(error){if(current===generation)toast(error.message);}
  }
  function open(){stop();if(!S.room)return;room=S.room.code;openModal(I18n.t("Matnli suhbat"),`<p id="room-chat-note" class="muted">${h(I18n.t("Yuklanmoqda…"))}</p><div id="room-chat-messages" style="max-height:45vh;overflow:auto"></div><form id="room-chat-form"><label>${h(I18n.t("Xabar"))}<textarea id="room-chat-body" name="body" maxlength="500" rows="3" required disabled></textarea></label><button id="room-chat-send" class="gold full spaced" disabled>${h(I18n.t("Yuborish"))}</button></form>`);void load();timer=setInterval(load,2500);}
  document.addEventListener('submit',async event=>{
    if(event.target.id!=='room-chat-form')return;event.preventDefault();if(sending||!room)return;
    const input=document.getElementById('room-chat-body'),body=input.value.trim(),current=generation;if(!body)return;
    if(!pending||pending.body!==body)pending={body,key:crypto.randomUUID()};sending=true;
    try{await api('/rooms/'+encodeURIComponent(room)+'/chat',{method:'POST',body:{body},headers:{'Idempotency-Key':pending.key}});if(current!==generation)return;input.value='';pending=null;await load();}catch(error){toast(error.message);}finally{if(current===generation){sending=false;await load();}}
  });
  return {open,stop,get active(){return room!==null;}};
})();
