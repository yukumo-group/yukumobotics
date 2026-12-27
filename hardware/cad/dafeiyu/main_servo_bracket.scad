include <params.scad>
use <geometry.scad>

module front_mount() {
    // Vertical servo opening with two ears and a raised screw boss.
    along_x(21.4,9)
        polygon(concat([[0,0],[18,0],[18,32]],arc([12,36],4,270,180),
            [[2,36]],arc([-2,35.4641],4,0,-60,7),
            [[0,27.5],[13.9,27.5],[13.9,4.5],[0,4.5]]));
}

module upper_clip() {
    intersection() {
        linear_extrude(36, convexity=10) polygon(concat(
            arc([25.5,45],3,-90,0),arc([31.5,47],3,180,90),
            arc([51.5,47],3,90,0),arc([57.5,45],3,180,270)));
        along_x(25,33) polygon(concat(arc([45,27],3,180,90),
            [[50,30],[50,36],[42,36]]));
    }
}

module main_servo_bracket() {
    difference() {
        union() {
            along_x(0,main_size.x) polygon(concat([[13.9,0]],
                arc([40,2],2,-90,0),[[42,36],[36,36],[36,11.8],
                [34.4,11.8],[34.4,8.6],[13.9,8.6]]));
            paired(main_size.x) {
                front_mount();
                translate([0,33.4,8.6]) cube([16.5,2.6,27.4]);
            }
            // Asymmetric cable relief on the left end of the rear rail.
            intersection() {
                along_x(0,16.5) polygon(concat(arc([42,17.3],1.6,-90,0),
                    arc([42,27.3],1.6,0,90)));
                linear_extrude(36, convexity=10) polygon(concat([[0,42]],
                    arc([14.9,42],1.6,0,90),[[0,43.6]]));
            }
            upper_clip();
        }
        translate([30.4,13.8,-0.1]) cube([22.2,4.2,9]);
        for (p=[main_servo_left,main_servo_right])
            translate([p.x,p.y,-0.1]) cube([main_servo_pocket.x,main_servo_pocket.y,9]);
        for (p=main_servo_holes)
            translate([p.x,p.y,2.6]) cylinder(h=6.1,d=sg90_hole_d);
        paired(main_size.x) {
            for (z=[2.25,29.75])
                along_x(21.3,6.1) translate([7.5,z]) circle(d=sg90_hole_d);
            for (y=[5,39]) translate([24.5,y,32]) cylinder(h=4.1,d=2.6);
            for (p=[[17.7,4.3],[37.7,4.3],[37.7,32.3]])
                along_x(-0.1,8.1) translate(p) circle(d=2.6);
            // Bottom recess, screw bore and rear-access nut trap.
            translate([14.9,32.9,-0.1]) cube([8.2,10,2.3]);
            translate([19.5,37.5,2.1]) cylinder(h=9.3,d=3.2);
            translate([0,0,6.4]) linear_extrude(2.8, convexity=10)
                polygon([[16.2,43],[16.2,35.59],[19.5,33.685],[22.8,35.59],[22.8,43]]);
            translate([14.9,32.9,6.4]) cube([8.2,0.5,2.3]);
            translate([16.5,33.3,6.4]) cube([6.6,1.1,2.3]);
        }
        translate([0,0,15.7]) linear_extrude(13.2, convexity=10)
            polygon(concat([[-1,33],[23,33]],arc([23,46],10,-90,-130.54),[[-1,38.4]]));
        for (z=[18.1,26.5])
            along_y(38.3,4.3) translate([7.6,z]) circle(d=2.6);
        translate([34.5,42,26]) cube([14,5,11]);
        translate([29.5,35.9,34]) cube([24,6.1,3]);
    }
}

main_servo_bracket();
