// Electronics revision of the back cover.
// Servo mounting stays on the original main bracket.
// Speaker hole pitch is still unknown, so holes are not cut until measured.
include <../chassis/params.scad>
use <../chassis/back_cover.scad>

speaker_origin = [30.2, 13.8];

module speaker_deck() {
    // Bridge the opening to both channel roofs. The original 36 mm
    // square floats between the rails once the shell is hollow.
    translate([22.3, speaker_origin.y - 4, back_size.z - speaker_ear_t])
        cube([43.8, 42 - (speaker_origin.y - 4), speaker_ear_t]);
    translate([speaker_origin[0] - 4.0, speaker_origin[1] - 4.0, 51.2 - speaker_ear_t])
        cube([speaker_body[0] + 8.0, speaker_body[1] + 8.0, speaker_ear_t]);
}

module speaker_pocket() {
    translate([speaker_origin[0], speaker_origin[1], 51.2 - speaker_ear_t]) {
        translate([0, 0, -speaker_cavity])
            cube([speaker_body[0], speaker_body[1], speaker_cavity + speaker_ear_t + 0.1]);
        if (speaker_hole_pitch > 0) {
            inset = (speaker_body[0] - speaker_hole_pitch) / 2;
            for (x = [inset, inset + speaker_hole_pitch])
                for (y = [inset, inset + speaker_hole_pitch])
                    translate([x, y, -0.1])
                        cylinder(h=speaker_ear_t + 0.2, d=speaker_hole_d);
        }
    }
}

module carrier_keepout() {
    // Next carrier outline is not frozen to the old 80 x 58.5 draft.
    // Leave a bay behind the cover for the stacked ESP32 and plug-in modules.
    translate([8.0, 8.0, 8.0]) cube([72.4, 39.6, 20.0]);
}

module back_cover_electronics() {
    difference() {
        union() {
            back_cover();
            speaker_deck();
        }
        speaker_pocket();
        carrier_keepout();
    }
}

back_cover_electronics();
