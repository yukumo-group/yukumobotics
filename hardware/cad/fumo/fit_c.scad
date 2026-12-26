include <stand_parts.scad>
part="plate"; // [plate,frame,tray]
if(part!="tray") translate([2,2,0]) fit_frame();
if(part!="frame") translate([0,part=="plate"?75:0,0]) cradle();
