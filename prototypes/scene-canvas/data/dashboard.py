# PROTOTYPE. A crisp fake dashboard, 1680x1050: small text and thin lines show how images survive zooming out.
from PIL import Image, ImageDraw, ImageFont
import math, random
random.seed(4); W,H=1680,1050; im=Image.new('RGB',(W,H),(19,22,30)); d=ImageDraw.Draw(im)
f=lambda s,b=False: ImageFont.truetype('assets/Inter-%s.ttf'%('SemiBold' if b else 'Regular'),s)
d.text((40,32),'Orders, last hour',font=f(40,True),fill=(236,239,247)); d.text((W-250,44),'eu-west-1, live',font=f(24),fill=(140,150,172))
for i,(a,b,c) in enumerate([('Requests','48.2k/s',(92,168,255)),('p99 latency','212 ms',(244,166,62)),('Errors','0.04%',(230,122,178)),('Queue depth','1,284',(64,200,164))]):
    x=40+i*404; d.rounded_rectangle((x,110,x+384,260),14,fill=(28,32,43),outline=(48,54,70),width=2); d.text((x+24,130),a,font=f(24),fill=(150,160,184)); d.text((x+24,172),b,font=f(48,True),fill=c)
d.rounded_rectangle((40,290,W-40,800),14,fill=(28,32,43),outline=(48,54,70),width=2)
for k in range(6):
    y=340+k*80; d.line((130,y,W-70,y),fill=(48,54,70),width=1); d.text((62,y-12),str(50-10*k)+'k',font=f(20),fill=(120,130,152))
for col,base,amp,ph in [((92,168,255),440,60,0),((64,200,164),560,45,1.3),((244,166,62),660,35,2.2)]:
    pts=[(130+i*9,base+amp*math.sin(i/14+ph)+amp*.5*math.sin(i/5+ph)+random.uniform(-8,8)) for i in range(165)]; d.line(pts,fill=col,width=4,joint='curve')
d.rounded_rectangle((40,830,W-40,1010),14,fill=(28,32,43),outline=(48,54,70),width=2)
for i in range(120):
    h=random.uniform(20,130); d.rectangle((62+i*13,990-h,70+i*13,990),fill=(146,140,255) if i%17 else (230,122,178))
im.save('assets/dashboard.png')
