#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, offline, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets")
BG="#171106"; AC="#f5c518"; AC2="#ff8a00"
def font(size,bold=False):
    names=["DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"]
    for base in ("/usr/share/fonts/truetype/dejavu/","/usr/share/fonts/"):
        for n in names:
            p=os.path.join(base,n)
            if os.path.exists(p): return ImageFont.truetype(p,size)
    return ImageFont.load_default()
def frame(t=1.0):
    img=Image.new("RGB",(1200,675),BG); d=ImageDraw.Draw(img,"RGBA")
    d.ellipse([-220,-260,520,300],fill=AC+"33"); d.ellipse([820,360,1420,900],fill=AC2+"2b")
    d.rounded_rectangle([60,44,330,104],30,fill=(255,255,255,26),outline=(255,255,255,60))
    d.text((88,60),"ARA 1251",font=font(30,True),fill="#fff8ec")
    d.text((60,140),"Pricing Consultant",font=font(58,True),fill="#fff8ec")
    d.text((60,216),"Margin diagnosis  ·  Bottlenecks first  ·  Suggested price",font=font(27),fill="#cbbfa8")
    vals=[0.72,0.88,0.54]
    for i,v in enumerate(vals):
        x=60+i*370
        d.rounded_rectangle([x,300,x+330,560],30,fill=(255,255,255,20),outline=(255,255,255,55),width=2)
        d.text((x+28,330),["Margin diagnosis","Bottlenecks first","Suggested price"][i],font=font(25),fill="#cbbfa8")
        d.text((x+28,378),f"{int(v*100*t)}%",font=font(64,True),fill=AC)
        d.rounded_rectangle([x+28,478,x+302,504],13,fill=(255,255,255,40))
        d.rounded_rectangle([x+28,478,x+28+int(274*v*t),504],13,fill=AC)
    d.text((60,600),"EN · PT · ES   —   127.0.0.1:12510   —   local & private",font=font(26),fill="#cbbfa8")
    return img
os.makedirs(ROOT,exist_ok=True)
frame(1.0).save(os.path.join(ROOT,"print.png"))
frames=[frame(0.15+0.85*i/11) for i in range(12)]
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
