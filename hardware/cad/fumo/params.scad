// Measured from original Fumobotics Chassis V2.0 STLs.
// Author: JaviLacking. License: CC BY-NC-SA.
// Servo positions and main structure stay locked to these values.

$fn = 48;

sg90_body = [23.0, 12.2];
sg90_ear_pitch = 27.5; // measured hole pitch on main bracket, about 27.5 mm
sg90_hole_d = 2.0;

main_size = [83.0, 50.0, 36.0];
main_servo_left = [4.5, 21.0];
main_servo_right = [55.5, 21.0];
main_servo_pocket = [23.0, 12.0];
main_servo_holes = [[2.25, 27.0], [29.75, 27.0], [53.25, 27.0], [80.75, 27.0]];

back_size = [88.4, 55.6, 51.2];
back_wall = 2.4;
back_inner_z = 48.8;

arm_size = [27.0, 27.18, 33.2];
arm_ring_od = 27.2;
arm_ring_id = 20;
arm_horn_hole = [4.6, 13.6];

bounce_size = [30.0, 18.0, 6.8];
bounce_holes = [[4.6, 4.5], [25.5, 4.5], [25.5, 13.5]];
bounce_hole_d = 5.0;

neck_size = [52.4, 9.0, 44.11];
neck_holes = [[4.2, 4.0], [48.2, 4.0]];
neck_hole_d = 3.8;

stab_od = 9.6;
stab_id = 2.8;
stab_len = 30.0;

lower_size = [102.09, 36.40, 115.02];
lower_hip_r_outer = 18.6;
lower_hip_r_inner = 15;
lower_hip_angle = 20;
lower_hip_length = 16;

speaker_body = [28.0, 28.0];
speaker_hole_d = 3.5;
speaker_ear_t = 3.0;
speaker_cavity = 7.0;
speaker_hole_pitch = 0; // TBD, measure before cutting holes
