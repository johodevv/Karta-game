const {test}=require('node:test');
const assert=require('node:assert/strict');
const vm=require('node:vm');
const fs=require('node:fs');
const script=fs.readFileSync(__dirname+'/../web/yandex-platform.js','utf8');
const endpoint='wss://kartaxona-server.onrender.com/ws';
const cloudKey='kartaxonaGuestToken_'+encodeURIComponent(endpoint);
const guest='yx1:-1000000000001:'+ 'a'.repeat(64);
const saved='yx1:-1000000000002:'+ 'b'.repeat(64);
function setup(existing, failRead=false, cancel=false, extraCloud={}) {
  const data=new Map([['kx.yandex.token',guest]]), account={...extraCloud,...(existing ? {[cloudKey]:existing}:{})};
  let authorized=false, prompts=0, reloads=0, writes=0;
  const player={isAuthorized:()=>authorized,getData:async()=>{if(authorized&&failRead)throw Error('offline');return authorized?{...account}:{};},setData:async v=>{writes++;if(authorized)Object.assign(account,v);}};
  const sdk={environment:{i18n:{lang:'en'}},features:{},on(){},getPlayer:async()=>player,auth:{openAuthDialog:async()=>{prompts++;if(cancel)throw Error('cancel');authorized=true;}}};
  const c={console,localStorage:{getItem:k=>data.get(k)||null,setItem:(k,v)=>data.set(k,String(v)),removeItem:k=>data.delete(k)},document:{hidden:false,hasFocus:()=>true},addEventListener(){},location:{reload(){reloads++;}},YaGames:{init:async()=>sdk}};
  c.window=c;vm.createContext(c);vm.runInContext(script,c);
  return {api:c.KXY,data,account,counts:()=>({prompts,reloads,writes})};
}
test('login is optional; linking preserves the same guest identity',async()=>{
  const x=setup();await x.api.init();assert.equal(x.counts().prompts,0);
  assert.equal(x.data.get('kx.yandex.token'),guest);
  const r=await x.api.authorize();assert.equal(r.conflict,false);
  assert.equal(x.account[cloudKey],guest);assert.equal(x.api.linked(),true);
});
test('existing account progress is not overwritten or combined',async()=>{
  const x=setup(saved);await x.api.init();const r=await x.api.authorize();assert.equal(r.conflict,true);
  x.api.saveToken(guest);x.api.keepGuest();assert.equal(x.account[cloudKey],saved);
  assert.equal(x.counts().writes,0);assert.equal(x.data.get('kx.yandex.token'),guest);
  x.api.useSaved();assert.equal(x.data.get('kx.yandex.token'),saved);
  assert.equal(x.data.get('kx.yandex.guestBackup'),guest);assert.equal(x.counts().reloads,1);
});
test('cancelled login retains guest progress',async()=>{
  const x=setup(null,false,true);await x.api.init();await assert.rejects(x.api.authorize());
  assert.equal(x.data.get('kx.yandex.token'),guest);assert.equal(x.counts().writes,0);
});
test('cloud read failure never overwrites existing progress',async()=>{
  const x=setup(saved,true);await x.api.init();await assert.rejects(x.api.authorize());
  x.api.saveToken(guest);assert.equal(x.counts().writes,0);assert.equal(x.account[cloudKey],saved);
});

test('same confirmed cloud save is not sent again',async()=>{
 const x=setup();await x.api.init();await x.api.authorize();
 const before=x.counts().writes;x.api.saveToken(guest);
 assert.equal(x.counts().writes,before);
 await x.api.authorize();assert.equal(x.counts().writes,before);
});

test('live save ignores and preserves QA and legacy identities',async()=>{
 const qaKey='kartaxonaGuestToken_'+encodeURIComponent('ws://127.0.0.1:8877/ws');
 const x=setup(null,false,false,{[qaKey]:saved,kartaxonaGuestToken:saved});
 await x.api.init();await x.api.authorize();
 assert.equal(x.account[cloudKey],guest);
 assert.equal(x.account[qaKey],saved);assert.equal(x.account.kartaxonaGuestToken,saved);
 assert.equal(x.data.get('kx.yandex.token'),guest);
});
