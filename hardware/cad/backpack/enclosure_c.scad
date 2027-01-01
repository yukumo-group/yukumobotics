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

// H3-H6. Two tapered pins locate the board without overconstraining four holes.
module board_corners(){
    for(s=[-1,1],t=[-1,1])
        translate([s*33.5,0,case_height/2+t*29]) children();
}
module case_shell(){
    // Port dimensions below are in component-side view (USB down).
    mirror([1,0,0]) difference(){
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
            board_corners() along_y(1,pcb_seat-1) circle(d=5.2);
            for(s=[-1,1]) translate([s*33.5,pcb_seat-.1,case_height/2-s*29])
                rotate([-90,0,0]){
                    cylinder(d=1.9,h=.9);
                    translate([0,0,.8]) cylinder(d1=1.9,d2=1.2,h=.6);
                }
        }
        // Only the cover takes nuts, all accessible from outside.
        for(s=[-1,1]) scale([s,1,1]){
            for(z=lid_screw_z) translate([lid_screw_x,case_depth,z]) nut_pocket(1.8);
            for(z=case_mount_z)
                along_x(37,10) translate([case_mount_y,z]) circle(d=2.5);
        }
        for(i=[-1,1],j=[-1,1])
            along_x(-case_width/2-1,4)
                translate([speaker_y+i*speaker_pitch.x/2,speaker_z+j*speaker_pitch.y/2])
                    circle(d=speaker_bore);
        // Bounded connector windows with continuous rails along the lid.
        translate([38,29,29.5]) cube([6,17,14]);
        // X start, Y start, width, depth: dual USB, J20, J8.
        for(w=[[-30.5,39,29,15],[4,22,11,13],[17,30,13,15]])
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
// Identical through cuts in both sheets. The uninterrupted land under the
// lettering is printed before the recessed contours, with no bridging.
module lid_sheet(backing=false,engrave=true){
    assert(face_t-engraving_depth >= .79 && backing_t >= .79);
    stop_length=case_depth-case_board.y-pcb_play;
    y=backing ? 0 : backing_t;
    t=backing ? backing_t : face_t;
    difference(){
        union(){
            case_face(y,t);
            lid_corners() along_y(y,t) circle(r=lid_pad_r);
            if(backing) board_corners() along_y(-stop_length,stop_length+.2) circle(d=4.6);
        }
        if(!backing && engrave && $children)
            along_y(lid_t-engraving_depth,engraving_depth+.2) mirror([1,0]) children();
        lid_corners() along_y(-1,lid_t+2) circle(d=2.6);
        // The upright MPU stays inside the closed cover.
        // X right as seen from the rear, Z up. One opening exposes both keys.
        mirror([1,0,0]) along_y(-1,lid_t+2){
            hull() for(x=[-17,-5],z=[25,38]) translate([x,z]) circle(r=2);
            for(x=[-18:6:18]) translate([x-1,5]) square([2,8]);
            hull() for(x=[-29,-3],z=[57,64]) translate([x,z]) circle(r=2);
            translate([7,35.2]) circle(d=7);
        }
    }
}
module case_lid(engrave=true,separation=0) translate([0,case_depth,0]){
    lid_sheet(backing=true);
    translate([0,separation,0]) lid_sheet(engrave=engrave) children();
}
