// Rev.C dry fit only. Dimensions in mm. Both parts print as shown.
// Frame XY = PCB front coordinates, with USB at Y=65.
include <../../kicad/rev-c/carrier.scad>

$fn=48;
module rounded(w,d,r){
    hull() for(x=[r,w-r],y=[r,d-r]) translate([x,y]) circle(r);
}
module fit_frame(){
    // Offset rails leave both header rows clear. Thin bridges go OUTSIDE
    // board ends. Remove bridges after checking the envelope if needed.
    linear_extrude(2.4,convexity=8) difference(){
        union(){
            translate([-2,-2]) difference(){
                rounded(78,69,3);
                translate([2,2]) square([74,65]);
            }
            for(i=[2:5]) let(p=pcb_holes[i], left=p.x<37)
                translate([left?-1:67.5,p.y-3]) rounded(7.5,6,1);
        }
        for(i=[2:5]) translate(pcb_holes[i]) circle(d=2.5);
    }
}
