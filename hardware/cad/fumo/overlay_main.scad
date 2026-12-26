// Overlay rebuilt main structure on original meshes.
// Original files stay in hardware/upstream/fumobotics/files.
include <params.scad>
include <../import/stl_path.scad>
use <main_servo_bracket.scad>
use <back_cover.scad>
use <lower_plate.scad>

color("SteelBlue", 0.45) import(stl_path("main_servo_bracket.STL"));
color("Orange", 0.45) main_servo_bracket();

color("LightSkyBlue", 0.35)
    translate([2.7, -8.0, 40])
        import(stl_path("back_cover.STL"));
color("Tomato", 0.35)
    translate([2.7, -8.0, 40])
        back_cover();
