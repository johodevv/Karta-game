/* Classic card-room layout, based on the observed Burkozel screen positions. */
'use strict';
Object.assign(words,{
 startGame:["O‘yinni boshlash","Start game","Начать игру"],
 online:["Onlayn","Online","Онлайн"],
 classicLabel:["KLASSIK KARTA O‘YINLARI","CLASSIC CARD GAMES","КЛАССИЧЕСКИЕ КАРТОЧНЫЕ ИГРЫ"],
 offline:["Bot bilan","With a bot","С ботом"],
 today:["Bugun","Today","Сегодня"],season:["Mavsum","Season","Сезон"],allTime:["Umumiy","All time","Общий"],
 openTables:["Ochiq stollar","Open tables","Открытые столы"],privateTables:["Yopiq stollar","Private tables","Закрытые столы"],
 sampleRoom:["Namuna stoli","Sample table","Пример стола"],joinTable:["Stolga kirish","Join table","Войти за стол"],
 filter:["Filtr","Filter","Фильтр"],points:["Ochko","Points","Очки"],penalty:["Jarima","Penalty","Штраф"],
 score:["Hisob","Score","Счёт"],tableHelp:["Stol bo‘yicha yordam","Table help","Помощь за столом"],
 movePass:["O‘tkazish","Pass on","Перевести"],passed:["Yurish keyingi o‘yinchiga o‘tkazildi.","Attack passed to the next player.","Атака переведена следующему игроку."],
 passingHint:["8♥ keldi. Uni 10♥ bilan yoping yoki 8♣ bilan o‘tkazing.","An 8♥ is attacking. Beat it with 10♥ or pass with 8♣.","Вам пошли 8♥. Покройте 10♥ или переведите 8♣."],
 passWrong:["O‘tkazish uchun 8♣ ni tanlang.","Select 8♣ to pass this attack.","Для перевода выберите 8♣."],
 effects:["Ovoz","Sound","Звук"], menu:["Menyu","Menu","Меню"],sampleLobbyNote:["Stollar va reyting namuna. Haqiqiy raqib qidirilmaydi.","Tables and rankings are examples. No real opponents are matched.","Столы и рейтинг демонстрационные. Реальный поиск не выполняется."],
 selectGame:["O‘yin tanlash","Choose game","Выбрать игру"],newTable:["Yangi stol","New table","Новый стол"],
 classicInfo:["Burkozel uslubidagi dizayn namunasi. Fonlar yangidan tayyorlangan, yozuvlar va boshqaruv KartaXona uchun moslangan.","A classic Burkozel-inspired design. Background artwork is newly generated; text and controls are adapted for KartaXona.","Дизайн в духе Буркозла. Фоны созданы заново, надписи и управление адаптированы для KartaXona."],
 backMenu:["Asosiy menyu","Main menu","Главное меню"], lobby:["Davra yig‘ilyapti","Gather your friends","Собираем друзей"]
});
state.rankTab='season';state.roomTab='open';state.passed=false;state.teams=false;state.penalty=12;
Object.assign(words,{
 passBeatWrong:["8♣ bilan 8♥ ni yopib bo‘lmaydi. «O‘tkazish»ni bosing yoki 10♥ ni tanlang.","8♣ cannot beat 8♥. Tap Pass on, or select 10♥ to beat.","8♣ не бьёт 8♥. Нажмите «Перевести» или выберите 10♥."],
 scoring:["Hisob turi","Scoring","Режим счёта"],solo4:["Har kim o‘zi uchun","Free for all","Каждый за себя"],teams:["Juftlikda · 2×2","Teams · 2×2","Пара на пару · 2×2"],
 penaltyLimit:["Jarima chegarasi","Penalty limit","Лимит штрафов"],partner:["sherik","partner","партнёр"],
 closedShort:["yopiq tashlash","closed discards","закрытый сброс"]
});
Object.assign(words,{
 rotateTitle:["Telefonni yotiq aylantiring","Turn your phone sideways","Поверните телефон"],
 rotateText:["KartaXona stoli gorizontal holatda o‘ynaladi. Kartalaringiz va mashq jarayoni saqlanadi.","KartaXona is played in landscape. Your cards and practice progress will stay in place.","За столом KartaXona играют горизонтально. Карты и прогресс сохранятся."],
 rotateSmall:["Yotiq holatda stol avtomatik ochiladi","The table appears when your phone is sideways","Стол откроется при повороте"],
});
function orientationGate(){return '<div class="orientation-gate" role="status"><div class="rotate-device">'+icon('cards',38)+'</div><h1>'+t('rotateTitle')+'</h1><p>'+t('rotateText')+'</p><small>'+t('rotateSmall')+'</small><button class="classic-smallbtn" data-action="home">'+t('backMenu')+'</button></div>';}
function syncOrientation(){const portrait=matchMedia('(orientation:portrait) and (max-width:900px)').matches;const table=$('.classic-table');if(table){table.inert=portrait;table.setAttribute('aria-hidden',String(portrait));}}
matchMedia('(orientation:portrait) and (max-width:900px)').addEventListener('change',syncOrientation);
const originalCard=card;
card=function(rank='A',suit='S',back=false){
 if(back)return originalCard(rank,suit,true);
 return '<div class="playing-card classic-vector-card '+(['H','D'].includes(suit)?'red':'')+'"><img class="classic-cardface" src="./assets/cards/'+rank+suit+'.svg" alt="" draggable="false"></div>';
};
const roundButton=(action,ic,label,extra='')=>'<button class="classic-round" data-action="'+action+'" aria-label="'+label+'" title="'+label+'" '+extra+'>'+icon(ic,25)+'</button>';
const classicBrand=()=>'<div class="classic-logo"><span>KARTA</span><span class="logo-spade">♠</span><span>XONA</span></div>';
const miniBar=()=>'<div class="classic-bar"><div class="classic-toolbar">'+roundButton('home','home',t('backMenu'))+roundButton('nav','user',t('profile'),'data-page="profile"')+roundButton('nav','gift',t('rewards'),'data-page="rewards"')+roundButton('nav','users',t('friends'),'data-page="friends"')+'</div><div class="classic-balances"><button data-action="language">'+icon('globe',16)+' '+state.lang.toUpperCase()+'</button><button data-action="premium">'+icon('crown',17)+' CLUB</button><button data-action="nav" data-page="rewards"><span class="classic-coin">♠</span> '+number(state.balance)+'</button></div></div>';
render = function(){
 document.documentElement.lang=state.lang;
 document.body.classList.toggle('classic-play',state.page==='table');
 document.body.classList.toggle('classic-home',state.page==='home');
 $('#app').innerHTML='<div class="classic-app">'+(state.page==='home'||state.page==='table'?'':miniBar())+'<main id="main" class="classic-main" tabindex="-1">'+({home:home,online:onlinePage,table:tablePage,friends:friendsPage,rewards:rewardsPage,profile:profilePage}[state.page]||home)()+(state.page==='table'?orientationGate():'')+'</main></div>';
 syncOrientation();
 if(state.motion){const style=document.createElement('style');style.textContent='*{animation:none!important;transition:none!important}';$('#app').append(style);}
};
home = function(){
 return '<section class="classic-menu"><div class="classic-corner classic-version">KARTAXONA · '+t('demo')+'</div><div class="classic-corner classic-lang"><button data-action="language">'+icon('globe',16)+' '+state.lang.toUpperCase()+'</button></div><div class="classic-brand-wrap">'+classicBrand()+'<div class="classic-tagline">'+t('classicLabel')+'</div></div><div class="menu-decoration left-decoration" aria-hidden="true">'+card('K','H')+'</div><div class="menu-decoration right-decoration" aria-hidden="true">'+card('A','S')+'</div><div class="classic-center"><div class="classic-game-toggle" role="group" aria-label="'+t('selectGame')+'">'+['bura','durak'].map(g=>'<button class="'+(state.game===g?'active':'')+'" data-action="choose-game" data-game="'+g+'">'+(g==='bura'?'BURA':'6 KRIT / DURAK')+'</button>').join('')+'</div><button class="classic-mainbtn" data-action="classic-start">'+t('startGame')+'</button><button class="classic-mainbtn online" data-action="online">'+t('online')+'</button><button class="classic-practice" data-action="onboarding">'+icon('book',16)+' '+t('learn')+'</button></div><div class="menu-bottom left">'+roundButton('nav','user',t('profile'),'data-page="profile"')+roundButton('classic-info','info',t('explore'))+roundButton('nav','gift',t('rewards'),'data-page="rewards"')+'</div><div class="menu-bottom right">'+roundButton('rules','book',t('rules'))+roundButton('ranking','trophy',t('ranking'))+roundButton('sound','sound',t('effects'))+'</div><div class="menu-demolabel">'+t('sampleOnly')+'</div></section>';
};
function onlinePage(){
 const ranks=state.rankTab==='today'?[['Sardor',18],['Madina',15],['James',12],['Aziz',7]]:state.rankTab==='all'?[['Madina',1260],['James',1124],['Sardor',940],['Aziz',390]]:[['Madina',820],['Sardor',640],['James',510],['Aziz',390]];
 const rooms=[['Sardor',2,4,100],['Madina',1,2,500],['James',2,3,100],['Davra',1,4,1000]];
 return '<section class="classic-online"><div class="classic-online-grid"><div class="classic-ranking"><div class="classic-tabs">'+[['today','today'],['season','season'],['all','allTime']].map(([id,key])=>'<button data-action="rank-tab" data-tab="'+id+'" class="'+(state.rankTab===id?'active':'')+'">'+t(key)+'</button>').join('')+'</div><div class="rank-list"><div class="rank-heading"><span>'+t('ranking')+'</span><span>XP</span></div>'+ranks.map(([name,n],i)=>'<div class="rank-line '+(name==='Aziz'?'isyou':'')+'"><span class="rank-number">'+(i+1)+'</span>'+icon(i===0?'crown':'user',17)+'<span>'+name+(name==='Aziz'?' · '+t('you'):'')+'</span><b>'+number(n)+'</b></div>').join('')+'<div class="rank-divider"></div><div class="rank-caption">'+icon('trophy',26)+'<p>'+t('rankingsub')+'</p></div></div><div class="rank-myline"><span>4 · Aziz</span><span>'+t('demo')+'</span></div></div><div class="classic-rooms"><div class="room-header"><div class="classic-tabs">'+[['open','openTables'],['private','privateTables']].map(([id,key])=>'<button data-action="room-tab" data-tab="'+id+'" class="'+(state.roomTab===id?'active':'')+'">'+icon(id==='open'?'users':'lock',16)+' '+t(key)+'</button>').join('')+'</div>'+roundButton('classic-filter','info',t('filter'))+'</div><div class="room-list">'+rooms.map(([name,count,max,bet])=>'<button class="room-row" data-action="room-preview" data-n="'+max+'"><div><b>'+name+'</b><small>'+icon(state.roomTab==='private'?'lock':'users',13)+' '+count+'/'+max+' · '+(state.game==='bura'?'Bura · 120':t('throwin'))+'</small></div><strong>'+number(bet)+' <span class="classic-coin">♠</span></strong>'+icon('chevron',17)+'</button>').join('')+'</div><button class="classic-mainbtn green" data-action="setup-friends">'+icon('plus',21)+' '+t('create')+'</button></div></div><p class="classic-online-note">'+t('sampleLobbyNote')+'</p></section>';
}
tablePage = function(){
 const b=state.game==='bura',passing=!b&&state.variant==='other',teams=b&&state.players===4&&state.teams,closed=b&&state.variant==='other';
 const played=state.step>0?(b?[0,1]:state.passed?[0]:[1]):[];
 const hand=b?[['A','S'],['10','S'],['K','H'],['9','C']]:[passing?['8','C']:['7','H'],['10','H'],['K','S'],['A','C']];
 const bot=(cls,letter,name,n)=>'<div class="classic-opponent '+cls+'">'+avatar(letter,'other')+'<div><b>'+name+'</b><small>0 '+t('points')+'</small></div><div class="classic-opponent-hand" aria-hidden="true">'+Array.from({length:n},()=>card('A','S',true)).join('')+'</div></div>';
 return '<section class="classic-table"><div class="table-menu">'+roundButton('table-menu','home',t('menu'))+'</div><div class="table-topnote">'+(b?'BURA'+(teams?' · 2×2':'')+' · '+state.penalty+' '+t('penalty').toLowerCase()+(closed?' · '+t('closedShort'):''):'6 KRIT / DURAK')+' · '+t('guided')+'</div><button class="classic-trump" data-action="table-help" aria-label="'+t('trump')+' '+(b?'♠':'♥')+'">'+(b?'♠':'♥')+'<small>'+t('trump')+'</small></button>'+bot('top-player','K','KartaXona bot'+(teams?' · '+t('partner'):''),4)+(state.players>2?bot('left-player','S','Sardor',4):'')+(state.players>3?bot('right-player','M','Madina',4):'')+'<div class="classic-stock">'+card('6',b?'S':'H')+card('A','S',true)+'<span>24</span></div><div class="classic-board" data-drop-zone="true">'+(b?(state.step>0?card('A','S')+card('10','S')+(closed?card('A','S',true)+card('A','S',true):card('7','H')+card('9','D')):'<div class="classic-board-empty">♠</div>'):card('8','H')+(state.step>0&&!state.passed?card('10','H'):state.passed?card('8','C'):''))+'</div><div class="classic-self">'+avatar('A')+'<span><b>'+t('you')+'</b><small>'+t('guided')+'</small></span></div><div class="classic-myhand">'+hand.map(([r,s],i)=>played.includes(i)?'':'<button class="handbtn '+(state.selected.includes(i)?'selected':'')+'" style="--r:'+((i-1.5)*3)+'deg" data-action="selectcard" data-index="'+i+'" aria-pressed="'+state.selected.includes(i)+'" aria-label="'+r+suitMap[s]+' · '+t('handLabel')+'" draggable="true">'+card(r,s)+'</button>').join('')+'</div><div class="classic-table-score"><span>'+t('points')+' <b>'+(state.step>0?(b?21:0):0)+'</b></span><span>'+t('penalty')+' <b>0</b></span></div><div class="classic-turn"><span class="dot"></span>'+t('turn')+'</div><div class="classic-table-help">'+roundButton('connection','wifi',t('connection'))+roundButton('table-help','book',t('tableHelp'))+'</div><div class="classic-movebar"><div class="classic-movehint" role="status">'+(state.step>0?'':'<b class="classic-turnlabel">'+t('turn')+' · </b>')+(state.step>0?(state.passed?t('passed'):(b?t('resultBura'):t('hint2'))):(b?t('hintBura'):(passing?t('passingHint'):t('hint0'))))+'</div><div class="classic-game-actions">'+(!b?'<button class="classic-smallbtn" data-action="take">'+t('take')+'</button>':'')+(passing&&state.step===0?'<button class="classic-smallbtn" data-action="pass-demo">'+t('movePass')+'</button>':'')+'<button class="classic-smallbtn gold" data-action="play">'+(state.step>0?t('done'):(b?t('play')+(state.selected.length?' · '+state.selected.length:''):t('beat')))+'</button></div></div><span class="classic-table-demo">'+t('demo')+'</span></section>';
};
const originalSetup=setupModal;
setupModal=function(){
 originalSetup();
 if(state.game!=='bura')return;
 const seg=(label,items)=>'<label>'+label+'</label><div class="segmented">'+items.join('')+'</div>';
 const btn=(action,attr,val,text,on)=>'<button data-action="'+action+'" data-'+attr+'="'+val+'" class="'+(on?'selected':'')+'" aria-pressed="'+on+'">'+text+'</button>';
 let extra=seg(t('penaltyLimit'),[6,8,12].map(n=>btn('penalty','n',n,n,state.penalty===n)));
 if(state.players===4)extra=seg(t('scoring'),[btn('teams','teams','0',t('solo4'),!state.teams),btn('teams','teams','1',t('teams'),state.teams)])+extra;
 $('.sheet [data-action="launch"]').insertAdjacentHTML('beforebegin',extra);
};
const previousHandle=handle;
handle=async function(action,el){
 switch(action){
 case 'choose-game':state.game=el.dataset.game;state.variant='standard';render();return;
 case 'classic-start':state.mode='bot';setupModal();return;
 case 'online':navigate('online');return;
 case 'rank-tab':state.rankTab=el.dataset.tab;render();return;
 case 'room-tab':state.roomTab=el.dataset.tab;render();return;
 case 'room-preview':state.players=Number(el.dataset.n);state.lobbyCount=1;state.mode='friends';lobby();return;
 case 'classic-filter':modal('filter',modalHead(t('online'),t('filter'),t('sampleLobbyNote'))+'<label>'+t('selectGame')+'</label><div class="segmented"><button class="'+(state.game==='bura'?'selected':'')+'" data-action="filter-game" data-game="bura">Bura</button><button class="'+(state.game==='durak'?'selected':'')+'" data-action="filter-game" data-game="durak">6 Krit / Durak</button></div>'+actionButton('close',t('done'),'primary','check'));return;
 case 'filter-game':state.game=el.dataset.game;render();await handle('classic-filter',el);return;
 case 'classic-info':modal('info',modalHead('KARTAXONA',t('explore'),t('classicInfo'))+actionButton('close',t('close'),'primary',''));return;
 case 'table-help':rules();return;
 case 'table-menu':modal('table-menu',modalHead('KARTAXONA',t('menu'))+actionButton('close',t('keepPlaying'),'primary','arrow')+actionButton('rules',t('rules'),'secondary','book')+actionButton('leave',t('leave'),'secondary','back'));return;
 case 'pass-demo':if(state.selected.includes(0)){state.passed=true;state.step=1;state.selected=[];render();toast(t('passed'));}else toast(t('passWrong'));return;
 case 'tutorial':state.passed=false;state.game='durak';state.variant='standard';startTable();return;
 case 'repeat':case 'launch':case 'found-demo':case 'practice-search':state.passed=false;break;
 case 'play':if(state.game==='durak'&&state.variant==='other'&&state.selected.includes(0)&&state.step===0){toast(t('passBeatWrong'));return;}break;
 case 'teams':state.teams=el.dataset.teams==='1';setupModal();return;
 case 'penalty':state.penalty=Number(el.dataset.n);setupModal();return;
 case 'players':state.players=Number(el.dataset.n);if(state.players!==4)state.teams=false;setupModal();return;
 }
 await previousHandle(action,el);
};
// Touch and desktop dragging both support the new table surface.
document.addEventListener('dragover',e=>{if(e.target.closest('.classic-board,.classic-table'))e.preventDefault();});
document.addEventListener('drop',e=>{if(!e.target.closest('.classic-table')||dragIndex===null)return;e.preventDefault();if(state.game==='durak')state.selected=[dragIndex];else if(!state.selected.includes(dragIndex))state.selected.push(dragIndex);dragIndex=null;handle('play',{});});
render();
