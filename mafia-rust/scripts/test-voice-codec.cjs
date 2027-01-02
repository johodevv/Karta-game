// Deterministic speech codec/resampling checks. Produces no sound and uses no microphone.
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict'),path=require('node:path');
const root=path.resolve(__dirname,'../web');let Processor;
const packets=[];
const encoderScope={sampleRate:48000,Uint8Array,AudioWorkletProcessor:class{constructor(){this.port={postMessage(buffer){packets.push(new Uint8Array(buffer));}}}},registerProcessor(name,type){assert.equal(name,'mafia-speech-encoder');Processor=type;}};
vm.createContext(encoderScope);vm.runInContext(fs.readFileSync(path.join(root,'voice-worklet.js'),'utf8'),encoderScope);
const decode=fs.readFileSync(path.join(root,'voice.js'),'utf8').split('const Voice=')[0];vm.runInContext(decode,encoderScope);
assert.equal(vm.runInContext('encodeMuLaw(0)',encoderScope),255);
assert.equal(vm.runInContext('decodeMuLaw(255)',encoderScope),0);
for(const value of [-1,-0.5,-0.1,0,0.1,0.5,1]){const result=vm.runInContext(`decodeMuLaw(encodeMuLaw(${value}))`,encoderScope);assert.ok(Math.abs(result-value)<0.03,`${value}: ${result}`);}
const processor=new Processor();const input=new Float32Array(128),output=new Float32Array(128);
for(let i=0;i<375;i++)processor.process([[input]],[[output]]);
assert.equal(packets.length,0,'disabled microphone emits no packets');
processor.port.onmessage({data:{enabled:true}});
for(let i=0;i<375;i++)processor.process([[input]],[[output]]);
assert.equal(packets.length,0,'silence does not occupy a speaker slot or network bandwidth');
input.fill(0.1); // Constant synthetic fixture; no sound is played.
for(let i=0;i<375;i++)processor.process([[input]],[[output]]);
assert.equal(packets.length,10,'one second at 48kHz becomes ten 1600-byte frames');
assert.ok(packets.every(packet=>packet.length===1600),'frame size is fixed');
processor.port.onmessage({data:{enabled:false}});
for(let i=0;i<375;i++)processor.process([[input]],[[output]]);
assert.equal(packets.length,10,'muting stops transmission');
console.log('Voice codec: round trips, silence, 48kHz resampling, frame size and mute passed.');

for(const rate of [8000,16000,44100]){
  encoderScope.sampleRate=rate;const current=new Processor(),before=packets.length;current.port.onmessage({data:{enabled:true}});
  for(let offset=0;offset<rate;offset+=128){const block=new Float32Array(Math.min(128,rate-offset)).fill(0.1);current.process([[block]],[[output]]);}
  assert.equal(packets.length-before,10,`${rate} Hz produces exactly 16k output samples`);
}
console.log('Voice resampling: 8kHz, 16kHz and 44.1kHz input passed.');
