'use strict';
// Speech only: 16 kHz mono, G.711 mu-law, 100 ms frames. No recording/storage.
function encodeMuLaw(sample){
  let value=Math.round(Math.max(-1,Math.min(1,sample))*32767);
  const sign=value<0?128:0;value=Math.min(32635,Math.abs(value))+132;
  let exponent=7;for(let mask=16384;exponent>0&&(value&mask)===0;mask>>=1)exponent--;
  return (~(sign|(exponent<<4)|((value>>(exponent+3))&15)))&255;
}
class MafiaSpeechEncoder extends AudioWorkletProcessor{
  constructor(){super();this.enabled=false;this.phase=0;this.position=0;this.energy=0;this.frame=new Uint8Array(1600);this.port.onmessage=e=>{this.enabled=e.data?.enabled===true;this.position=0;this.phase=0;this.energy=0;};}
  process(inputs,outputs){
    for(const channels of outputs)for(const channel of channels)channel.fill(0);
    const channel=inputs[0]?.[0];if(!this.enabled||!channel)return true;
    for(const sample of channel){this.phase+=16000;while(this.phase>=sampleRate){this.phase-=sampleRate;this.energy+=sample*sample;this.frame[this.position++]=encodeMuLaw(sample);if(this.position===1600){if(this.energy/1600>=0.000036){this.port.postMessage(this.frame.buffer,[this.frame.buffer]);this.frame=new Uint8Array(1600);}this.position=0;this.energy=0;}}}
    return true;
  }
}
registerProcessor('mafia-speech-encoder',MafiaSpeechEncoder);
