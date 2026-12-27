// Replacement for the stock rear cover. World coordinates, +Y faces away
// from plush. Two identical cheeks share the original six side screw axes.
use <geometry.scad>
include <pack_sizes.scad>
$fn=32;
module side_hole(y,z,d=2.5){
    along_x(37,10) translate([y,z]) circle(d=d);
}
module cheek(){
    difference(){
        along_x(41.5,3) hull() for(p=[[-1.7,71.7],[-1.7,91.7],[26.3,91.7],[mount_y,109],[mount_y,79]])
            translate(p) circle(d=9);
        for(p=[[-1.7,71.7],[-1.7,91.7],[26.3,91.7]]) side_hole(p.x,p.y,3);
        for(z=[79,109]) side_hole(mount_y,z);
        // Clear the tips of the two SG90 ears.
        translate([41,1.8,74]) cube([1.2,4,14]);
        along_x(41,4) hull() for(p=[[10,80],[36,80]]) translate(p) circle(d=8);
    }
}
module cheeks(){cheek();mirror([1,0,0]) cheek();}
module round_face(y,depth,w,h,r){
    along_y(y,depth) hull() for(x=[-1,1],z=[-1,1])
        translate([x*(w/2-r),102.5+z*(h/2-r)]) circle(r=r);
}
module shell() translate([0,0,3]){
    difference(){
        union(){
            difference(){
                round_face(31,lid_y-31,83,71,4);
                round_face(32.6,lid_y-32,79.8,67.8,2.4);
            }
            // Stiffened corner bosses. M2 pilot depth 8.5, verify on coupon.
            for(x=[-33.5,33.5],z=[73.5,131.5]){
                along_y(32,board_y-42.6) translate([x,z]) circle(d=8);
                translate([x-1.5,32,z<100?68:131]) cube([3,board_y-42.6,6]);
            }
        }
        for(x=[-33.5,33.5],z=[73.5,131.5])
            along_y(board_y-19.1,9) translate([x,z]) circle(d=1.8);
        for(s=[-1,1]) scale([s,1,1]){
            for(z=[76,106]) side_hole(mount_y,z);
            for(z=[76,128]) translate([38,lid_y-6,z-2]) cube([6,2.5,4]);
        }
        // Outward side power input, USB, audio and bottom input.
        translate([38,board_y-3,98]) cube([6,32,14]);
        for(xw=[[-33,30],[5,10],[17,15]]) translate([xw.x,board_y-11,65]) cube([xw.y,40,6]);
        translate([-2,board_y+2,135]) cube([35,27,5]);
        // Top exit over the far end of the PCA, clear of the corner post.
        translate([-28,33,135]) cube([26,15,5]);
        // Front wall access for the return loom and radar leads.
        for(x=[-22,10]) translate([x,30,83]) cube([13,5,18]);
        for(x=[-20,-12,-4,4,12,20]) translate([x-1.5,30,113]) cube([3,5,16]);
    }
}
module lid(hood=true) translate([0,lid_y-98,3]){
    difference(){
        union(){
            round_face(98,1.6,83,71,4);
            if(hood) along_y(99,6.1) translate([24,74]) square([10,28]);
        }
        if(hood) along_y(97,6.5) translate([25.5,75.5]) square([7,25]);
        for(x=[-36,36],z=[76,128]) translate([x-1.25,97,z-2]) cube([2.5,5,4]);
        for(x=[-30:5:30],h=[78,111]) if(h>100 || x<25) translate([x-1.2,97,h]) cube([2.4,5,16]);
        along_y(97,4) translate([7,102.2]) circle(d=7);
    }
}
