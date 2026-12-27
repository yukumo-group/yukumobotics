// JaviLacking, Fumobotics Chassis V2.0, CC BY-NC-SA.
// World frame of assembly_rev_c. Servo and linkage poses are nominal.
use <frame_parts.scad>
use <../chassis/side_stabilizer.scad>
use <../chassis/bounce_bracket.scad>
module neck_c(){
    // 44 mm pitch, feet seated in 2.2 mm original STL recesses in main bracket
    translate([-26.2,-3.8,119.5]) mirror([0,1,0]) frame_neck();
}
module seat_c(pivot_y=10){
    translate([-51.045,pivot_y+5,0]) rotate([90,0,0]){
        frame_seat(true);
        for(d=[-1,1]) translate([51.045+d*25,6.4,16.2])
            rotate([0,0,-90*d]) translate([-4.8,0,-4.8]) side_stabilizer();
    }
}
use <motion_c.scad>
module body_c(spread,shift,p,y,delta,angle){
    color("#e7b77d") seat_c(y);
    rod_pair(p,y,delta);
    translate([0,0,lift(p,y,delta)]){
        color("#83d2c5") translate([0,-spread,shift]) neck_c();
        drives();
        crank_pair(p,y,delta);
        arm_pair(spread,angle);
    }
}
