include <params.scad>
use <geometry.scad>

module arm_bracket() {
    yc = arm_horn_hole.y;
    zc = arm_size.z-arm_ring_od/2;
    r = arm_ring_id/2;
    difference() {
        intersection() {
            union() {
                // R2 transitions between the ring and the 9 mm wide base.
                along_x(18,9)
                    polygon(concat([[9.1,0],[18.1,0]],
                        arc([20.1,5.41867],2,180,114.624,7),
                        arc([yc,zc],arm_ring_od/2,-65.376,245.376,46),
                        arc([7.1,5.41867],2,65.376,0,7)));
                linear_extrude(7.6, convexity=10)
                    polygon(concat(arc([3.6,12.7],3.6,180,270),
                        [[19,9.1],[19,18.1]],arc([3.6,14.5],3.6,90,180)));
            }
            // The underside curves up to meet the outside of the ring.
            translate([0,yc,zc]) rotate([0,90,0]) rotate_extrude($fn=96, convexity=10)
                polygon(concat([[0,-1],[26,-1],[26,22]],
                    arc([zc,28.1],6.1,-90,-169.62),[[0,27.1]]));
        }
        // Roll both lips of the bore out by 2 mm.
        translate([18,yc,zc]) rotate([0,90,0]) rotate_extrude($fn=84, convexity=10)
            polygon(concat([[0,-0.1],[r+2,-0.1]],arc([r+2,2],2,-90,-180),
                arc([r+2,7],2,180,90),[[r+2,9.1],[0,9.1]]));
        horn_cut(arm_horn_hole);
        translate([arm_horn_hole.x,yc,-0.1]) cylinder(h=8,d=5);
    }
}

arm_bracket();
