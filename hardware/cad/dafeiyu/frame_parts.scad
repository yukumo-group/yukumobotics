// Adapted from JaviLacking, Fumobotics Chassis V2.0, CC BY-NC-SA.
// Local frames match neck_bracket, arm_bracket and lower_plate respectively.
include <frame_sizes.scad>
use <../chassis/geometry.scad>
use <../chassis/lower_plate.scad>
$fn=64;
module frame_neck(){
    // Flat print, 44 mm mount pitch. Keep screwdriver path open above feet.
    w=neck_xy.x/2; h=neck_xy.y/2;
    translate([26.2,0,0]) difference(){
        union(){
            for(s=[-1,1]) scale([s,1,1]){
                translate([18.8,0,0]) cube([7.4,3.8,9]);
                hull(){
                    translate([24,4.3,0]) cylinder(r=1.8,h=9);
                    translate([w+1.6,11,0]) cylinder(r=1.6,h=9);
                }
                translate([w,11,0]) cube([3.2,h-10,9]);
            }
            translate([0,h,0]) linear_extrude(9) intersection(){
                difference(){
                    scale([w+3.2,h+3.2]) circle(r=1);
                    scale([w,h]) circle(r=1);
                }
                translate([-w-4,0]) square([2*w+8,h+4]);
            }
        }
        for(s=[-1,1]) translate([s*22,-.1,4]) rotate([-90,0,0]){
            cylinder(d=3.8,h=4.1);
            translate([0,0,3.9]) cylinder(d=6,h=60);
        }
    }
}
module frame_arm(){
    // Axis stays parallel to local X. Keep the stock horn recess and bore.
    difference(){
        union(){
            linear_extrude(7.6) hull() for(x=[4.6,33.8]) translate([x,13.6]) circle(r=4.5);
            translate([29.3,9.1,6]) cube([9,9,6]);
            along_x(29.3,9) translate([13.6,28]) circle(d=sleeve_bore+7);
        }
        along_x(29.2,9.2) translate([13.6,28]) circle(d=sleeve_bore);
        horn_cut([4.6,13.6],arm_slot_depth);
        translate([4.6,13.6,-.1]) cylinder(h=8,d=5);
    }
}
// Each cap and lower saddle share the same two M2 through holes.
module cuff_half(top){
    r=leg_bore/2;
    difference(){
        union(){
            linear_extrude(14) difference(){
                if(top) intersection(){
                    circle(r=r+3);
                    translate([-r-4,0]) square([2*r+8,r+4]);
                }
                else translate([-r-3,-r-4]) square([2*r+6,r+4]);
                circle(r=r);
            }
            for(d=[-1,1]) scale([d,1,1])
                translate([r+1,top?0:-5,0]) cube([8,5,14]);
            // Printable 45 degree ribs at the ends, open centre for the nut.
            if(!top) for(d=[-1,1],z=[0,11.5]) scale([d,1,1])
                translate([r+2,-5,z]) linear_extrude(2.5) polygon([[0,-7],[7,0],[0,0]]);
        }
        for(d=[-1,1]) translate([d*(r+5.5),-6,7])
            rotate([-90,0,0]) cylinder(d=2.6,h=12);
    }
}
module frame_seat(caps=false){
    // Retain original ball bores, nut slots and stabilizer interfaces.
    mid=51.045;
    p=leg_center(cuff_t);
    a=asin(leg_side/leg_length);
    r=leg_bore/2;
    module at_leg(){
        translate([mid-p.x,0,15-p.y]) rotate([0,-a,0]) children();
    }
    union(){
        intersection(){
            lower_plate();
            translate([0,-1,-1]) cube([103,40,27]);
        }
        paired(2*mid){
            hull(){
                translate([mid-25,0,24]) cube([25,2.4,2]);
                at_leg() translate([-r-2,0,-6]) cube([2*r+4,2.4,12]);
            }
            // Low forward contact pads. Keep the cuff behind the shoe.
            if(toe_extension>0) at_leg() difference(){
                hull() for(x=[-11,11],z=[4,7+toe_extension-3])
                    along_y(0,2.4) translate([x,z]) circle(r=3);
                if(toe_extension>=18) for(x=[-9,9])
                    translate([x-1,-1,7+toe_extension-13]) cube([2,5,8]);
            }
            at_leg() translate([0,r+4,-7]){
                cuff_half(false);
                if(caps) color("#ed9261") cuff_half(true);
            }
        }
    }
}
