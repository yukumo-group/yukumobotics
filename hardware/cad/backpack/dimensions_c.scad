// Rev.C case coordinates: X centered, Y aft from the front wall, Z up from the bottom.
case_width = 83;
case_height = 71;
case_depth = 62;  // excluding the lid
case_board = [37,33,68];  // PCB top left, seen from the component side
// Viewed from +Y with USB down, the observer's right is world -X.
function board_xyz(p) = case_board + [-p.x,p.z,-p.y];
pcb_thickness = 1.6;
pcb_play = 0.2;
lid_t = 2; // total stack, retained by the original four M2x6 screws
backing_t = 0.8;
face_t = lid_t-backing_t;
engraving_depth = 0.4;
pcb_seat = case_board.y-pcb_thickness;
case_mount_y = 14;
case_mount_z = [9,39];

// External speaker, trial pitch in wall coordinates (Y, Z).
speaker_pitch = [23,23];
speaker_bore = 3.5;
speaker_y = 37;
speaker_z = 28;

// Keep the PCB insertion path clear at its four chamfered corners.
lid_screw_x = 39.6;
lid_screw_z = [1.9,case_height-1.9];
lid_pad_r = 3.1;
// Side-loaded M2 hex nuts, nominal 4 across flats and 1.6 thick.
nut_slot_width = 4.25;
nut_slot_height = 2;
screw_clearance = 2.5;
