use <frame_parts.scad>
part="neck"; // [neck,arm,seat]
if(part=="neck") frame_neck();
if(part=="arm") translate([0,0,38.3]) rotate([0,90,0]) frame_arm();
if(part=="seat") rotate([90,0,0]) frame_seat();
