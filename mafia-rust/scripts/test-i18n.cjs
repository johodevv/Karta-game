'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
const root=path.join(__dirname,'..');
const messages=JSON.parse(fs.readFileSync(path.join(root,'web/locales/strings.json'),'utf8'));
for(const [source,target] of Object.entries(messages)){
  assert.deepEqual(Object.keys(target).sort(),['en','ru']);
  for(const text of Object.values(target))assert.ok(typeof text==='string'&&text.length);
}
const missing=[];
async function main(){
for(const blockedStorage of [false,true]){
for(const language of ['uz','ru','en']){
  const nodes=new Map();
  const element=()=>({innerHTML:'',textContent:'',style:{},classList:{add(){},remove(){}},setAttribute(){},addEventListener(){},querySelector(){return null;},querySelectorAll(){return[];},focus(){},appendChild(){}});
  const document={documentElement:{lang:'uz'},body:element(),querySelector(key){if(!nodes.has(key))nodes.set(key,element());return nodes.get(key);},querySelectorAll(){return[];},getElementById(id){return this.querySelector('#'+id);},addEventListener(){},createElement:element};
  const storage=new Map([['mafia:language',language]]);
  const context=vm.createContext({console,Intl,Date,Number,String,Math,Map,Set,JSON,Object,Array,Promise,Error,document,localStorage:{getItem(key){if(blockedStorage)throw new Error('Storage unavailable');return storage.get(key);},setItem(key,value){if(blockedStorage)throw new Error('Storage unavailable');storage.set(key,value);}},sessionStorage:{getItem(){return null;},setItem(){},removeItem(){}},window:{addEventListener(){},scrollTo(){}},location:{reload(){throw new Error('Locale changes must not reload the page');}},navigator:{},setTimeout(){return 0;},clearTimeout(){},setInterval(){return 0;},clearInterval(){},fetch(){throw new Error('No network permitted in locale rendering tests');}});
  for(const name of ['i18n.js','admin.js','social.js','chat.js','voice.js','app.js']){
    let source=fs.readFileSync(path.join(root,'web',name),'utf8');
    if(name==='app.js')source=source.replace(/^bootstrap\(\);$/m,'');
    vm.runInContext(source,context,{filename:name});
  }
  vm.runInContext('I18n.setLanguage('+JSON.stringify(language)+')',context);
  vm.runInContext(`S.config={brand_name:'Owned Brand',bot_username:'fixture_bot'};S.roles=[];S.shop={products:[],star_packages:[],exchange:{diamond_to_sc:600,sc_to_diamond:700},vip:{}};S.me={id:'123',display_name:'Profil',decoration:'ordinary',games_won:0,games_played:0,win_rate:0,honor:0,xp:0,level:1,level_progress:0,level_target:100,referrals:0,vip:{active:false},inventory:{},balances:{sc:0,diamond:0},unlocked_achievements:[],achievements:[],daily_bonus:{amount:120,claimed:false},admin:{is_owner:true,permissions:[]}};`,context);
  const reference=JSON.parse(fs.readFileSync(path.join(root,'docs/mafia-reference/catalog.json'),'utf8'));
  vm.runInContext('S.rawRoles='+JSON.stringify(reference.roles)+';S.roles=S.rawRoles.map(I18n.role);',context);
  const localized=JSON.parse(vm.runInContext('JSON.stringify(S.roles)',context));
  for(let i=0;i<localized.length;i++){
    const {name,card_text,observed_summary,...rest}=localized[i];
    const {name:sourceName,card_text:sourceText,observed_summary:sourceSummary,...sourceRest}=reference.roles[i];
    assert.deepEqual(rest,sourceRest,'Localization must preserve role mechanics, prices and flags');
    assert.ok(name&&card_text&&observed_summary);
    if(language!=='uz')assert.notEqual(card_text,sourceText);
  }
  const changedRole={...reference.roles[0],name:'Owner custom name'};
  context.changedRole=changedRole;
  assert.deepEqual(JSON.parse(vm.runInContext('JSON.stringify(I18n.role(changedRole))',context)),changedRole,'Changed source role must not silently receive an outdated translation');
  if(language!=='uz')assert.notEqual(vm.runInContext(`I18n.t('Balans yetarli emas.')`,context),'Balans yetarli emas.');
  vm.runInContext('render()',context);
  const profile=nodes.get('#app').innerHTML;
  const navigation=nodes.get('#navigation').innerHTML;
  assert.ok(profile.includes('>Profil</h2>'),'Do not translate a player named Profil');
  assert.ok(profile.includes('Owned Brand'),'Do not translate a configured brand');
  const expected={uz:'Profil',ru:'Профиль',en:'Profile'}[language];
  assert.ok(navigation.includes(expected),`Navigation locale failed: ${language}`);
  assert.ok(!profile.includes('${h(I18n.'),'Interpolation must execute, not appear as text');
  if(language!=='uz')for(const fragment of ['♜ Oilalar','Taklif ·','Kartam','VIP faol','-daraja','♧ Yutuqlar','Takliflar:'])assert.ok(!profile.includes(fragment),'Profile fragment was not localized: '+fragment);
  vm.runInContext(`S.me.display_name='<img src=x onerror=alert(1)>';render();`,context);
  assert.ok(nodes.get('#app').innerHTML.includes('&lt;img src=x onerror=alert(1)&gt;'));
  assert.ok(!nodes.get('#app').innerHTML.includes('<img src=x onerror=alert(1)>'));
  for(const page of ['profile','shop','live','ranking','groups','admin']){
    vm.runInContext(`S.page=${JSON.stringify(page)};A.section='overview';A.data={};render();`,context);
    const content=nodes.get('#app').innerHTML;
    assert.ok(!content.includes('${h(I18n.'),`Unexecuted locale expression in ${page}`);
    if(language!=='uz'){
      const text=content.replace(/<[^>]*>/g,' ');
      const fragments=[...text.matchAll(/[^.!?\n]{0,65}[‘’ʻʼ][^.!?\n]{0,65}/g)].map(match=>match[0].trim());
      for(const text of fragments)missing.push({language,page,text});
    }
  }
  await vm.runInContext(`handleAction('language',{dataset:{}});`,context);
  const overlay=nodes.get('#overlay').innerHTML;
  for(const code of ['uz','ru','en'])assert.ok(overlay.includes('value="'+code+'"'));
  assert.equal(document.documentElement.lang,language);
  vm.runInContext(`S.room={code:'FACE0001',revision:7,players:[]};S.page='profile';applyLanguage('ru');render();`,context);
  assert.ok(nodes.get('#navigation').innerHTML.includes('Профиль'));
  assert.equal(vm.runInContext('S.room.code',context),'FACE0001');
  vm.runInContext(`S.page='admin';A.section='overview';applyLanguage('en');render();`,context);
  assert.ok(nodes.get('#app').innerHTML.includes('Payments'),'Global panel labels must update without a reload');
  assert.equal(vm.runInContext(`I18n.format('{name} / {id}',{name:'{id}',id:'123'})`,context),'{id} / 123');

}
}
console.log(`Locale structure and render tests passed for ${Object.keys(messages).length} keys in uz/ru/en with available and blocked storage; player names, brands and escaping preserved.`);
if(missing.length)console.log(JSON.stringify({remaining_dynamic_fragments:missing},null,2));

}
main().catch(error=>{console.error(error);process.exitCode=1;});
