use <body_c.scad>
use <motion_c.scad>
use <pack_c.scad>
include <frame_sizes.scad>
// Rev.C review assembly. JaviLacking, Fumobotics Chassis V2.0, CC BY-NC-SA.
// World X across vehicle, +Y rear, Z up. Platform top is Z=0.
include <stand_parts.scad>
use <power_base.scad>
include <pack_sizes.scad>
use <electronics_c.scad>
view_mode = "electronics"; // [assembled,exploded,electronics,carrier,desktop,base]
show_access = false;
second_deck = false;
deck_length = 270;
seat_length = 135; // [130:1:140]
// The carrier position follows the replacement case bosses.
imu_on_board = true;
lower_hole = 1; // [0:upper,1:lower]
bounce_delta = 0; // [-8:1:8]
arm_angle = 0; // [-30:1:18]
show_lid = true;
seat_y = 10;
rise = lift(lower_hole,seat_y,bounce_delta);
echo("Neutral crank angle, lift",crank(lower_hole,seat_y),rise);
board_top = 138;
case_depth = tray_size.y;
$fn = 32;
$vpr = view_mode=="carrier" ? [90,0,180] : [69,0,149];
$vpt = view_mode=="carrier" ? [37,0,-35] : (view_mode=="exploded" ? [45,55,85] : [0,22,70]);
$vpd = view_mode=="carrier" ? 235 : (view_mode=="exploded" ? 1160 : (view_mode=="electronics"?590:945));

gap = view_mode=="exploded" ? 55 : 0;
rear = 38;
front = rear-seat_length;
echo("Optional deck rear overrun incl. UBEC, excluding shoes (mm)",max(0,seat_length+72-rear-170));
echo("PCA nominal depth allowance",board_y-30.5-32.6);

module chassis(){
    block([-89,front-12,-6],[178,deck_length,6],"#354458");
    for(d=[-1,1]) scale([d,1,1]){
        block([84,front-12,-47],[35,deck_length,42],"#1e2734");
        for(i=[0:23]) block([83,front-12+deck_length/24*i,-48],[37,deck_length/24-2,45],"#303a46");
        for(i=[0:4]) translate([120,front+11+(deck_length-46)*i/4,-26]) rotate([0,90,0]){
            post([0,0,0],36,2,"#152131");post([0,0,2],26,2,"#596572");post([0,0,4],10,2,"#b9c3ca");
        }
        for(i=[0:9]) block([72,front-6+i*deck_length/10,0],[4,14,.25],"#1b2431");
    }
}
module power_tray(){
    color("#e7b77d") power_base();
    power_payload();
    ubec();
}
upper_shift=shoulder_z-113;
module mechanism(){
    translate([-41.5,-6,86+upper_shift]) rotate([-90,0,0]) mirror([0,1,0])
        color("#d4e1e9") render(convexity=12) frame_main();
}
module pack(){
    color("#29547a") cheeks();
    color("#4786a5",show_lid?1:.28) translate([0,gap,0]) shell();
    if(show_lid) color("#9cd5dd") translate([0,gap*3,0]) lid(imu_on_board);
    translate([-37,board_y+gap*2,board_top]) rotate([-90,0,0]){

        pca_c(show_access,gap);
        if(!gap) servo_power();
        carrier_c(show_access,gap*.4,imu_on_board);
    }
    sides();
}
module sides(){
    for(d=[-1,1]) scale([d,1,1]) translate([52.5,board_y+gap*2+7,125])
        rotate([0,90,0]){
            block([-10,-10,0],[20,20,1.6],"#147968");
            post([0,2,1.6],13,.2,"gold");
            block([-8,-9,-11],[13,2.54,11],"#333333");
        }
    translate([-41.5,board_y+gap*2+8,95]) rotate([0,-90,0]){
        block([-13.5,-13.5,0],[27,27,9],"#192531");
        post([0,0,9],26,3,"#364454");
        post([0,0,12],19,.5,"silver");
    }
}
// Solid envelopes exported independently by check_rev_c.py.
module frame_envelope(){translate([-39,board_y-30.5,board_top-65]) cube([78,56.5,65]);}
if(view_mode=="base"){color("#e7b77d") seat_c();power_tray();}
else if(view_mode=="test_arms") arm_pair(0,arm_angle);
else if(view_mode=="test_seat") seat_c();
else if(view_mode=="test_neck") translate([0,0,upper_shift]) neck_c();
else if(view_mode=="test_regulator") ubec();
else if(view_mode=="test_sides") sides();
else if(view_mode=="test_stand") union(){cheeks();shell();lid(imu_on_board);}
else if(view_mode=="test_tray") power_payload();
else if(view_mode=="test_base") power_base();
else if(view_mode=="test_frame") frame_envelope();
else if(view_mode=="test_remote") translate([-37,board_y,board_top]) rotate([-90,0,0]) carrier_c(false,0,false);
else if(view_mode=="test_carrier") translate([-37,board_y,board_top]) rotate([-90,0,0]) carrier_c(false,0,imu_on_board);
else if(view_mode=="test_pca") translate([-37,board_y,board_top]) rotate([-90,0,0]) pca_c();
else if(view_mode=="test_limit") translate([-37,board_y,board_top]) rotate([-90,0,0]) pca_limit();
else if(view_mode=="carrier") rotate([-90,0,0]) {
    carrier_c(show_access,0,imu_on_board); pca_c(show_access); servo_power();
}
else {
    if(view_mode=="assembled" || view_mode=="exploded") chassis();
    if(second_deck) color("#ff9141",.5) translate([-77,front,0.2]) cube([154,170,.6]);
    power_tray();
    translate([0,0,rise]) {mechanism();pack();}
    body_c(gap,upper_shift,lower_hole,seat_y,bounce_delta,arm_angle);
}
