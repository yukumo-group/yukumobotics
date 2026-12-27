import pcbnew as k,os
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor
for n,s in [('R','Regular'),('B','Demibold')]:pdfmetrics.registerFont(TTFont(n,os.path.expanduser('~/.local/share/fonts/misans/MiSans-'+s+'.ttf')))
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
b=k.LoadBoard('YB_Carrier_A.kicad_pcb')
c=Canvas('RevC-fit-1to1.pdf',pagesize=(210*mm,297*mm));c.setTitle('YukumoBotics Carrier A Rev.C / 1:1 对孔纸样')
c.scale(mm,mm)
ink='#132c40';teal='#006e72';grey='#8396a1'
def txt(x,y,t,h=3,col=ink,f='R',mid=False):
 c.setFillColor(HexColor(col));c.setFont(f,h);(c.drawCentredString if mid else c.drawString)(x,297-y,t)
def pen(col,w=.2):c.setStrokeColor(HexColor(col));c.setLineWidth(w)
def line(x,y,u,v):c.line(x,297-y,u,297-v)
txt(17,17,'YUKUMOBOTICS     /     CARRIER A     +     ESP32-S3',3,teal,'B')
txt(164,17,'REV.C    /    74 × 65 mm',3,teal,'B')
txt(17,30,'首板对孔纸样',7,ink,'B')
txt(17,40,'A4 纵向，选择「实际大小 / 100%」，关闭适应页面。先量两条标尺，再将模块放到对应面上。',3.35)
for back,X in [(False,21),(True,115)]:
 Y=59
 txt(X,53,('B   背面   /   已左右镜像' if back else 'A   正面   /   双 USB 朝下'),3.65,ink,'B')
 def xy(pt):
  x,y=k.ToMM(pt);return X+(174-x if back else x-100),Y+y-70
 pen(ink,.27)
 for d in b.GetDrawings():
  if d.GetLayer()==k.Edge_Cuts:line(*xy(d.GetStart()),*xy(d.GetEnd()))
 pen(teal,.17);c.setDash([1,.7],0)
 for x,y,w,h in ([(40.5,2,25,61.5)] if back else [(7.03,4.16,27.94,59.34),(37,4.2,30,20),(37,42.6,18,18)]):
  c.rect(X+x,297-Y-y-h,w,h)
 c.setDash([])
 for fp in b.GetFootprints():
  r=fp.GetReference();hole=r.startswith('H')
  for pad in fp.Pads():
   dia=k.ToMM(pad.GetDrillSize().x)
   if not dia:continue
   x,y=xy(pad.GetPosition());active=hole or fp.IsFlipped()==back
   pen(ink if active else '#b9c2c8',.16 if active else .1)
   c.circle(x,297-y,dia/2)
   if pad.GetNumber()=='1' and active:c.rect(x-.83,297-y-.83,1.66,1.66)
   if hole:line(x-.5,y,x+.5,y);line(x,y-.5,x,y+.5)
 for x,y,t in ([(53,29,'PCA9685'),(53,34,'H7 / H8 ↑'),(53,58,'J5'),(28,54,'J20'),(11,24,'J13 焊线')] if back else [(21,30,'ESP32-S3'),(21,35,'25.40'),(52,15,'J3  MPR121'),(44,33,'J6'),(46,51,'J7  AMP'),(21,59,'USB ↓')]):
  txt(X+x,Y+y,t,2.45,teal,'B',True)
 txt(X+37,131,'74 mm',3,teal,'B',True)
txt(17,141,'深色圈为本面插装孔，方框标出第 1 脚，浅色圈为另一面的孔。虚线为模块估算外框。',3)
pen(teal,.3);line(17,148,193,148)
txt(17,159,'实物核对    /    单位 mm',4.6,ink,'B')
rows=[('触摸板 J3','6P 与 12P 中心距 17.78，两排居中。两侧应同时自然落孔，检查 E0 在右上。'),('舵机板 J5','背面看，GND 在右。H7/H8 孔距 19.50，孔心到排针中心线 56.93。'),('功放 J7','VIN 在左，端子向下。孔距 13，孔心距排针中心线 13.60。'),('主控与麦克风','双排 22 针，排距 25.40，首末跨距 53.34。J6 排距 8，沿排节距 2.54。'),('接口与固定','J8/J13 节距 2.50，J20 为 2.00。四角孔距 67 × 58，孔径 2.50。')]
for i,(a,t) in enumerate(rows):
 y=172+13*i;pen(grey,.15);c.rect(17,297-y,3,3);txt(24,y,a,3.25,ink,'B');txt(58,y,t,3.08);line(17,y+4,193,y+4)
txt(17,243,'打印校准',4,ink,'B');pen(ink,.25);line(18,259,118,259);line(188,233,188,283)
for i in range(11):line(18+10*i,259,18+10*i,259-(5 if i%5==0 else 2))
for i in range(6):line(188,233+i*10,183,233+i*10)
txt(18,266,'0');txt(66,266,'50');txt(111,266,'100 mm');txt(164,259,'50 mm',3.2,teal,'B')
txt(17,282,'仅用于核对平面孔位。插头高度、焊脚、天线净空和线束弯折需另做实物检查。',3,teal)
c.showPage();c.save()
