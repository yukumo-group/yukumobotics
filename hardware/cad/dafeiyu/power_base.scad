// Stationary part of the seat, world coordinates. Straps pass through the floor.
include <../backpack/stand_parts.scad>
tray_y=26;
// Battery remains behind the seat. Centre both payloads on X=0.
function base_rear()=tray_y+tray_size.y+31;
module power_base(){
    union(){
        // The central web overlaps the seat rear rail, clear of the ball pins.
        for(x=[-15,12]) translate([x,14,0]) cube([3,13,5]);
        translate([-16,13,0]) cube([32,16,2.4]);
        translate([-tray_size.x/2,tray_y,0]) cradle();
        // UBEC on a continuous dielectric floor behind the battery.
        translate([24.5,base_rear()-32,0]) rotate([0,0,90]) difference(){
            union(){
                linear_extrude(2) rounded(32,49,2);
                for(x=[5,25]) translate([x,1,1.9]) cube([2,47,2.1]);
                for(x=[3,27]) translate([x,4,1.9]) cube([2,41,4.1]);
            }
            for(x=[2.1,30],y=[11,38])
                translate([x-0.8,y-2.5,-1]) cube([1.6,5,4]);
        }
    }
}
module power_payload(){
    color("#2454a5") translate([-battery.x/2,tray_y+3,2]) cube(battery);
    for(x=[-21.5,21.5]) color("#203245") translate([x-2.5,tray_y+2,21]) cube([5,39,1]);
}
module ubec(){
    translate([0,base_rear()-16,4]) rotate([0,0,90]){
        color("#193941") translate([-10.25,-22.5,0]) cube([20.5,45,1.6]);
        color("#adb1ad") translate([-7,-15,1.6]) cube([13,12,5.9]);
        color("#21262d") translate([-4,5,1.6]) cube([9,9,3.5]);
    }
}
