// 2026-12-27, mm. Shoulder reference is an arm pivot proxy, not a servo datum.
shoulder_z=81;
neck_xy=[60,50]; // confirmed long axis across shoulders
leg_length=85;
root_span=40;
shoe_span=113;
leg_side=(shoe_span-root_span)/2;
leg_forward=sqrt(leg_length*leg_length-leg_side*leg_side);
function leg_center(t)=[root_span/2+t*leg_side,-19-t*leg_forward,18];
arm_slot_depth=2.1; // C ~14 mm, allow the horn hub to stand proud
sleeve_bore=29;
leg_bore=31;
cuff_t=.45; // ahead of knee towards hip, clear of the shoe
toe_extension=23; // along each leg beyond the cuff, zero for short base
