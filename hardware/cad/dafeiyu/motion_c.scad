// World axes X right, Y aft, Z up. Nominal dimensions in mm.
// SG90 envelope https://towerpro.com.tw/product/sg90-analog/
// Measured A, B, C and LEGO dimensions. Ear thickness and glue gap are estimates.
use <../chassis/bounce_bracket.scad>
use <frame_parts.scad>
include <frame_sizes.scad>
use <../chassis/main_servo_bracket.scad>
$fn=32;
servo_w=12.2;
servo_l=22.7;
ear_pitch=27.5; // A
shaft_offset=servo_l/2-6.05; // B measured from the nearest short edge
horn_top=14; // C from the underside of the mounting tab
ear_t=2.4;
hub_height=3.3;
function inset(outside)=(outside?3.6:arm_slot_depth)-0.3; // glue allowance
function reach(outside)=horn_top-(outside?0:ear_t)-inset(outside);
function cuff_y()=2.6-reach(false)-28;
ball_out=4.5;
rod=40;
boss=20.1+reach(true);
by=10+shaft_offset;
slot_r=20.9;
function drop(p)=p*9;
function rad(p)=sqrt(slot_r*slot_r+drop(p)*drop(p));
function crank(p,seat_y)=let(dy=by-seat_y,dz=61.5-7.4,dx=boss-25-2*ball_out,
    d=sqrt(dy*dy+dz*dz),c=(rod*rod-dx*dx-d*d-rad(p)*rad(p))/(2*d*rad(p)))
    assert(abs(c)<=1,"Link cannot close") asin(-c)+atan2(dy,dz)-atan2(drop(p),slot_r);
function top_ball(p,a)=[boss-ball_out,by+slot_r*cos(a)-drop(p)*sin(a),61.5-slot_r*sin(a)-drop(p)*cos(a)];
function low_ball(y)=[25+ball_out,y,7.4];
module frame_main(){
    // Preserve screw pitch, the neck nut traps and the rear clip.
    difference(){
        main_servo_bracket();
        // One 12 x 8 rounded slot through the top web, centred at world (-9.3,12).
        translate([0,43,0]) rotate([90,0,0]) linear_extrude(9)
            hull() for(x=[27.2,37.2],z=[15,21]) translate([x,z]) circle(r=1);
        for(x=[16,67]) translate([x,27,4.3]) cube([servo_l+.6,servo_w+.4,9],center=true);
        for(x=[25.9,57.1]) translate([x,7.5,16]) cube([9.2,servo_w+.4,servo_l+.6],center=true);
    }
}
// Origin on ear seating face, output along +Z, shaft toward +X.
module sg90(outside=false){
    // Both heights referenced to the same underside as C.
    cap_top=8.5-(outside?0:ear_t); // estimated gearbox shoulder
    shaft_top=horn_top-(outside?0:ear_t)-hub_height;
    assert(shaft_top>cap_top,"Check horn seating depth");
    color("#26549b") translate([-servo_l/2,-servo_w/2,-17.5]) cube([servo_l,servo_w,21.5]);
    color("#3389c6") difference(){
        translate([-16.15,-servo_w/2,outside?0:-ear_t]) cube([32.3,servo_w,ear_t]);
        for(x=[-ear_pitch/2,ear_pitch/2]) translate([x,0,-3]) cylinder(d=2.3,h=6);
    }
    translate([shaft_offset,0,4]){
        color("#305ca7") cylinder(d=11.6,h=cap_top-4);
        color("ivory") translate([0,0,cap_top-4]) cylinder(d=4.8,h=shaft_top-cap_top);
    }
}
module drives(){
    for(d=[-1,1]) scale([d,1,1]){
        translate([25.5,2.6,81]) rotate([90,0,0]) sg90();
        translate([20.1,10,61.5]) rotate([90,0,90]) sg90(true);
    }
}
module horn(){
    color("ivory"){
        cylinder(d=6.6,h=hub_height);
        translate([0,0,hub_height-1.4]) hull() for(p=[[0,3.3],[14,1.9]]) translate([p.x,0,0]) cylinder(r=p.y,h=1.4);
    }
}
module arm_pair(spread=0,angle=0){
    for(d=[-1,1]) scale([d,1,1])
        translate([25.5+shaft_offset+spread,2.6-reach(false),81]) rotate([90,0,0]) rotate([0,0,angle]){
            translate([0,0,inset(false)-hub_height]) horn();
            color("#f9dfae") translate([-4.6,-13.6,0]) frame_arm();
        }
}
module crank_pair(p=1,y=10,delta=0){
    a=crank(p,y)+delta;
    for(d=[-1,1]) scale([d,1,1])
        translate([boss,by,61.5]) rotate([90,0,90]) rotate([0,0,-a]) mirror([0,1,0]){
            translate([0,0,inset(true)-hub_height]) horn();
            color("#fff1cf") translate([-4.6,-4.5,0]) bounce_bracket();
        }
}
module rod_pair(p=1,y=10,delta=0){
    u=top_ball(p,crank(p,y)+delta);
    l=low_ball(y);
    dz=sqrt(rod*rod-pow(u.x-l.x,2)-pow(u.y-l.y,2));
    v=[u.x,u.y,l.z+dz];
    assert(abs(norm(v-l)-rod)<.001);
    for(d=[-1,1]) scale([d,1,1]){
        color("#282639") for(pt=[l,v]) translate(pt) sphere(d=5.8);
        color("#333243") for(pt=[l,v]) translate(pt) rotate([0,pt==l?-90:90,0]) cylinder(d=3.8,h=ball_out+6);
        color("#8899aa") {
            hull() for(pt=[l,v]) translate(pt) sphere(d=3.4);
            for(pt=[l,v]) translate(pt) rotate([0,90,0]) difference(){
                cylinder(d=8,h=5.4,center=true);
                cylinder(d=5.9,h=6,center=true);
            }
        }
    }
}
function lift(p,y,delta)=let(u=top_ball(p,crank(p,y)+delta),l=low_ball(y),
    r2=rod*rod-pow(u.x-l.x,2)-pow(u.y-l.y,2))
    assert(r2>0,"Link unreachable") l.z+sqrt(r2)-u.z;
