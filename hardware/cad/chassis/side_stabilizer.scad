include <params.scad>
use <geometry.scad>

module side_stabilizer() {
    r = stab_od/2;
    bore = 3.2;
    translate([r,0,r]) rotate([-90,0,0])
        rotate_extrude(convexity=10)
            polygon(concat([[stab_id/2,0],[r,0]],
                arc([bore,stab_len-(r-bore)],r-bore,0,90),
                [[bore,3.2],[stab_id/2,3.2]]));
}

side_stabilizer();
