// Rev.C enclosure in case coordinates. The adapter plates belong to each chassis.
include <dimensions_c.scad>
use <../chassis/geometry.scad>
$fn=32;

module case_face(y,depth,inset=0){
    r=4-inset;
    along_y(y,depth) hull() for(x=[-1,1],z=[-1,1])
        translate([x*(case_width/2-4),case_height/2+z*(case_height/2-4)]) circle(r=r);
}
module case_shell(){
    difference(){
        union(){
            difference(){
                case_face(0,case_depth);
                case_face(1.6,case_depth-1,1.6);
            }
            // The PCB sits on 9 mm spacers behind a 1.6 mm substrate.
            boss_depth=case_board.y-1-9-1.6;
            for(x=[-33.5,33.5],z=[6.5,64.5]){
                along_y(1,boss_depth) translate([x,z]) circle(d=8);
                translate([x-1.5,1,z<case_height/2?1:64]) cube([3,boss_depth,6]);
            }
        }
        for(x=[-33.5,33.5],z=[6.5,64.5])
            along_y(case_board.y-19.1,9) translate([x,z]) circle(d=1.8);
        for(s=[-1,1]) scale([s,1,1]){
            for(z=case_mount_z)
                along_x(37,10) translate([case_mount_y,z]) circle(d=2.5);
            for(z=[9,61]) translate([38,case_depth-6,z-2]) cube([6,2.5,4]);
        }
        // Side power input, USB, audio and bottom input.
        translate([38,case_board.y-3,31]) cube([6,32,14]);
        for(xw=[[-33,30],[5,10],[17,15]]) translate([xw.x,case_board.y-11,-2]) cube([xw.y,40,6]);
        translate([-2,case_board.y+2,68]) cube([35,27,5]);
        // PCA cable exit and front access for the return loom and radar.
        translate([-28,2,68]) cube([26,15,5]);
        for(x=[-22,10]) translate([x,-1,16]) cube([13,5,18]);
        for(x=[-20,-12,-4,4,12,20]) translate([x-1.5,-1,46]) cube([3,5,16]);
    }
}
module case_lid(hood=true) translate([0,case_depth,0]){
    difference(){
        union(){
            case_face(0,1.6);
            if(hood) along_y(1,6.1) translate([24,7]) square([10,28]);
        }
        if(hood) along_y(-1,6.5) translate([25.5,8.5]) square([7,25]);
        for(x=[-36,36],z=[9,61]) translate([x-1.25,-1,z-2]) cube([2.5,5,4]);
        for(x=[-30:5:30],h=[11,44]) if(h>33 || x<25) translate([x-1.2,-1,h]) cube([2.4,5,16]);
        along_y(-1,4) translate([7,35.2]) circle(d=7);
    }
}
