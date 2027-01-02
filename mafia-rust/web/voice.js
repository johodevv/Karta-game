'use strict';
function decodeMuLaw(value){value=(~value)&255;let sample=((value&15)<<3)+132;sample<<=(value&112)>>4;return (value&128?132-sample:sample-132)/32768;}
const Voice=(()=>{
  let connection=null,context=null,stream=null,source=null,filter=null,encoder=null,room=null,policy=null,muted=true,reconnectTimer=null,attempt=0,closing=false,generation=0,requesting=false;
  const clocks=new Map(),playing=new Set();
  function status(message){const node=document.getElementById('voice-status');if(node)node.textContent=message;}
  function controls(){const button=document.getElementById('voice-mic');if(button){button.disabled=!policy?.can_publish||requesting;button.textContent=stream?I18n.t("Mikrofonni o‘chirish"):I18n.t("Mikrofonni yoqish");}const listen=document.getElementById('voice-listen');if(listen)listen.textContent=muted?I18n.t("Ovozni tinglash"):I18n.t("Tinglashni o‘chirish");}
  function clearPlayback(){for(const node of playing){try{node.stop();}catch{}}playing.clear();clocks.clear();}
  function microphoneOff(){encoder?.port.postMessage({enabled:false});stream?.getTracks().forEach(track=>track.stop());stream=null;source?.disconnect();filter?.disconnect();encoder?.disconnect();source=null;filter=null;encoder=null;controls();}
  function stop(){closing=true;generation++;clearTimeout(reconnectTimer);reconnectTimer=null;microphoneOff();connection?.close();connection=null;room=null;policy=null;clearPlayback();if(context){void context.close().catch(()=>{});context=null;}muted=true;}
  async function toggleMicrophone(){
    if(stream){microphoneOff();return;}
    if(!policy?.can_publish||!context||!connection||connection.readyState!==WebSocket.OPEN)return;
    if(!navigator.mediaDevices?.getUserMedia||!context.audioWorklet)throw new Error(I18n.t("Mikrofon uchun HTTPS va yangilangan brauzer kerak."));
    const current=generation,activeContext=context;
    await activeContext.resume();
    const acquired=await navigator.mediaDevices.getUserMedia({audio:{channelCount:1,echoCancellation:true,noiseSuppression:true,autoGainControl:true},video:false});
    if(current!==generation||!policy?.can_publish||context!==activeContext){acquired.getTracks().forEach(t=>t.stop());return;}
    try{
      await activeContext.audioWorklet.addModule('/voice-worklet.js');
      if(current!==generation||!policy?.can_publish||context!==activeContext){acquired.getTracks().forEach(t=>t.stop());return;}
      stream=acquired;source=activeContext.createMediaStreamSource(stream);filter=activeContext.createBiquadFilter();filter.type='lowpass';filter.frequency.value=Math.min(7000,activeContext.sampleRate*0.45);
      encoder=new AudioWorkletNode(activeContext,'mafia-speech-encoder');
      encoder.port.onmessage=e=>{if(stream&&policy?.can_publish&&connection?.readyState===WebSocket.OPEN&&connection.bufferedAmount<6400)connection.send(e.data);};
      encoder.onprocessorerror=()=>{microphoneOff();status(I18n.t("Mikrofon to‘xtadi. Qayta yoqib ko‘ring."));};
      source.connect(filter).connect(encoder).connect(activeContext.destination);encoder.port.postMessage({enabled:true});
      acquired.getTracks().forEach(track=>{track.onended=()=>microphoneOff();});controls();
    }catch(error){acquired.getTracks().forEach(t=>t.stop());microphoneOff();throw error;}
  }
  async function microphone(){if(requesting)return;requesting=true;controls();try{await toggleMicrophone();}finally{requesting=false;controls();}}
  function playback(buffer){
    if(muted||!policy?.can_listen||!context||context.state!=='running'||buffer.byteLength!==1608)return;
    const speaker=new DataView(buffer).getBigInt64(0,false).toString(),samples=new Uint8Array(buffer,8);
    const audio=context.createBuffer(1,1600,16000),channel=audio.getChannelData(0);for(let i=0;i<1600;i++)channel[i]=decodeMuLaw(samples[i]);
    let start=Math.max(context.currentTime+0.04,clocks.get(speaker)||0);if(start>context.currentTime+0.4)start=context.currentTime+0.04;
    const node=context.createBufferSource();node.buffer=audio;node.connect(context.destination);playing.add(node);node.onended=()=>{playing.delete(node);node.disconnect();};node.start(start);clocks.set(speaker,start+0.1);
    const player=S.room?.players?.find(p=>String(p.id)===speaker);status((player?.name||I18n.t("O‘yinchi"))+' gapirmoqda');
  }
  function connect(){
    if(closing||!room||!accessToken||S.room?.code!==room)return;
    const socket=new WebSocket(`${location.protocol==='https:'?'wss:':'ws:'}//${location.host}/api/v1/rooms/${encodeURIComponent(room)}/voice`);connection=socket;socket.binaryType='arraybuffer';
    socket.onopen=()=>{if(socket!==connection)return;socket.send(JSON.stringify({token:accessToken}));status(I18n.t("Xona ruxsati tekshirilmoqda…"));};
    socket.onmessage=e=>{
      if(socket!==connection)return;
      if(e.data instanceof ArrayBuffer){playback(e.data);return;}
      let message;try{message=JSON.parse(e.data);}catch{return;}
      if(message.type==='error'){status(message.message);closing=true;return;}
      if(message.type==='policy'){
        if(policy?.phase!==message.phase||policy?.channel!==message.channel)clearPlayback();policy=message;attempt=0;
        if(!policy.can_publish)microphoneOff();if(!policy.can_listen)clearPlayback();
        status(policy.channel==='mafia'?I18n.t("Mafia uchun maxfiy tungi suhbat"):policy.can_listen?I18n.t("Ulandi. Mikrofonni ixtiyoriy yoqing."):policy.muted?I18n.t("Administrator mikrofoningizni cheklagan."):I18n.t("Bu bosqichda ovozli suhbat yopiq."));controls();
      }
    };
    socket.onclose=()=>{if(socket!==connection)return;policy=null;microphoneOff();clearPlayback();controls();if(!closing&&S.room?.code===room&&!document.hidden&&attempt<5){attempt++;status(I18n.t("Ulanish uzildi. Qayta ulanmoqda…"));reconnectTimer=setTimeout(connect,Math.min(1000*2**attempt,10000));}else status(I18n.t("Ovozli ulanish yopildi. Qayta ulanish uchun oynani qayta oching."));};
    socket.onerror=()=>status(I18n.t("Ovoz serveriga ulanib bo‘lmadi."));
  }
  function open(){
    stop();if(!S.room||['finished','cancelled'].includes(S.room.phase)){toast(I18n.t("Avval faol o‘yin xonasiga kiring."));return;}
    const Audio=window.AudioContext||window.webkitAudioContext;if(!Audio){toast(I18n.t("Brauzeringiz ovozli suhbatni qo‘llamaydi."));return;}
    context=new Audio();void context.resume().catch(()=>{});room=S.room.code;closing=false;attempt=0;
    openModal(I18n.t("Ovozli suhbat"),`<p class="muted">Faqat shu xona ishtirokchilari. Mikrofon boshida o‘chiq; ovoz yozib saqlanmaydi.</p><p id="voice-status" role="status">${h(I18n.t("Ulanmoqda…"))}</p><button id="voice-listen" data-voice="listen" class="full spaced">${h(I18n.t("Ovozni tinglash"))}</button><button id="voice-mic" data-voice="microphone" class="gold full spaced" disabled>${h(I18n.t("Mikrofonni yoqish"))}</button><p class="tiny muted">${h(I18n.t("Mafia: tunda faqat Mafia a’zolari, kunduzi tirik o‘yinchilar. Oynani yopish mikrofonni va ulanishni to‘xtatadi."))}</p>`);connect();
  }
  document.addEventListener('click',async event=>{const button=event.target.closest('[data-voice]');if(!button)return;try{if(button.dataset.voice==='microphone')await microphone();if(button.dataset.voice==='listen'){if(context)await context.resume();muted=!muted;if(muted)clearPlayback();controls();}}catch(error){status(error.name==='NotAllowedError'?I18n.t("Mikrofonga ruxsat berilmadi. Tinglashdan foydalanishingiz mumkin."):error.message);}});
  document.addEventListener('visibilitychange',()=>{if(document.hidden)stop();});window.addEventListener('pagehide',stop);
  return {open,stop,get active(){return room!==null;}};
})();
