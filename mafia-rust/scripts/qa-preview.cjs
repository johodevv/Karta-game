// Local-only browser fixture. Never ship this server or fixture token to Render.
const http = require('node:http');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const root = path.resolve(__dirname, '../web');
const fixtureToken = '9000001:qa-fixture-only';
function initData(id) {
  const data = new Map([
    ['auth_date', String(Math.floor(Date.now()/1000))],
    ['query_id', 'owned-local-qa'],
    ['user', JSON.stringify({id, first_name: `Mafia QA ${id}`, is_bot:false, language_code:'uz'})],
  ]);
  const check = [...data].sort(([a],[b])=>a.localeCompare(b)).map(([k,v])=>`${k}=${v}`).join('\n');
  const secret = crypto.createHmac('sha256', 'WebAppData').update(fixtureToken).digest();
  data.set('hash', crypto.createHmac('sha256',secret).update(check).digest('hex'));
  return new URLSearchParams(data).toString();
}
http.createServer((req,res)=>{
  const url = new URL(req.url,'http://127.0.0.1:8087');
  res.setHeader('Cache-Control','no-store');
  if(url.pathname.startsWith('/api/')||url.pathname.startsWith('/health/')) {
    const upstream=http.request({hostname:'127.0.0.1',port:8095,path:req.url,method:req.method,headers:{...req.headers,host:'127.0.0.1:8095'}},r=>{res.writeHead(r.statusCode,r.headers);r.pipe(res);});
    upstream.on('error',()=>{res.writeHead(502,{'Content-Type':'application/json'});res.end('{"error":{"message":"Local QA Rust service unavailable"}}');});
    req.pipe(upstream);return;
  }
  if(url.pathname==='/__qa/telegram-fixture.js') {
    const id=Number(url.searchParams.get('user')||9001001);
    if(!Number.isInteger(id)||id<9001001||id>9001010){res.writeHead(400);res.end();return;}
    res.setHeader('Content-Type','application/javascript');
    res.end(`window.Telegram={WebApp:{initData:${JSON.stringify(initData(id))},ready(){},expand(){},setHeaderColor(){},setBackgroundColor(){}}};`);return;
  }
  const file = url.pathname==='/'?'index.html':url.pathname.slice(1);
  if(!['index.html','i18n.js','app.js','admin.js','social.js','voice.js','voice-worklet.js','chat.js','style.css'].includes(file)){res.writeHead(404);res.end();return;}
  let content=fs.readFileSync(path.join(root,file),'utf8');
  if(file==='index.html') {
    const user=String(url.searchParams.get('qa_user')||9001001).replace(/\D/g,'');
    content=content.replace('https://telegram.org/js/telegram-web-app.js','/__qa/telegram-fixture.js?user='+user);
    content=content.replace('<body>','<body><aside style="padding:10px;text-align:center;background:#6a2033;color:white;font:13px system-ui">MAHALLIY QA · Sinov hisoblari va virtual balanslar · Haqiqiy to‘lov yo‘q</aside>');
  }
  res.setHeader('Content-Type',file.endsWith('.js')?'application/javascript':file.endsWith('.css')?'text/css':'text/html; charset=utf-8');res.end(content);
})
.on('upgrade',(req,socket,head)=>{
  if(!/^\/api\/v1\/rooms\/[A-F0-9]{8}\/voice$/.test(req.url)){socket.destroy();return;}
  const upstream=http.request({hostname:'127.0.0.1',port:8095,path:req.url,headers:req.headers});
  upstream.on('upgrade',(response,server,serverHead)=>{
    let headers='HTTP/1.1 101 Switching Protocols\r\n';for(let i=0;i<response.rawHeaders.length;i+=2)headers+=response.rawHeaders[i]+': '+response.rawHeaders[i+1]+'\r\n';socket.write(headers+'\r\n');
    if(serverHead.length)socket.write(serverHead);if(head.length)server.write(head);socket.pipe(server);server.pipe(socket);
    socket.on('error',()=>server.destroy());server.on('error',()=>socket.destroy());socket.on('close',()=>server.destroy());server.on('close',()=>socket.destroy());
  });
  upstream.on('response',response=>{socket.end('HTTP/1.1 '+response.statusCode+' Rejected\r\nConnection: close\r\n\r\n');response.resume();});
  upstream.on('error',()=>socket.destroy());upstream.end();
}).listen(8087,'127.0.0.1' ,()=>console.log('Owned local Mafia browser QA: http://127.0.0.1:8087'));
