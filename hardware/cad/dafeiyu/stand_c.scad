include <stand_parts.scad>
piece="stand"; // [stand,upright,foot,gauge,tray,small,plate]
if(piece=="stand") stand();
if(piece=="upright") translate([49,0,0]) upright();
if(piece=="foot") translate([42,0,0]) foot();
if(piece=="gauge") gauge();
if(piece=="tray" || piece=="small") cradle();
if(piece=="small"){
    for(x=[42,131]) translate([x,49,0]) foot();
    translate([80,0,0]) gauge();
}
if(piece=="plate"){
    translate([2,2,0]) fit_frame();
    translate([0,75,0]) cradle();
}
