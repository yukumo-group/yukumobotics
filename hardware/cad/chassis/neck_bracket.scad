include <params.scad>
use <geometry.scad>

module neck_bracket() {
    // Outline of the arched band, including the R6 inside transition.
    half = concat([[5,0]],arc([26.2,6.55],37.59,124.33,55.67,24),
        [[47.4,0],[45,0]],arc([39,33],6,0,64.2),
        arc([26.2,6.55],35.39,64.2,115.8,24),arc([13.4,33],6,115.8,180),[[7.4,0]]);
    difference() {
        union() {
            intersection() {
                along_y(0,9) polygon(half);
                // The uprights are deeper than the crown. Round the rear
                // corners and flare the front of the feet into the base.
                paired(neck_size.x) linear_extrude(45, convexity=10)
                    polygon(concat([[5,0],[26.3,0],[26.3,7]],
                        arc([6.46,7],2,0,90),[[5,9]]));
                along_x(0,53) polygon(concat([[0,0],[9,0],[9,45],[4,45]],
                    arc([-6,10.94],10,0,-45.57),[[0,3.8]]));
            }
            paired(neck_size.x) {
                cube([7.4,9,3.8]);
                along_y(6.7,2.3) polygon(concat([[3,3.8],[5,3.8]],
                    arc([3,5.8],2,0,-90)));
            }
        }
        for (p=neck_holes) {
            translate([p.x,p.y,-0.1]) cylinder(h=4,d=neck_hole_d);
            translate([p.x,p.y,3.8]) cylinder(h=40,r=2.8);
        }
    }
}

neck_bracket();
