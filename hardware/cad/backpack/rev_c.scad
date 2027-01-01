// Shared Carrier A assembly. Apply a single translate/rotate at the variant boundary.
include <dimensions_c.scad>
use <enclosure_c.scad>
use <electronics_c.scad>

module board_pose(gap=0){
    translate(case_board+[0,gap*2,0]) mirror([1,0,0]) rotate([-90,0,0]) children();
}

module backpack_c(imu=true,show_lid=true,access=false,gap=0){
    color("#4786a5",show_lid?1:.28) translate([0,gap,0]) case_shell();
    if(show_lid) color("#9cd5dd") translate([0,gap*3,0]) case_lid(separation=gap*.4) children();
    board_pose(gap){
        pca_c(access,gap);
        if(!gap) servo_power();
        carrier_c(access,gap*.4,imu);
    }
}

$fn=32;
backpack_c();
