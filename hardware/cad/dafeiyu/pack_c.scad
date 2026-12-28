// Replacement for the stock rear cover. World coordinates, +Y faces away
// from plush. Two identical cheeks share the original six side screw axes.
use <../chassis/geometry.scad>
include <pack_sizes.scad>
use <../backpack/enclosure_c.scad>
module shell(){translate(pack_origin) case_shell();}
// Read from outside the backpack. Keep clear of the mic, antenna and IMU.
module lid_art(){
    translate([-22,52]) rotate(180) import("chen.svg",center=true);
    translate([-9,45]) resize([45,6]) text("YukumoBotics",font="Liberation Sans:style=Bold");
    translate([1,36]) resize([23,4.5]) text("dafeiyu",font="Liberation Sans:style=Bold Italic");
    translate([-21,27]) resize([58,3.6])
        text("https://github.com/yukumo-group",font="Liberation Sans:style=Bold");
}
module lid(imu_open=true,engrave=true){
    translate(pack_origin) case_lid(imu_open,engrave) lid_art();
}
$fn=32;
module side_hole(y,z,d=2.5){
    along_x(37,10) translate([y,z]) circle(d=d);
}
module cheek(){
    frame_holes=[[-1.7,71.7],[-1.7,91.7],[26.3,91.7]];
    difference(){
        along_x(case_width/2,3) hull() for(p=concat(frame_holes,[for(z=mount_z) [mount_y,z]]))
            translate(p) circle(d=9);
        for(p=frame_holes) side_hole(p.x,p.y,3);
        for(z=mount_z) side_hole(mount_y,z);
        // Clear the tips of the two SG90 ears.
        translate([41,1.8,74]) cube([1.2,4,14]);
        along_x(41,4) hull() for(p=[[10,80],[36,80]]) translate(p) circle(d=8);
    }
}
module cheeks(){cheek();mirror([1,0,0]) cheek();}
