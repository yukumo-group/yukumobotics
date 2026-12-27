"""Historical USB-only design. Never write the active Rev.A schematic."""

from pathlib import Path
import re,uuid
uid=lambda:str(uuid.uuid4())
root=uid();libs={};items=[];add=items.append
def fx(s=1.27,j=''):
 return f'(effects (font (size {s} {s})) {j})'
def note(x,y,t,s=1.4):
 add(f'(text "{t}" (exclude_from_sim no)(at {x} {y} 0){fx(s,"(justify left bottom)")}(uuid {uid()}))')
def line(x,y,x2,y2):
 add(f'(polyline (pts(xy {x} {y})(xy {x2} {y2}))(stroke(width 0.35)(type default))(fill(type none))(uuid {uid()}))')
def sym(ref,val,x,y,nets,kind=None):
 x=round(x/1.27)*1.27;y=round(y/1.27)*1.27
 n=len(nets);lib='Device' if kind else 'Connector_Generic';name=kind or f'Conn_01x{n:02}';lid=lib+':'+name
 if lid not in libs:
  s=Path('/usr/share/kicad/symbols/'+lib+'.kicad_sym').read_text()
  a=s.index('\n\t(symbol "'+name+'"');b=s.find('\n\t(symbol "',a+1)
  libs[lid]=s[a:b].replace('(symbol "'+name+'"','(symbol "'+lid+'"',1)
 pins=re.findall(r'\(pin passive \w+\s+\(at ([-.\d]+) ([-.\d]+) \d+\).*?\(number "(\d+)"',libs[lid],re.S)
 assert len(pins)==n,(name,pins)
 fp=f'Connector_PinHeader_2.54mm:PinHeader_1x{n:02}_P2.54mm_Vertical'
 if ref in ['J1','J2']:fp=fp.replace('Header','Socket')
 if kind:fp={'C':'Capacitor_SMD:C_0805_2012Metric','R':'Resistor_SMD:R_0805_2012Metric','D_Schottky':'Diode_SMD:D_SMA','Fuse':'Fuse:Fuse_1206_3216Metric'}[kind]
 props=''
 for i,t in enumerate([ref,val]):
  xx,yy=(x+3.81,y-1.27+i*2.54) if kind else (x+3.81,y-float(pins[0][1])+i*2.54)
  props+=f'(property "{["Reference","Value"][i]}" "{t}" (at {xx} {yy} 0){fx(1.27,"(justify left)")})'
 props+=f'(property "Footprint" "{fp}" (at {x} {y} 0)(effects(font(size 1 1))(hide yes)))'
 for dx,dy,k in pins:
  a,b=round(x+float(dx),3),round(y-float(dy),3);net=nets[int(k)-1]
  props+=f'(pin "{k}" (uuid {uid()}))'
  if net=='-':
   add(f'(no_connect(at {a} {b})(uuid {uid()}))');continue
  c,d=(a,round(b+(-3.81 if b<y else 3.81),3)) if kind and float(dx)==0 else (round(a-5.08,3) if float(dx)<0 else round(a+5.08,3),b) if kind else (round(a-16.51,3),b)
  add(f'(wire(pts(xy {a} {b})(xy {c} {d}))(stroke(width 0)(type default))(uuid {uid()}))')
  add(f'(label "{net}"(at {c} {d} 0){fx(1.1,"(justify left bottom)")}(uuid {uid()}))')
 add(f'(symbol(lib_id "{lid}")(at {x} {y} 0)(unit 1)(exclude_from_sim no)(in_bom yes)(on_board yes)(dnp {"yes" if "DNP" in val else "no"})(uuid {uid()}){props}(instances(project "YB_Carrier_A"(path "/{root}"(reference "{ref}")(unit 1)))))')
def j(i,v,x,y,n):sym('J'+str(i),v,x*1.27,y*1.27,n.split())
note(16,20,'YUKUMOBOTICS    /    YB_Carrier_A      +      ESP32-S3',2.6)
note(215,20,'REV A     /     CARRIER     /     DRAFT',1.7)
for x,t in [(16,'01    DEVKIT   /   2 x 22'),(126,'02    I2C   /   3V3'),(211,'03    I2S   /   AUDIO')]:
 line(x,25,{16:120,126:205,211:280}[x],25);note(x,32,t,1.8)
j(1,'S3 LEFT',32,52,'3V3 3V3 - SDA SCL TOUCH_IRQ AMP_BCLK MIC_SCK MIC_WS AMP_DIN MIC_SD AMP_LRC - - PCA_OE IMU_INT - - - - - GND')
j(2,'S3 RIGHT',74,52,'GND - - - - - - - - - - - - - - - - - - - GND GND')
note(16,102,'Top view   /   antenna up   /   USB down   /   pin 1 at antenna end')
note(16,108,'Verify row spacing and pinout against the actual dual-USB board.')
j(3,'MPR121   /   0x5A',119,35,'3V3 TOUCH_IRQ SCL SDA GND GND')
j(4,'GY-521   /   BODY',119,55,'3V3 GND SCL SDA - - GND IMU_INT')
j(5,'PCA9685   /   EXT',119,76,'GND PCA_OE SCL SDA 3V3 -')
note(126,109,'J5.6   V+ isolated    /    OE high disables outputs')
j(6,'INMP441',185,35,'GND 3V3 MIC_SD GND MIC_WS MIC_SCK')
j(7,'MAX98357A',185,55,'AMP_LRC AMP_BCLK AMP_DIN - - GND LOGIC_5V')
j(8,'5V REG IN',185,73,'REG_5V_IN GND')
note(211,107,'DEVKIT POWER = USB ONLY; J1.21 NC')
for x,t,end in [(16,'04    BUS BIAS   /   FIT R1-R2 ONLY IF NEEDED',126),(132,'05    BYPASS',203),(209,'06    POWER RULES',280)]:
 line(x,115,end,115);note(x,122,t,1.65)
for i,(net,v) in enumerate([('SDA','4k7 DNP'),('SCL','4k7 DNP'),('PCA_OE','2k2')]):
 sym('R'+str(i+1),v,(17+i*28)*1.27,109*1.27,['3V3',net],'R')
for i,(net,v) in enumerate([('3V3','100n'),('LOGIC_5V','10u / 10V')]):
 sym('C'+str(i+1),v,(109+i*24)*1.27,109*1.27,[net,'GND'],'C')
for i,t in enumerate(['J8   Regulated logic supply only.','No external feed to DEVKIT 5V pin.','UBEC   Direct to external servo rail.','Common GND   /   no servo load on J5.','J8 requires a separate regulated 5V source.']):note(209,130+i*6,t,1.28)
line(16,158,201,158)
for i,t in enumerate(['GPIO     4 SDA    /    5 SCL    /    6 TOUCH_IRQ    /    9 PCA_OE    /    10 IMU_INT','I2S RX    15 SCK    16 WS    18 SD         I2S TX    7 BCLK    8 LRC    17 DIN','J3 ADD = GND     |     J4 AD0 = GND     |     J6 L/R = GND     |     J7 GAIN and SD use module defaults']):note(16,165+i*6,t,1.35)
line(286,25,400,25)
note(286,32,'07    INPUT PROTECTION / LOCAL BYPASS',1.8)
sym('F1','1A HOLD / PTC TBD',310,50,['REG_5V_IN','FUSED_5V'],'Fuse')
sym('D1','SS34',355,50,['LOGIC_5V','FUSED_5V'],'D_Schottky')
note(286,70,'D1 blocks reverse input. Verify voltage drop at audio load.')
sym('C3','100n / J7',310,88,['LOGIC_5V','GND'],'C')
sym('C4','100u / 10V / J7',355,88,['LOGIC_5V','GND'],'C')
sym('C5','100n / J3',310,118,['3V3','GND'],'C')
sym('C6','100n / J4',355,118,['3V3','GND'],'C')
sym('C7','100n / J5',310,148,['3V3','GND'],'C')
sym('C8','100n / J6',355,148,['3V3','GND'],'C')
note(286,170,'Connectors: internal harnesses only; no hot plugging.')
note(286,176,'ESD parts and fuse exact MPN pending electrical review.')
out = Path(__file__).resolve().with_name('YB_Carrier_A-legacy.kicad_sch')
out.write_text(f'(kicad_sch(version 20250114)(generator "eeschema")(uuid {root})(paper "A3")(title_block(title "YB_Carrier_A   /   ESP32-S3 carrier")(date "2026-12-20")(rev "A")(company "YukumoBotics   -   Interface prototype"))(lib_symbols '+''.join(libs.values())+')'+'\n'.join(items)+'(sheet_instances(path "/"(page "1"))))')
