// Owned localhost fixture only; never reads the real bot token or contacts Telegram.
'use strict';
const assert=require('node:assert/strict');
const crypto=require('node:crypto');
const fs=require('node:fs');
const path=require('node:path');
const origin='http://127.0.0.1:8095';
const base=200_000_000_000_000+Date.now()*10;
function signedIdentity(id){
  const entries=new Map([['auth_date',String(Math.floor(Date.now()/1000))],['query_id','owned-http-smoke'],['user',JSON.stringify({id,is_bot:false,first_name:id===9001001?'Mafia QA 9001001':`HTTP Smoke ${id}`,language_code:'uz'})]]);
  const text=[...entries].sort(([a],[b])=>a.localeCompare(b)).map(([k,v])=>`${k}=${v}`).join('\n');
  const secret=crypto.createHmac('sha256','WebAppData').update('9000001:qa-fixture-only').digest();
  entries.set('hash',crypto.createHmac('sha256',secret).update(text).digest('hex'));
  return new URLSearchParams(entries).toString();
}
async function call(token,route,body,expected=200,key){
  const response=await fetch(origin+'/api/v1'+route,{method:body===undefined?'GET':'POST',headers:{...(token?{Authorization:'Bearer '+token}:{}),...(body!==undefined?{'Content-Type':'application/json'}:{}),...(key?{'Idempotency-Key':key}:{})},body:body===undefined?undefined:JSON.stringify(body),signal:AbortSignal.timeout(15000)});
  const data=await response.json();
  assert.equal(response.status,expected,`${route}: ${JSON.stringify(data)}`);
  return data;
}
async function login(id){return (await call(null,'/auth/telegram',{init_data:signedIdentity(id)})).access_token;}
async function main(){
  const config=await call(null,'/config');assert.equal(config.brand_name,'Mafia QA','Refusing non-fixture service');
  const owner=await login(9001001),human=await login(base),other=await login(base+1);
  let currentRoom=null,previous=null,changed=false,previousRooms=null,roomsChanged=false;
  const admin=mutation=>call(owner,'/admin',{reason:'Owned HTTP smoke verification',mutation},200,crypto.randomUUID());
  try{
    const profile=await call(human,'/me');assert.equal(profile.games_played,0);
    assert.equal((await call(human,'/me')).id,String(base));
    const access=await call(owner,'/admin/features');assert.equal(access.data.length,21);
    await call(human,'/admin/features',undefined,403);
    assert.ok(access.permissions.some(([code])=>code==='payments.refund'));
    await call(owner,'/admin/refunds');
    await call(human,'/admin/refunds',undefined,403);
    if(process.argv.includes('--access-only')){console.log('HTTP access: 21 switches, refund owner access and ordinary denial passed.');return;}
    let room=await call(human,'/rooms',{mode:'mafia',capacity:5,visibility:'private'});currentRoom=room.code;
    await call(other,'/rooms/join',{code:room.code});
    const body={body:'Owned HTTP fixture: persistent room chat.'},key=crypto.randomUUID();
    await call(human,`/rooms/${room.code}/chat`,body,200,key);
    await call(human,`/rooms/${room.code}/chat`,body,200,key);
    const history=await call(other,`/rooms/${room.code}/chat`);
    assert.equal(history.messages.filter(m=>m.body===body.body).length,1);
    await admin({kind:'set_chat_mute',code:room.code,target:base,muted:true});
    assert.equal((await call(human,`/rooms/${room.code}/chat`)).can_send,false);
    await admin({kind:'set_chat_mute',code:room.code,target:base,muted:false});
    await admin({kind:'cancel_room',code:room.code});currentRoom=null;
    previous=(await call(owner,'/admin/bunker')).data;
    const catalog=JSON.parse(fs.readFileSync(path.join(__dirname,'../docs/mafia-reference/bunker_catalog_observed.json'),'utf8'));
    await admin({kind:'set_bunker_settings',settings:{enabled:true,reveal_seconds:10,discussion_seconds:10,vote_seconds:10,revote_seconds:10,catalog}});changed=true;
    room=await call(human,'/rooms',{mode:'bunker',capacity:4,visibility:'private'});currentRoom=room.code;
    const botsKey=crypto.randomUUID();
    room=await call(human,`/rooms/${room.code}/bots`,{count:3},200,botsKey);
    await call(human,`/rooms/${room.code}/bots`,{count:3},200,botsKey);
    assert.equal(room.players.length,4);assert.equal(room.practice,true);assert.equal(room.own_cards.length,9);
    const end=Date.now()+180000;
    let lastAction='';
    while(Date.now()<end){
      room=await call(human,`/rooms/${currentRoom}`);
      if(['finished','cancelled'].includes(room.phase))break;
      let action=null;
      if(room.phase==='reveal'&&room.can_reveal){const card=room.own_cards.find(c=>!c.revealed);if(card)action={action:'reveal',card:card.code};}
      if(room.phase==='discussion')action={action:'start_vote'};
      if(['vote','revote'].includes(room.phase)&&room.actions?.some(a=>a.code==='vote')){
        const target=room.players.find(p=>p.alive!==false&&p.id!==String(base)&&(!room.candidates?.length||room.candidates.includes(p.id)));
        if(target)action={action:'vote',target:Number(target.id)};
      }
      if(action){
        const signature=JSON.stringify([room.revision,action]);
        if(signature!==lastAction){
          const response=await fetch(`${origin}/api/v1/rooms/${currentRoom}/action`,{method:'POST',headers:{Authorization:'Bearer '+human,'Content-Type':'application/json'},body:JSON.stringify({revision:room.revision,...action}),signal:AbortSignal.timeout(15000)});
          if(response.ok)lastAction=signature;
          else {const error=await response.json();if(response.status>=500)throw new Error(JSON.stringify(error));}
        }
      }
      await new Promise(resolve=>setTimeout(resolve,300));
    }
    assert.equal(room.phase,'finished','Practice game must reach a real terminal result');
    const restored=await call(human,`/rooms/${currentRoom}`);assert.equal(restored.phase,'finished');
    const final=await call(human,'/me');assert.equal(final.games_played,0);assert.deepEqual(final.balances,profile.balances);
    currentRoom=null;
    previousRooms=(await call(owner,'/admin/settings')).data;
    await admin({kind:'set_room_settings',settings:{...previousRooms,night_seconds:10,discussion_seconds:10,vote_seconds:10}});roomsChanged=true;
    room=await call(human,'/rooms',{mode:'mafia',capacity:5,visibility:'private'});currentRoom=room.code;
    room=await call(human,`/rooms/${currentRoom}/bots`,{count:4},200,crypto.randomUUID());assert.equal(room.practice,true);
    const mafiaEnd=Date.now()+180000;lastAction='';
    while(Date.now()<mafiaEnd){
      room=await call(human,`/rooms/${currentRoom}`);
      if(['finished','cancelled'].includes(room.phase))break;
      let action=null;
      const self=room.players.find(p=>p.id===String(base));
      if(self?.alive!==false&&room.phase==='night')action={action:'skip'};
      if(room.phase==='vote'&&room.actions?.some(a=>a.code==='vote')){
        const target=room.players.find(p=>p.alive!==false&&p.id!==String(base));
        if(target)action={action:'vote',target:Number(target.id)};
      }
      if(action){const signature=JSON.stringify([room.revision,action]);if(signature!==lastAction){
        const response=await fetch(`${origin}/api/v1/rooms/${currentRoom}/action`,{method:'POST',headers:{Authorization:'Bearer '+human,'Content-Type':'application/json'},body:JSON.stringify({revision:room.revision,...action}),signal:AbortSignal.timeout(15000)});
        if(response.ok)lastAction=signature;else if(response.status>=500)throw new Error('Mafia action server failure');
      }}
      await new Promise(resolve=>setTimeout(resolve,300));
    }
    assert.equal(room.phase,'finished','Mafia practice must finish');
    const mafiaRestored=await call(human,`/rooms/${currentRoom}`);assert.equal(mafiaRestored.phase,'finished');
    const mafiaFinal=await call(human,'/me');assert.equal(mafiaFinal.games_played,0);assert.deepEqual(mafiaFinal.balances,profile.balances);currentRoom=null;
    console.log(JSON.stringify({result:'passed',checks:['fixture identity','owner/ordinary access','persistent duplicate-safe chat','moderation','Bunker owner catalog','virtual participant replay','full Bunker practice game','full Mafia practice game','terminal recovery','unchanged real wallet/statistics'],phase:restored.phase,outcome:restored.outcome,mafiaPhase:mafiaRestored.phase}));
  } finally {
    if(currentRoom){try{await admin({kind:'cancel_room',code:currentRoom});}catch{console.error('Owned room cleanup needs verification.');}}
    if(changed)await admin({kind:'set_bunker_settings',settings:previous});
    if(roomsChanged)await admin({kind:'set_room_settings',settings:previousRooms});
  }
}
main().catch(error=>{console.error(error.message);process.exitCode=1;});
