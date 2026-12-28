// Rev.C enclosure in case coordinates. The adapter plates belong to each chassis.
include <dimensions_c.scad>
use <../chassis/geometry.scad>
$fn=32;

module case_face(y,depth,inset=0){
    r=4-inset;
    along_y(y,depth) hull() for(x=[-1,1],z=[-1,1])
        translate([x*(case_width/2-4),case_height/2+z*(case_height/2-4)]) circle(r=r);
}
module lid_corners(){
    for(x=[-lid_screw_x,lid_screw_x],z=lid_screw_z)
        translate([x,0,z]) children();
}

// Local origin is the screw entry face. Slide the nut in from +X.
// The two angled flats at the closed end locate the threaded hole.
module nut_pocket(roof){
    along_y(-7,8) circle(d=screw_clearance);
    along_y(-roof-nut_slot_height,nut_slot_height)
        hull() for(x=[0,6]) translate([x,0])
            circle(r=nut_slot_width/sqrt(3),$fn=6);
}

module case_shell(){
    pcb_seat=case_board.y-9-1.6;
    difference(){
        union(){
            difference(){
                case_face(0,case_depth);
                case_face(1.6,case_depth-1,1.6);
            }
            // Ramp each rear boss out from the wall in the print direction.
            lid_corners(){
                hull(){
                    along_y(case_depth-12,.2)
                        circle(r=1);
                    along_y(case_depth-9,9) circle(r=lid_pad_r);
                }
            }
            // The PCB sits on 9 mm spacers behind a 1.6 mm substrate.
            boss_depth=pcb_seat-1;
            for(x=[-33.5,33.5],z=[6.5,64.5]){
                along_y(1,boss_depth) translate([x,z]) circle(d=8);
                translate([x-1.5,1,z<case_height/2?1:64]) cube([3,boss_depth,6]);
            }
        }
        // Load PCB nuts from the empty interior and lid nuts from outside.
        for(s=[-1,1]) scale([s,1,1]){
            for(z=[6.5,64.5]) translate([-33.5,pcb_seat,z]) nut_pocket(2.4);
            for(z=lid_screw_z) translate([lid_screw_x,case_depth,z]) nut_pocket(2);
            for(z=case_mount_z)
                along_x(37,10) translate([case_mount_y,z]) circle(d=2.5);
        }
        for(i=[-1,1],j=[-1,1])
            along_x(-case_width/2-1,4)
                translate([speaker_y+i*speaker_pitch.x/2,speaker_z+j*speaker_pitch.y/2])
                    circle(d=speaker_bore);
        // Bounded connector windows with continuous rails along the lid.
        translate([38,30,30.5]) cube([6,14,12]);
        // X start, Y start, width, depth: dual USB, J20, J8.
        for(w=[[-30,40,27,12],[4,23,11,11],[17,31,13,12]])
            translate([w.x,w.y,-1]) cube([w[2],w[3],4]);
        // Keep the ESP antenna and the MPR loom in separate roof openings.
        translate([-31,38,68]) cube([30,12,5]);
        translate([0.5,38,68]) cube([29.5,15,5]);
        // Speaker cable enters behind the unit before the PCB is installed.
        translate([-case_width/2-1,speaker_y-5,speaker_z-4]) cube([4,10,8]);
        // CH0..15, plus one loom slot on either side (case X/Z).
        for(w=[[-15,12,14,46],[-37.5,11,8,49],[10,15,8,42]])
            along_y(-1,4) hull()
                for(x=[w.x+1,w.x+w[2]-1],z=[w.y+1,w.y+w[3]-1])
                    translate([x,z]) circle(r=1);
    }
}
module case_lid(imu_open=true,engrave=true) translate([0,case_depth,0]){
    difference(){
        union(){
            case_face(0,1.6);
            lid_corners() along_y(0,1.6) circle(r=lid_pad_r);
        }
        // Artwork is supplied in outside view, with Z up.
        if(engrave && $children) along_y(1.2,.6) mirror([1,0]) children();

        if(imu_open) along_y(-1,4) translate([25.5,8.5]) square([7,25]);
        lid_corners() along_y(-1,4) circle(d=2.5);
        // Short vents below, continuous relief opposite the antenna above.
        for(x=[-18:6:18]) translate([x-1,-1,13]) cube([2,5,10]);
        along_y(-1,4) hull() for(x=[-29,-3],z=[57,64]) translate([x,z]) circle(r=2);
        along_y(-1,4) translate([7,35.2]) circle(d=7);
    }
}
