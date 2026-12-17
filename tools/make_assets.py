#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic, fictional demo)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
ROOT=Path(__file__).resolve().parent.parent; ASSETS=ROOT/"assets"
BG=(18, 10, 36); PANEL=(34, 21, 69); ACC=(167, 139, 250); ACC2=(244, 114, 182)
TEXT=(247,242,233); MUTED=(205,192,170)
HERO=[('Ana the Baker', 'person'), ('Old Mill', 'place'), ('Flood of 1912', 'event'), ('Railway Union', 'group'), ('River Trade', 'theme')]; METRICS=['Entities', 'Connections', 'Hubs', 'Isolated curiosities']; VALUES=['11', '12', '2', '1']
def font(s,b=False):
    for name in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if Path(name).exists(): return ImageFont.truetype(name,s)
    return ImageFont.load_default()
def frame(W,H,step=99):
    img=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(img,"RGBA"); s=W/1200
    d.ellipse([W*0.62,-H*0.45,W*1.15,H*0.25],fill=ACC+(42,))
    d.rounded_rectangle([40*s,36*s,300*s,74*s],19*s,outline=ACC,width=max(2,int(2*s)))
    d.text((58*s,46*s),"local only · 127.0.0.1",font=font(int(20*s),True),fill=ACC)
    for i,L in enumerate(["EN","PT","ES"]):
        x=W-250*s+i*72*s; d.rounded_rectangle([x,36*s,x+60*s,74*s],19*s,fill=ACC if L=="EN" else PANEL)
        d.text((x+16*s,46*s),L,font=font(int(20*s),True),fill=(20,14,6) if L=="EN" else TEXT)
    d.text((40*s,92*s),"ARA 1303",font=font(int(54*s),True),fill=TEXT)
    d.text((40*s,156*s),'Local History Explorer',font=font(int(38*s),True),fill=ACC)
    d.text((40*s,208*s),'Discover connections and curiosities hiding in local history.',font=font(int(22*s)),fill=MUTED)
    layout='network'; y0=258*s; hh=210*s
    d.rounded_rectangle([40*s,y0,W-40*s,y0+hh],24*s,fill=PANEL+(235,),outline=(255,255,255,50))
    if layout=="route":
        pts=[(110+i*245,150 if i%2 else 60) for i in range(5)]
        d.line([(40*s+p[0]*s,y0+p[1]*s) for p in pts],fill=ACC,width=max(3,int(5*s)))
        for i,(p,h) in enumerate(zip(pts,HERO)):
            if i>step: break
            x,y=40*s+p[0]*s,y0+p[1]*s; d.ellipse([x-16*s,y-16*s,x+16*s,y+16*s],fill=ACC2 if i%2 else ACC)
            d.text((x-70*s,y+26*s),h[0],font=font(int(19*s),True),fill=TEXT); d.text((x-70*s,y+52*s),h[1],font=font(int(18*s)),fill=MUTED)
    elif layout=="drawers":
        for i,h in enumerate(HERO):
            x=64*s+i*222*s; d.rounded_rectangle([x,y0+34*s,x+198*s,y0+176*s],12*s,outline=ACC,width=max(2,int(3*s)))
            d.rounded_rectangle([x+66*s,y0+52*s,x+132*s,y0+68*s],8*s,outline=ACC2,width=max(2,int(3*s)))
            d.text((x+18*s,y0+96*s),h[0],font=font(int(20*s),True),fill=TEXT); d.text((x+18*s,y0+126*s),h[1],font=font(int(18*s)),fill=MUTED)
    elif layout=="network":
        pos=[(150,118),(420,52),(700,132),(960,66),(560,158)]
        for i in range(5):
            p,q=pos[i],pos[(i+1)%5]; d.line([40*s+p[0]*s,y0+p[1]*s,40*s+q[0]*s,y0+q[1]*s],fill=ACC,width=max(2,int(3*s)))
        for i,(p,h) in enumerate(zip(pos,HERO)):
            x,y=40*s+p[0]*s,y0+p[1]*s; r=(34 if i<=step else 20)*s
            d.ellipse([x-r,y-r,x+r,y+r],fill=PANEL,outline=ACC,width=max(2,int(3*s)))
            d.text((x-72*s,y+r+8*s),h[0],font=font(int(18*s),True),fill=TEXT)
    else:
        for i,h in enumerate(HERO):
            x=40*s+i*224*s; d.rectangle([x,y0+10*s,x+220*s,y0+200*s],fill=(255,255,255,14),outline=(0,0,0,90))
            d.text((x+18*s,y0+34*s),h[0],font=font(int(20*s),True),fill=TEXT)
            d.text((x+18*s,y0+78*s),h[1],font=font(int(44*s),True),fill=ACC2)
    y=y0+hh+24*s
    for i,(m,v) in enumerate(zip(METRICS,VALUES)):
        x=40*s+i*282*s; d.rounded_rectangle([x,y,x+262*s,y+118*s],20*s,fill=PANEL+(235,),outline=(255,255,255,45))
        d.text((x+18*s,y+16*s),m[:30],font=font(int(17*s)),fill=MUTED)
        d.text((x+18*s,y+46*s),str(v),font=font(int(42*s),True),fill=ACC)
    pw=(W-80*s)*min(step,5)/5  # progress
    d.rounded_rectangle([40*s,H-58*s,W-40*s,H-50*s],4*s,fill=(255,255,255,36))
    d.rounded_rectangle([40*s,H-58*s,40*s+pw,H-50*s],4*s,fill=ACC)
    d.text((40*s,H-42*s),"127.0.0.1:13030 · no telemetry · EN / PT / ES",font=font(int(19*s)),fill=MUTED)
    return img
def main():
    ASSETS.mkdir(exist_ok=True)
    frame(1200,750).save(ASSETS/"print.png")
    frames=[frame(900,563,step=i%6) for i in range(12)]
    frames[0].save(ASSETS/"demo.gif",save_all=True,append_images=frames[1:],duration=260,loop=0)
    print("assets/print.png assets/demo.gif")
if __name__=="__main__": main()
