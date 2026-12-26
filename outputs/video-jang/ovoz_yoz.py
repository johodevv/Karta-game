# VoxCPM2 (Apache-2.0) + o'zbekcha LoRA (MIT). vx.py jobs.json -> [{out,text,style?,ref?,ptext?,lora,seed,cfg,steps}]
import sys, json, os, time, torch, soundfile as sf
torch.set_num_threads(int(os.environ.get("TH","4")))
import voxcpm.model.voxcpm2 as V2
if os.environ.get('BF','1')=='1': V2.pick_runtime_dtype=lambda d,t: 'bfloat16'
from voxcpm.core import VoxCPM
from voxcpm.model.voxcpm2 import LoRAConfig
m=VoxCPM.from_pretrained(os.path.abspath("vox"),load_denoiser=False,optimize=False,device="cpu",lora_config=LoRAConfig(**json.load(open("voxl/lora_config.json"))["lora_config"]),lora_weights_path="voxl/lora_weights.safetensors"); print("vox tayyor",flush=True)
for j in json.load(open(sys.argv[1])):
    if os.path.exists(j["out"]): continue
    m.set_lora_enabled(bool(j.get("lora",1))); torch.manual_seed(j.get("seed",1)); t=time.time()
    tx=(f"({j['style']})" if j.get("style") else "")+j["text"]
    k={}
    if j.get("ref"): k["reference_wav_path"]=j["ref"]
    if j.get("ptext"): k.update(prompt_wav_path=j["ref"],prompt_text=j["ptext"])
    a=m.generate(text=tx,cfg_value=j.get("cfg",2.0),inference_timesteps=j.get("steps",10),max_len=j.get("max",120),normalize=False,**k)
    sf.write(j["out"],a,m.tts_model.sample_rate); print(j["out"],round(len(a)/m.tts_model.sample_rate,2),"s, ketdi",round(time.time()-t),flush=True)
