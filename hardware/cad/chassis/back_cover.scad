include <params.scad>
use <geometry.scad>

module cover_side() {
    along_x(0,back_wall) difference() {
        polygon(concat(arc([16,16],16,180,270,24),[[54,0]],
            arc([51.6,48.8],2.4,0,90),arc([2.4,48.8],2.4,90,180)));
        for (p=[[29.7,4.3],[49.7,4.3],[49.7,32.3]]) translate(p) circle(d=3);
    }
}

module cover_channel(x,width) {
    // The open ends of the two channels are at y=0.
    along_x(x,width) polygon(concat(
        arc([2.4,48.8],2.4,180,90),arc([51.6,48.8],2.4,90,0),
        [[54,36.4],[52.4,36.4]],arc([50,46.4],2.4,0,90),[[0,48.8]]));
}

module back_cover() {
    difference() {
        union() {
            paired(back_size.x) cover_side();
            cover_channel(back_wall,23.9-back_wall);
            cover_channel(70.1,back_size.x-back_wall-70.1);
            translate([22.3,0,36.4]) cube([1.6,54,12.4]);
            translate([64.5,0,36.4]) cube([1.6,42,12.4]);
            // Right channel stops short of the rear edge at the cable exit.
            intersection() {
                along_x(64.5,5.7) polygon(concat(
                    arc([2.4,48.8],2.4,180,90),[[54,51.2],[54,48.8]]));
                linear_extrude(52, convexity=10) polygon(concat([[64.5,0],[70.2,0],[70.2,44.4]],
                    arc([67.7,44.4],2.4,0,-90),[[64.5,42]]));
            }
            // Round crossbar at the open end.
            along_x(23.8,40.8) translate([2.4,48.8]) circle(r=2.4);
            along_x(0,back_wall) polygon(concat(arc([54,17.1],1.6,-90,0),
                arc([54,27.1],1.6,0,90)));
        }
        // Recessed opening on the left wall only.
        along_x(-0.1,2.6) hull()
            for(y=[46.3,47.7],z=[18.8,25.4]) translate([y,z]) circle(r=1.3);
        along_x(-0.1,1.3) translate([47,22.1]) square([7.4,11.8],center=true);
    }
}

back_cover();
