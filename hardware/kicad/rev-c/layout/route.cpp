#include<bits/stdc++.h>
using namespace std;
const int W=741,H=651,L=W*H,N=L*2,INF=1e9;
int dx[]={1,1,0,-1,-1,-1,0,1},dy[]={0,1,1,1,0,-1,-1,-1};
int X(int i){return i%W;}int Y(int i){return i%L/W;}int Z(int i){return i/L;}int pt(int x,int y,int z=0){return z*L+y*W+x;}
struct Pad{int i,t;string ref;};map<string,vector<Pad>> ps;map<string,int>ids;
int occ[3][N],vocc[L],parent[N],distt[N],tgt[N],dirr[N];bool vfree[L];double widths[]={.2,.32,.48};
void mark(int &v,int id){if(!v)v=id;else if(v!=id)v=-1;}
int id;string name;
void selectn(string s){name=s;if(!ids.count(s))ids[s]=ids.size()+1;id=ids[s];}
void object(double x,double y,double a,double b,int z,double r,bool pad=false){
 int R=ceil((max(a,b)+r+.85)*10);
 for(int yy=max(0,int(y*10)-R);yy<=min(H-1,int(y*10)+R);yy++)for(int xx=max(0,int(x*10)-R);xx<=min(W-1,int(x*10)+R);xx++){
 double h=max(0.,abs(x-xx*.1)-a),j=max(0.,abs(y-yy*.1)-b),d=sqrt(h*h+j*j)-r;
 int i=pt(xx,yy,z);
 for(int u=0;u<3;u++)if(d<widths[u]/2+.224)mark(occ[u][i],id);
 if(d<.55)mark(vocc[i%L],id);
 if((pad&&d<.44)||(r>.31&&d<.51))vfree[i%L]=false;
 }}
bool ok(int a){return !a||a==id;}
bool viaok(int i){return vfree[i%L]&&ok(vocc[i%L]);}
void via(int i){
 cout<<name<<" "<<X(i)*.1<<" "<<Y(i)*.1<<"\n";
 for(int z:{0,1})object(X(i)*.1,Y(i)*.1,0,0,z,.325);
}
void path(vector<int> &v,double width){
 for(int i:v)object(X(i)*.1,Y(i)*.1,0,0,Z(i),width/2);
 for(int a=0;a+1<v.size();){
 int b=a+1,u=v[a];while(b+1<v.size()&&v[b+1]-v[b]==v[a+1]-u)b++;
 int t=v[b];if(Z(u)!=Z(t))via(u);else cout<<name<<" "<<X(u)*.1<<" "<<Y(u)*.1<<" "<<X(t)*.1<<" "<<Y(t)*.1<<" "<<Z(u)<<" "<<width<<"\n";
 a=b;}
}
void route(string s,int u=0){
 selectn("/"+s);auto pads=ps[name];if(pads.size()<2)return;
 vector<int> tree;auto add=[&](Pad p){tree.push_back(p.i);if(p.t)tree.push_back(p.i+L);};
 add(pads[0]);pads.erase(pads.begin());
 while(!pads.empty()){
 fill(distt,distt+N,INF);fill(tgt,tgt+N,0);
 for(int j=0;j<pads.size();j++){auto p=pads[j];tgt[p.i]=j+1;if(p.t)tgt[p.i+L]=j+1;}
 priority_queue<pair<int,int>>q;
 for(int i:tree){distt[i]=0;parent[i]=-1;dirr[i]=-1;q.push({0,i});}
 int end=-1;
 while(q.size()){
 auto [neg,i]=q.top();q.pop();int D=-neg;if(distt[i]!=D)continue;
 if(tgt[i]){end=i;break;}
 for(int d=0;d<=8;d++){
 int j,c;if(d<8){j=i+dx[d]+dy[d]*W;if(!ok(occ[u][j]))continue;
 c=(d%2?14:10)+(Z(i)?3:0);
 if(dirr[i]>=0&&dirr[i]!=8&&d!=dirr[i]){int t=abs(d-dirr[i]);c+=min(t,8-t)==1?42:130;}
 }else{if(!viaok(i))continue;j=i<L?i+L:i-L;c=1050;}
 if(distt[j]>D+c){parent[j]=i;distt[j]=D+c;dirr[j]=d;q.push({-D-c,j});}
 }}
 if(end<0){if(u){u--;continue;}cerr<<"FAILED "<<s<<" "<<pads[0].ref<<" "<<pads.size()<<endl;return;}
 vector<int>v;for(int i=end;i>=0;i=parent[i]){v.push_back(i);tree.push_back(i);}
 int j=tgt[end]-1;add(pads[j]);pads.erase(pads.begin()+j);path(v,widths[u]);
 }}
int main(){
 fill(vfree,vfree+L,true);for(int i=0;i<N;i++){int x=X(i),y=Y(i);if(x<12||x>728||y<12||y>622||(y>=456&&y<=476&&x>=14&&x<=30)||(x>=72&&x<=348&&y>=42&&y<92)||min(x,740-x)+min(y,650-y)<30){for(auto &a:occ)a[i]=-1;vfree[i%L]=false;}}
 string s,t;double x,y,w,h;int th,c;
 while(cin>>s>>t>>x>>y>>w>>h>>th>>c){selectn(s);int i=pt(round(x*10),round(y*10));ps[s].push_back({i,th,t});
 if(t=="H3"||t=="H4"||t=="H5"||t=="H6") w=h=6; // M2 hardware clearance
 for(int z=0;z<=th;z++)object(x,y,c?0:w/2,c?0:h/2,z,c?w/2+(s=="/NPTH"?.1:0):0,true);}
 // J20 connects directly to the flying leads from the amp.
 for(int i=0;i<12;i++) route("ELE"+to_string(i));
 route("UBEC_5V",2);
 route("ESP_VIN",2);
 route("AMP_VDD",2);
 selectn("/GND");
 for(auto p:ps[name])if(!p.t){
 int best=INF,bd=0,bl=0;
 for(int d=0;d<8;d++)for(int j=1;j<=25;j++){int i=p.i+(dx[d]+W*dy[d])*j;if(!ok(occ[0][i]))break;
 if(viaok(i)){int score=j*(d%2?14:10)+(d%2?50:0);if(score<best){bd=d;bl=j;best=score;}break;}}
 if(!bl){cerr<<"no GND via "<<p.ref<<endl;continue;}
 vector<int>v;for(int j=0;j<=bl;j++)v.push_back(p.i+(dx[bd]+W*dy[bd])*j);path(v,.2);via(v.back());}
 // Tie the U3 ground pocket to the return plane near C5 before routing signals.
 auto ground=ps["/GND"]; ps["/GND"].clear();
 for(auto p:ground)if(p.ref=="U3.7"||p.ref=="C5.2")ps["/GND"].push_back(p);
 route("GND",1); ps["/GND"]=ground;
 for(auto s:{"AMP_SD_IO","AMP_LRC_5","AMP_BCLK_5","AMP_DIN_5","SD_BUF","AMP_SD","AMP_BCLK","AMP_LRC","AMP_DIN"})route(s);
 route("PCA_OE");
 route("3V3",1);
 for(auto s:{"MIC_SCK","MIC_WS","MIC_SD","SCL","SDA","RADAR_B_SDA","RADAR_B_SCL","RADAR_B_OUT","RADAR_A_OUT","IMU_INT","TOUCH_IRQ","EXP_GPIO2","EXP_GPIO39","EXP_GPIO40","EXP_GPIO21"})route(s);

 selectn("/GND");
 for(int yy=32;yy<H-16;yy+=32)for(int xx=18;xx<W-16;xx+=35){

  if(xx<185 && yy>570)continue; // Avoid isolated patches near the J5 fanout
  int base=pt(xx,yy);if(!viaok(base))continue;
  bool clear=true;
  for(int d=0;d<8;d++)if(!viaok(base+3*(dx[d]+dy[d]*W)))clear=false;
  if(clear)via(base);
 }
}
