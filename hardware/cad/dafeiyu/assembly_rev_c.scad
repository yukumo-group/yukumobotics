use <body_c.scad>
use <motion_c.scad>
use <pack_c.scad>
use <../backpack/rev_c.scad>
include <frame_sizes.scad>
// Rev.C review assembly. JaviLacking, Fumobotics Chassis V2.0, CC BY-NC-SA.
// World X across vehicle, +Y rear, Z up. Platform top is Z=0.
include <../backpack/stand_parts.scad>
use <power_base.scad>
include <pack_sizes.scad>
use <../backpack/electronics_c.scad>
view_mode = "exploded"; // [assembled,exploded,electronics,carrier,desktop,base,wiring]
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
board_y = pack_origin.y + case_board.y;
board_top = pack_origin.z + case_board.z;
$fn = 32;
$vpr = view_mode=="carrier" ? [90,0,180] : [69,0,149];
$vpt = view_mode=="carrier" ? [-37,0,-35] : (view_mode=="exploded" ? [45,55,85] : [0,22,70]);
$vpd = view_mode=="carrier" ? 235 : (view_mode=="exploded" ? 1160 : (view_mode=="electronics"?590:945));

gap = view_mode=="exploded" ? 55 : 0;
rear = 38;
front = rear-seat_length;
echo("Optional deck rear overrun incl. battery tray, excluding shoes (mm)",max(0,seat_length+base_rear()-rear-170));
echo("PCA solid clearance excluding wires through vent",case_board.y-30.5-1.6);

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
// Five adjacent 3-wire groups. End at the free space above the servos.
module loom(){
    for(i=[0:4],j=[0:2]){
        p=servo_exit(i,j);
        x=pack_origin.x+board_xyz(p).x;
        z=board_top-p.y;
        y=12+(i-2)*1.3;
        // Cross over above the frame, keeping the original left-hand wire slot.
        exit_x=x-18.62;
        bend=function(a) [exit_x,y+5-5*sin(a),z-5+5*cos(a)];
        jumper([x,board_y+p.z,z],[x,26,z],servo_color(j),.48);
        jumper([x,26,z],bend(0),servo_color(j),.48);
        for(a=[0:15:75]) jumper(bend(a),bend(a+15),servo_color(j),.48);
        jumper(bend(90),[exit_x,y,88.5],servo_color(j),.48);
    }
}
module pack(){
    if(!gap) loom();
    color("#29547a") cheeks();
    translate(pack_origin) backpack_c(imu_on_board,show_lid,show_access,gap) lid_art();
    sides();
}
module sides(){
    // External speaker only. Radar placement and spacer length are user-selected.
    translate([pack_origin.x+case_width/2+3,pack_origin.y+speaker_y+gap*2,pack_origin.z+speaker_z]) rotate([0,90,0]){
        block([-13.5,-13.5,0],[27,27,9],"#192531");
        post([0,0,9],26,3,"#364454");
        post([0,0,12],19,.5,"silver");
    }
}
// Solid envelopes exported independently by check_rev_c.py.
module frame_envelope(){translate([-39,board_y-30.5,board_top-65]) cube([78,56.5,65]);}
if(view_mode=="base"){color("#e7b77d") seat_c();power_tray();}
else if(view_mode=="wiring"){
    mechanism(); drives(); loom();
    color("#4786a5",.32) shell();
    translate(pack_origin) board_pose() pca_c();
}
else if(view_mode=="test_loom") loom();
else if(view_mode=="test_arms") arm_pair(0,arm_angle);
else if(view_mode=="test_seat") seat_c();
else if(view_mode=="test_neck") translate([0,0,upper_shift]) neck_c();
else if(view_mode=="test_regulator") ubec();
else if(view_mode=="test_sides") sides();
else if(view_mode=="test_stand") union(){cheeks();shell();lid();}
else if(view_mode=="test_tray") power_payload();
else if(view_mode=="test_base") power_base();
else if(view_mode=="test_frame") frame_envelope();
else if(view_mode=="test_remote") translate(pack_origin) board_pose() carrier_c(false,0,false);
else if(view_mode=="test_keys") translate(pack_origin) board_pose() key_access();
else if(view_mode=="test_ports") translate(pack_origin) board_pose() case_ports();
else if(view_mode=="test_carrier") translate(pack_origin) board_pose() carrier_c(false,0,imu_on_board);
else if(view_mode=="test_pca") translate(pack_origin) board_pose() pca_c();
else if(view_mode=="test_limit") translate(pack_origin) board_pose() pca_limit();
else if(view_mode=="carrier") mirror([1,0,0]) rotate([-90,0,0]) {
    carrier_c(show_access,0,imu_on_board); pca_c(show_access); servo_power();
}
else {
    // if(view_mode=="assembled" || view_mode=="exploded") chassis();
    if(second_deck) color("#ff9141",.5) translate([-77,front,0.2]) cube([154,170,.6]);
    power_tray();
    translate([0,0,rise]) {mechanism();pack();}
    body_c(gap,upper_shift,lower_hole,seat_y,bounce_delta,arm_angle);
}
