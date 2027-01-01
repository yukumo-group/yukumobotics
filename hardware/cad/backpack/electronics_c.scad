// Rev.C module proxies. Local Y runs down the PCB, Z toward the operator.
include <../../kicad/rev-c/carrier.scad>
module block(p,s,c){color(c) translate(p) cube(s);}
module post(p,d,h,c){color(c) translate(p) cylinder(d=d,h=h);}
module row(p,n,v=false,pitch=2.54,ht=9){
    translate([p.x,p.y,0]) rotate([0,0,v?90:0]){
        block([-pitch/2,-pitch/2,0],[pitch*n,pitch,ht],"#232934");
        for(i=[0:n-1]) post([pitch*i,0,ht-.05],.7,.15,"gold");
    }
}
module jumper(a,b,c,r=.68){color(c) hull() for(p=[a,b]) translate(p) sphere(r,$fn=10);}
module carrier_c(access=false,spread=0,imu=true){
    color("#177861") translate([0,0,-1.6]) linear_extrude(1.6,convexity=10) difference(){
        polygon(pcb_outline);
        for(p=pcb_holes) translate(p) circle(d=2.5);
    }
    // H3-H6 rest on the shell. Only the amp and PCA have loose spacers.
    for(i=[0,1,6,7]) let(p=pcb_holes[i]){
        post([p.x,p.y,i<2?0:-10.6],4.3,9,"silver");
        post([p.x,p.y,i<2?10.65:0],4,1.5,"silver");
    }
    for(p=[J1,J2]) row(p,22,true);
    row(J4,8,true); row(J3,6); row([J16.x-27.94,J16.y],12);
    row(J6,3); row(J6+[0,8],3); row(J7,7);
    for(p=[J17,J18]) translate(p) rotate([0,0,180]) row([0,0],6,false,2,7);
    for(p=[JP1,JP2]) row(p,2,true,2.54,6);
    translate([0,0,-1.6]) mirror([0,0,1]){
        row(J5,6);
        row(J11,6,true,2.54,8);
        for(p=[J9,J10]) row(p,5,true,2.54,8);
        block([J20.x-4,J20.y-1.6,0],[6,7.6,5],"ivory");
    }
    block([J8.x-2.45,J8.y-2.3,0],[7.4,11.5,7],"ivory");
    block([J13.x-2.3,J13.y-4.95,0],[11.5,7.4,7],"ivory");
    for(i=[0,1]){
        block([J13.x-3,J13.y-2.5*i-.85,-1.7],[4,1.7,.1],"gold");
        // Front solder extensions under the removable amplifier. PH jack on rear.
        block([J20.x-i*2-.6,J20.y-2.875,0],[1.2,3.75,.1],"gold");
        if(!spread) let(c=i?"#292934":"#df463c",u=J20.x-i*2){
            jumper([u,J20.y-2,.6],[u,62,3+2*i],c,.45);
            jumper([u,62,3+2*i],[u,63+i*1.5,11],c,.45);
            jumper([u,63+i*1.5,11],[44.25+i*3.5,60,14+i*2],c,.45);
        }
    }
    z=9+spread;
    for(b=[body_ESP32,body_MPR121,body_AMP])
        block([b.x,b.y,z],[b[2],b[3],1.6],b==body_AMP?"#9548ac":"#1e3045");
    block([12.5,body_ESP32.y+10,z+1.6],[17,18,3],"silver");
    block([body_ESP32.x,body_ESP32.y,z+1.6],[body_ESP32[2],6,.4],"#ceaa58");
    // Approximate centres from the assembled board, referenced to J1/J2.
    for(p=keys_xy()){
        block([p.x-2,p.y-1.6,z+1.6],[4,3.2,1.4],"silver");
        post([p.x,p.y,z+3],2.6,.6,"ivory");
    }
    for(x=[10.5,22]) block([x,body_ESP32.y+body_ESP32[3]-7,z+1.6],[8,7,2.2],"silver");
    for(x=[J1.x,J2.x],i=[0:21]) post([x,J1.y+2.54*i,z+1.6],1.35,.4,"gold");
    for(i=[0:11]) post([J16.x-2.54*i,J16.y,z+1.6],1.5,.6,"gold");
    block([49,11.2,z+1.6],[6,6,1.2],"#090f16");
    block([42,54.6,z+1.6],[8,6,8],"#77b646");
    block([44,47.6,z+1.6],[4,4,1],"black");
    post([body_MIC.x+7,body_MIC.y+7,z],14,1.6,"#293141");
    post([44,32.8,z+1.6],4,1.5,"silver");
    post([44,32.8,z+3.1],1,.1,"black");
    if(imu){
    block([J4.x-.8,body_GY_521.y,z],[1.6,20,15.5],"#2478da");
    block([J4.x-2.2,46,z+6],[1.4,5,5],"#253047");
    for(y=[37,58.3]) block([64,y,0],[5,.7,19],"#82cacf");
    }
    if(access) color("#ffae3b",.45){
        case_ports();
        for(p=[J9,J10,J11]) translate([p.x-2,p.y-2,-26]) cube([4,17,16.4]);

    }
}
function keys_xy()=[[25.8,33.3],[25.8,38.5]]; // RST, BOOT
module key_access(){
    for(p=keys_xy()) translate([p.x,p.y,12.6]) cylinder(d=6,h=25,$fn=32);
}
// Approximate straight plug access, in PCB coordinates. Test at zero spread.
module case_ports(){
    translate([8,63.5,7]) cube([26,24,12]);
    translate([74,27,0]) cube([18,9,8]);
    translate([56,65,0]) cube([9,18,8]);
    translate([42,65,-8]) cube([8,18,7]);
    translate([38,-14,7]) cube([28,16.4,12]);
}
// Four independent ears keep the USB, XH and microphone clear.
module frame_c(){
    for(x=[-2,74.5]){
        block([x,0,-12.6],[1.5,65,2],"#78a4bc");
        for(yh=[[0,26],[37,28]]) block([x,yh.x,-10.6],[1.5,yh.y,36.6],"#b3d4df");
    }
    for(i=[2:5]) let(p=pcb_holes[i])
        color("#78a4bc") translate([0,0,-12.6]) linear_extrude(2) difference(){
            translate([p.x<37?-2:67.5,p.y-3]) square([8.5,6]);
            translate(p) circle(d=2.5);
        }
    // Rear bridge with a tie slot for the insulated J13 leads.
    color("#78a4bc") translate([0,0,-8]) linear_extrude(2) difference(){
        translate([52,25]) square([24,13]);
        translate([54,27]) square([3,9]);
        translate([61,27]) square([12,9]);
    }
}
// J5 at the lower short edge after a 180 deg turn. Positive local Z points into the chassis.
function servo_color(j)=["#63372d","#df5230","#ffb235"][j];
// End of each straight lead, in board coordinates.
function servo_exit(i,j)=[body_PCA.x+16.65+2.54*j,body_PCA.y+11.7+i*2.54,-34.6];
module pca_c(limit=false,spread=0){
    x=body_PCA.x; y=body_PCA.y;
    assert(abs(J5.x+6.35-x-12.5)<.001 && abs(J5.y-(y+61.5-pca_pin_inset))<.001);
    translate([0,0,-10.6-spread]) mirror([0,0,1]){
        color("#286db5") linear_extrude(1.6,convexity=8) difference(){
            translate([x,y]) square([25,61.5]);
            for(u=[x+2.75,x+22.25],v=[y+2.75,y+58.75]) translate([u,v]) circle(d=2.5);
        }
        for(i=[6:7]) let(p=pcb_holes[i]){
            assert(abs(p.y-y-2.75)<.001 && abs(p.x-x-2.75-(i-6)*19.5)<.001);
            post([p.x,p.y,1.6],4,1.5,"silver");
        }
        for(i=[0:5]) post([J5.x+2.54*i,J5.y,1.6],1.3,.6,"gold");
        for(i=[0:2]) block([x+15.4+2.54*i,y+10.5,1.6],[2.5,41,3],["#222636","#d4533d","gold"][i]);
        block([x,y+26.75,1.6],[7,8,8],"#71ae3e");
        // All 16 rows remain. Five contiguous plugs occupy the end opposite J5.
        for(i=[0:15],j=[0:2]) post([x+16.65+2.54*j,y+11.7+i*2.54,4.6],.65,5.8,"gold");
        for(i=[0:4]) let(v=y+11.7+i*2.54){
            block([x+15.4,v-1.24,4.6],[7.6,2.48,11],"#272c34");
            for(j=[0:2]) let(u=x+16.65+2.54*j)
                jumper([u,v,15.6],[u,v,24],servo_color(j),.48);
        }
        if(limit) color("orange",.22) translate([x,y,-1.5]) cube([25,61.5,21.4]);
    }
}
module servo_power(){
    for(i=[0,1]) let(c=i?"#ef5338":"#262530",v=J13.y-i*2.5){
        jumper([J13.x-1.5,v,-2.4],[50,v,-3.5],c);
        jumper([50,v,-3.5],[20,v,-14],c);
        jumper([20,v,-14],[body_PCA.x+3.5,body_PCA.y+30.75-i*3.5,-16],c);
    }
}
module pca_limit(){translate([body_PCA.x,body_PCA.y,-30.5]) cube([25,61.5,21.4]);}
