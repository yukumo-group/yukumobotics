include <pack_sizes.scad>
use <pack_c.scad>
use <../backpack/enclosure_c.scad>
use <motion_c.scad>
part="shell"; // [shell,lid,backing,cheek,main,cranks,stabilizer,base,cap,flat,nut_fit,key_tool]
engrave=true; // recess the dafeiyu artwork
// Small coupon from a lid corner, including the side-entry M2 slot.
if(part=="nut_fit") translate([-34,0,9-case_depth]) rotate([90,0,0]) intersection(){
    translate(-pack_origin) shell();
    translate([26,case_depth-9,-2]) cube([19,9,14]);
}
if(part=="shell") translate([0,0,-pack_origin.y]) rotate([90,0,0]) shell();
// Print both. Their mating faces are flat on the bed; artwork and posts face up.
if(part=="lid" || part=="flat")
    translate([0,0,-backing_t]) rotate([90,0,0]) lid_sheet(engrave=engrave) lid_art();
if(part=="backing")
    translate([0,0,backing_t]) rotate([-90,0,0]) lid_sheet(backing=true);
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
// Print twice. Opposite offsets let two fingers operate the keys together.
if(part=="key_tool") linear_extrude(2.4) union(){
    hull() for(x=[1.2,26]) translate([x,0]) circle(r=1.2,$fn=24);
    hull(){
        translate([24,0]) circle(r=1.2,$fn=24);
        for(x=[32,46]) translate([x,4]) circle(r=5,$fn=32);
    }
}
