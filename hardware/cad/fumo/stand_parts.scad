use <frame_c_fit.scad>
battery=[67,37,19];
tray_size=[battery.x+6,battery.y+6];
sheet=2.4;
play=.3;
slot=sheet+play;
foot_x=40.5;
$fn=36;
module cradle(){
    w=tray_size.x; d=tray_size.y;
    difference(){
        linear_extrude(2) rounded(w,d,3);
        translate([w/2-14,7,-1]) linear_extrude(4) rounded(28,d-14,4);
        for(x=[15,w-15],y=[5,d-5])
            translate([x-3.5,y-1.2,-1]) linear_extrude(4) rounded(7,2.4,1);
    }
    for(y=[0,d-2]) translate([3,y,1.8]) linear_extrude(7.2) rounded(w-6,2,.9);
    for(x=[0,w-2],y=[3,d-13])
        translate([x,y,1.8]) linear_extrude(12.2) rounded(2,10,.9);
}
// Slide the two side trusses onto the tongues from outside, then retain
// each protruding tongue with a small tie through the end slot.
function levels(top) = [6,top-77];
module upright(top=145){
    assert(top>110);
    linear_extrude(sheet,convexity=10) difference(){
        union(){
            translate([-38,0]) rounded(76,12,2);
            for(s=[-1,1]) {
                hull() for(p=[[32,6],[35,top-65]]) translate([s*p.x,p.y]) circle(d=8);
                for(z=levels(top)) translate([s*40,z]) square([18,8],center=true);
            }
        }
        for(s=[-1,1],z=levels(top))
            translate([s*44.5,z]) square([3,4],center=true);
    }
    translate([-37,top,0]) mirror([0,1,0]) fit_frame();
}
module foot(top=145){
    h=levels(top)[1];
    module rib(a,b) { hull() for(p=[a,b]) translate(p) circle(d=7); }
    linear_extrude(sheet,convexity=8) difference(){
        union(){
            translate([-42,0]) rounded(84,12,2);
            translate([-20,h-7]) rounded(40,14,3);
            for(s=[-1,1]){
                rib([s*38,6],[s*16,h]);
                rib([s*16,h],[0,6]);
            }
        }
        for(z=levels(top)) translate([0,z]) square([slot,8+play],center=true);
    }
}
module stand(y=74.2,top=145){
    translate([0,y+sheet/2,0]) rotate([90,0,0]) upright(top);
    for(s=[-1,1]) translate([s*foot_x-sheet/2,y,0]) rotate([90,0,90]) foot(top);
}
module gauge(){
    linear_extrude(sheet) difference(){
        rounded(40,13,2);
        for(i=[0:2]){
            translate([7+13*i,4]) circle(d=2.3+i*.2);
            translate([7+13*i,11]) square([sheet+.15+i*.15,8],center=true);
        }
    }
}
