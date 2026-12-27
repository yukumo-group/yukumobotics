// Profiles are expressed in the same axes as the source STL (mm).
function arc(c,r,a,b,n=12) = [for(i=[0:n])
    let(t=a+(b-a)*i/n) c+r*[cos(t),sin(t)]];

module along_x(x,length) {
    translate([x,0,0]) rotate([90,0,90]) linear_extrude(length, convexity=10) children();
}

module along_y(y,length) {
    translate([0,y+length,0]) rotate([90,0,0]) linear_extrude(length, convexity=10) children();
}

module paired(width) {
    children();
    translate([width,0,0]) mirror([1,0,0]) children();
}

// Shared underside recess for the tapered servo horn.
module horn_cut(center,depth=3.6) {
    translate([center.x,center.y,-0.1])
        hull() {
            cylinder(r=3.6,h=depth+0.1);
            translate([14.2,0,0]) cylinder(r=2.2,h=depth+0.1);
        }
}
