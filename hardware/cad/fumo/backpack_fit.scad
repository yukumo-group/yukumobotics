// Rev.B fit study. No printable enclosure. Original shell by JaviLacking,
// Fumobotics Chassis V2.0, CC BY-NC-SA. See rev-b/README.md for assumptions.
include <../../kicad/rev-b/carrier.scad>
use <back_cover_electronics.scad>

// All unmeasured thicknesses and connector clearances are editable estimates.
explode = 0; // [0:5:60]
show_cover = true;
show_power = true;
show_access = true;
battery_t = 16;
ubec_t = 12;
socket_h = 9;
tail = 2;
pca_plug_h = 18;
screw_head_h = 2;
pcb_t = 1.6;
$fn = 32;

module at_pad(p, z=0) {
    translate([p.x,p.y,z]) children();
}

module body(box,z,h,c) {
    color(c) translate([box.x,box.y,z]) cube([box[2],box[3],h]);
}

module socket(p,n,horizontal=false) {
    color("#262c36") at_pad(p) rotate([0,0,horizontal ? -90 : 0])
        translate([-1.25,-1.25,0]) cube([2.5,n*2.54-0.04,socket_h]);
}

module lead(a,b,c) {
    color(c) hull() for(p=[a,b]) translate(p) sphere(r=0.8);
}

module carrier() {
    assert(socket_h>tail && socket_h>screw_head_h, "Check J3/J6/J7 tails and PCA screws");
    color("#1c7561") translate([0,0,-pcb_t]) linear_extrude(pcb_t,convexity=10)
        difference() {
            polygon(pcb_outline);
            for(p=pcb_holes) translate(p) circle(d=2.5);
        }
    for(p=pcb_holes) color("silver") {
        at_pad(p,-pcb_t-socket_h) cylinder(d=4.5,h=socket_h);
        at_pad(p) cylinder(d=4.6,h=screw_head_h);
    }
    socket(J1,22);
    socket(J2,22);
    socket(J4,8);
    for(p=[J9,J10]) socket(p,5);
    socket(J11,6);
    for(row=[[J3,6],[J6,3],[J6+[0,8],3],[J7,7]]) {
        socket(row[0],row[1],true);
        for(i=[0:row[1]-1]) color("silver")
            at_pad(row[0]+[i*2.54,0],-pcb_t-tail) cylinder(d=0.65,h=tail);
    }
    for(p=[JP1,JP2]) socket(p,2);
    color("ivory") {
        at_pad(J8) translate([-2.45,-2.3,0]) cube([7.4,11.5,7]);
        at_pad(J13) translate([-2.3,-4.95,0]) cube([11.5,7.4,7]);
    }
    front_z=socket_h+explode/3;
    body(body_ESP32,front_z,1.6,"#23354a");
    color("silver") translate([10,10,front_z+1.6]) cube([17,19,3]);
    for(x=[7.5,20.5]) color("silver")
        translate([x,55,front_z+1.6]) cube([9,7,3.4]);
    body(body_MPR121,front_z,2,"#714aba");
    body(body_GY_521,front_z,15.5,"#3488dc");
    body(body_AMP,front_z,6,"#ab63ba");
    color("#243644") translate([body_MIC.x+7,body_MIC.y+7,front_z]) cylinder(d=14,h=2);
    rear_z=-pcb_t-socket_h-explode/3;
    translate([0,0,-pcb_t]) mirror([0,0,1]) socket(J5,6,true);
    body(body_PCA,rear_z-1.6,1.6,"#2879b4");
    body([body_PCA.x+1,12,8,42],rear_z-8.6,7,"#353847");
    // Long edge midpoint. Colour denotes the supply net only. Verify which
    // terminal is positive on the physical module before attaching wires.
    for(i=[0,1]) let(y=body_PCA.y+body_PCA[3]/2+(0.5-i)*3.5)
        lead([J14.x,J14.y-i*3.5,-pcb_t],[body_PCA.x+24,y,rear_z-1.6],
             i==0 ? "#232323" : "#ec5942");
    if(show_access) color("#ffa728",0.28) {
        translate([7,62,front_z]) cube([23,27,7]);
        at_pad(J13) translate([9.2,-5,0]) cube([17,8,8]);
        at_pad(J8) translate([-2.5,9.2,0]) cube([8,17,8]);
        body_clear=rear_z-1.6-pca_plug_h;
        translate([body_PCA.x+1,12,body_clear]) cube([8,42,pca_plug_h-7]);
    }
}

// Battery and UBEC share the inboard plane, antenna above them.
// The PCB front looks away from the original cover. Y is the stack direction.
power_y=55.6+3+explode;
board_y=power_y+max(battery_t,ubec_t)+3+pcb_t+socket_h+1.6+pca_plug_h+explode;
if(show_cover) color("#c5d1d7") back_cover_electronics();
if(show_power) {
    color("#586275") translate([9.2,power_y,2]) cube([70,battery_t,40]);
    color("#d78837") translate([21.7,power_y,45]) cube([45,ubec_t,20.5]);
}
for(x=[1,67.4]) color("#449292") translate([x,power_y,69]) cube([20,2,20]);
translate([7.2,board_y,81]) rotate([-90,0,0]) carrier();
