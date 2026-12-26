include <params.scad>
use <geometry.scad>

module bounce_bracket() {
    difference() {
        linear_extrude(bounce_size.z, convexity=10)
            polygon(concat(arc([4,4],4,180,270),arc([26,4],4,270,360),
                arc([26,14],4,0,90),arc([25,14],4,90,180),
                arc([17,13],4,0,-90),arc([4,5],4,90,180)));
        horn_cut(bounce_holes[0]);
        for (p=bounce_holes) {
            translate([p.x,p.y,-0.1]) cylinder(h=bounce_size.z+0.2,d=bounce_hole_d);
            if (p.x>20) translate([p.x,p.y,-0.1]) cylinder(h=0.9,d=6.4);
        }
    }
}

bounce_bracket();
