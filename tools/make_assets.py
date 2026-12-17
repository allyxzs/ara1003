#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f59e0b"; ACCENT2 = "#f97316"
def font(size, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, size)
    return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750
    img=Image.new("RGB",(W,H),(6,14,22)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        r=int(6+10*y/H); g=int(14+18*y/H); b=int(22+26*y/H)
        d.line([(0,y),(W,y)],fill=(r,g,b))
    d.ellipse([-180,-220,420,320],fill=hx(ACCENT)+(55,))
    d.ellipse([820,420,1360,900],fill=hx(ACCENT2)+(45,))
    # top bar pills
    d.rounded_rectangle([48,36,560,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),"ARA 1003 · River Guardian",font=font(26,True),fill=(235,248,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72
        d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(4,18,24) if i==0 else (220,240,250))
    d.text((52,118),"Risk matrix · prevention plan",font=font(30,True),fill=(240,250,255))
    # hero panel
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,16),outline=(255,255,255,50),width=2)
    hero="matrix"
    if hero=="ruler":
        # vertical gauge
        x0,y0,x1,y1=150,240,230,640
        bands=[((34,197,94),0.0,0.45),((250,204,21),0.45,0.65),((249,115,22),0.65,0.82),((239,68,68),0.82,1.0)]
        for col,a,b in bands:
            d.rounded_rectangle([x0,y1-(y1-y0)*b,x1,y1-(y1-y0)*a],10,fill=col+(210,))
        lvl=0.72+0.05*t
        y=y1-(y1-y0)*lvl
        d.polygon([(250,y),(300,y-16),(300,y+16)],fill=hx(ACCENT))
        d.text((320,y-24),"4.62 m",font=font(52,True),fill=(255,255,255))
        d.text((322,y+36),"ALERT / ALERTA",font=font(24,True),fill=hx(ACCENT))
        for i in range(6):
            yy=y1-i*(y1-y0)/5
            d.line([(x0-22,yy),(x0,yy)],fill=(255,255,255,160),width=3)
            d.text((x0-58,yy-12),str(i),font=font(20),fill=(190,220,235))
        # wave
        import math
        pts=[(330+ i*4, 560+28*math.sin(i/7+t*6)) for i in range(85)]
        d.line(pts,fill=hx(ACCENT),width=6)
    elif hero=="map":
        import math
        pts=[(110,620),(230,520),(330,545),(430,420),(520,440),(610,300)]
        d.line(pts,fill=hx(ACCENT),width=16,joint="curve")
        d.line([(330,545),(300,380),(360,250)],fill=hx(ACCENT2),width=9,joint="curve")
        d.line([(520,440),(560,560),(650,600)],fill=hx(ACCENT2),width=9,joint="curve")
        places=[(110,620),(330,545),(430,420),(610,300),(360,250)]
        for i,(x,y) in enumerate(places):
            r=16+ (6 if i==2 else 0)+ int(3*t)
            d.ellipse([x-r,y-r,x+r,y+r],fill=hx(ACCENT2) if i%2 else hx(ACCENT),outline=(255,255,255),width=3)
        d.text((96,650),"MOUTH",font=font(20,True),fill=(210,245,230))
        d.text((540,240),"SOURCE",font=font(20,True),fill=(210,245,230))
    else:
        risks=[("FLOOD",(239,68,68)),("EROSION",(249,115,22)),("POLLUTION",(250,204,21)),("DROUGHT",(34,197,94))]
        for i,(lab,col) in enumerate(risks):
            x=90+(i%2)*300; y=230+(i//2)*210
            d.rounded_rectangle([x,y,x+270,y+170],24,fill=(255,255,255,18),outline=col+(220,),width=3)
            d.ellipse([x+24,y+24,x+74,y+74],fill=col)
            d.text((x+92,y+34),lab,font=font(24,True),fill=(255,255,255))
            v=[8.4,6.1,7.2,2.0][i]
            d.rounded_rectangle([x+24,y+105,x+246,y+128],12,fill=(255,255,255,35))
            d.rounded_rectangle([x+24,y+105,x+24+222*v/10*(0.85+0.15*t),y+128],12,fill=col)
            d.text((x+24,y+136),f"{v:.1f} / 10",font=font(22,True),fill=(230,245,255))
    # side cards
    cards=[('WORST REACH', 'Foz Serena'), ('MEAN RISK', '4.70 / 10'), ('HIGH+', '1')]
    for i,(lab,val) in enumerate(cards):
        y=180+i*132
        d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT))
        d.text((762,y+48),val,font=font(38,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
