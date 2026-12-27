include <../backpack/dimensions_c.scad>
// dafeiyu mounting position in the upper frame, before bounce displacement.
pack_origin = [0,31,70];
mount_y = pack_origin.y + case_mount_y;
mount_z = [for(z=case_mount_z) pack_origin.z+z];
