// Overlay of original meshes. Origins differ, so transforms are approximate
// and only for visual comparison. Do not treat this as a print assembly.
include <stl_path.scad>

$fn = 48;

module original(name) {
    import(stl_path(name));
}

color("SteelBlue") original("main_servo_bracket.STL");

color("LightSkyBlue")
    translate([2.7, -8.0, 0])
        original("back_cover.STL");

color("CadetBlue")
    translate([-9.5, 8.0, -20])
        rotate([90, 0, 0])
            original("lower_plate_V1.1.STL");

color("SkyBlue")
    translate([41.5, 46.0, 36.0])
        original("neck_bracket.STL");

color("PowderBlue")
    translate([-18.0, 12.0, 8.0])
        original("arm_bracket.STL");

color("PowderBlue")
    translate([92.0, 12.0, 8.0])
        original("arm_bracket.STL");
