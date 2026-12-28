// Test from the side. Do not pass a closed collar over the head.
include <frame_sizes.scad>
$fn=96;
module collar(w,d){
    // Open U with a half-ellipse at the far end. Inside width w, depth d.
    module profile(extra){
        union(){
            translate([-w/2-extra,0]) square([w+2*extra,d/2]);
            translate([0,d/2]) scale([w/2+extra,d/2+extra]) circle(r=1);
        }
    }
    difference(){
        profile(2);
        profile(0);
        translate([-w/2,-3]) square([w,4]);
    }
}
linear_extrude(2){
    translate([35,1]) collar(neck_xy.x,neck_xy.y);
    // Right column, smallest first. Sizes are clear diameters.
    for(pair=[[22,14],[sleeve_bore,47],[leg_bore,85],[35,126]])
        translate([94,pair.y]) difference(){
            circle(d=pair.x+4);
            circle(d=pair.x);
        }
}
