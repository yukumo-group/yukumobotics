include <params.scad>
use <geometry.scad>

hip_top = 102.298;

module hip_ring() {
    r = lower_hip_r_outer;
    // Origin is the outside corner of the upper end face. The flat
    // back extends to y=0, and the bore is eccentric by 0.4 mm.
    translate([0,0,hip_top]) rotate([0,-lower_hip_angle,0])
        translate([0,0,-lower_hip_length])
            linear_extrude(lower_hip_length, convexity=10) difference() {
                polygon(concat([[0,0],[2*r,0]],arc([r,17.8],r,0,180,20)));
                translate([r,17.4]) rotate(90) circle(r=lower_hip_r_inner,$fn=37);
            }
}

module lower_foot(x,w,h) {
    along_x(x,w)
        polygon(concat([[0,0]],arc([8.4,4],4,-90,0),
            arc([8.4,h-4],4,0,90),[[0,h]]));
}

module lower_plate() {
    mid = lower_size.x/2;
    // The 2.4 mm web extends into the backs of the two inclined cuffs.
    // End the web 1 mm inside the cuff to avoid nearly coincident faces.
    a = lower_hip_angle;
    corner = [0,hip_top] + (lower_hip_length-1)*[sin(a),-cos(a)];
    outline = [[mid-25,0],[mid-25,21.1],[21.61,48.3],[20.2,51.07],
        [18.25,53.35],[16.89,55.89],corner,
        corner + 2*lower_hip_r_outer*[cos(a),sin(a)],
        [45.92,84.9],[43.66,84.08],[47.33,84.77]];
    difference() {
        union() {
            along_y(0,2.4) polygon(concat(outline,[[mid,85]],
                [for(i=[len(outline)-1:-1:0]) [2*mid-outline[i].x,outline[i].y]]));
            lower_foot(mid-15,30,10);
            paired(2*mid) {
                lower_foot(mid-25,10,21.1);
                hip_ring();
            }
        }
        paired(2*mid) translate([mid-25,0,0]) {
            along_x(-0.1,8.5) translate([7.4,5]) circle(d=5);
            along_x(-0.1,1.1) translate([7.4,5]) circle(d=6.4);
            along_x(-0.1,10.2) translate([6.4,16.2]) circle(d=3.2);
            // Open-ended nut slot with a pointed seat.
            along_x(4.2,2.6) polygon([[2.59,16.2],[4.49,12.9],
                [13,12.9],[13,19.5],[4.49,19.5]]);
        }
    }
}

lower_plate();
