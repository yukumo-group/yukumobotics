include <pack_sizes.scad>
use <pack_c.scad>
use <motion_c.scad>
part="shell"; // [shell,lid,cheek,main,cranks,stabilizer,base,cap,flat,nut_fit]
engrave=true; // recess the dafeiyu artwork on either lid
// Actual right-hand corners, clipped below the nut seats and laid flat.
if(part=="nut_fit") for(i=[0,1]){
    start=i?case_depth-9:case_board.y-9-1.6-9;
    translate([i*24-34,0,-start]) rotate([90,0,0]) intersection(){
        translate(-pack_origin) shell();
        translate([26,start,-2]) cube([19,9,14]);
    }
}
if(part=="shell") translate([0,0,-pack_origin.y]) rotate([90,0,0]) shell();
if(part=="lid") translate([0,0,-pack_origin.y-case_depth]) rotate([90,0,0]) lid(true,engrave);
if(part=="cheek") translate([0,0,44.5]) rotate([0,90,0]) cheek();
if(part=="main") frame_main();
use <../chassis/bounce_bracket.scad>
if(part=="cranks"){
    include <../chassis/params.scad>
    // Keep the horn recesses and counterbores facing up.
    translate([0,41,bounce_size.z]) rotate([180,0,0]){
        bounce_bracket();
        translate([0,41,0]) mirror([0,1,0]) bounce_bracket();
    }
}
use <../chassis/side_stabilizer.scad>
if(part=="stabilizer") rotate([90,0,0]) side_stabilizer();
use <power_base.scad>
use <frame_parts.scad>
if(part=="base") union(){
    translate([-51.045,15,0]) rotate([90,0,0]) frame_seat();
    power_base();
}
if(part=="cap") cuff_half(true);
if(part=="flat") translate([0,0,-pack_origin.y-case_depth]) rotate([90,0,0]) lid(false,engrave);
