// Stationary part of the seat, world coordinates. Straps pass through the floor.
include <../backpack/stand_parts.scad>
tray_y=26;
// Battery remains behind the seat. Centre both payloads on X=0.
function base_rear()=tray_y+tray_size.y;
module power_base(){
    union(){
        // The central web overlaps the seat rear rail, clear of the ball pins.
        for(x=[-15,12]) translate([x,14,0]) cube([3,13,5]);
        translate([-16,13,0]) cube([32,16,2.4]);
        translate([-tray_size.x/2,tray_y,0]) cradle();
    }
}
module power_payload(){
    color("#2454a5") translate([-battery.x/2,tray_y+3,2]) cube(battery);
    for(x=[-21.5,21.5]) color("#203245") translate([x-2.5,tray_y+2,21]) cube([5,39,1]);
}
module ubec(){
    // Preview only. Allow 1 mm each for the battery straps and insulation.
    translate([0,tray_y+tray_size.y/2,2+battery.z+2]) rotate([0,0,90]){
        color("#193941") translate([-10.25,-22.5,0]) cube([20.5,45,1.6]);
        color("#adb1ad") translate([-7,-15,1.6]) cube([13,12,5.9]);
        color("#21262d") translate([-4,5,1.6]) cube([9,9,3.5]);
    }
}
