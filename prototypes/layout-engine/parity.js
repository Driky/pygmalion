// Do our boxes match upstream D2 v0.10.1, the version the port follows? Label sizes differ slightly, so compare shape only.
const fs=require('fs');const {run}=require('./probe.js');const {DIAGRAMS,story}=require('./scenes.js');
for(const d of DIAGRAMS)story(d).forEach((st,i)=>{const r=run({engine:'tala',mode:'fresh',dir:d.dir,seeds:[1,2,3],nodes:st.nodes,edges:st.edges});
 const svg=fs.readFileSync(`${process.argv[2]}/${d.id}-${i}.svg`,'utf8');const got={};const re=/<text x="([\d.-]+)" y="([\d.-]+)"[^>]*class="text-bold[^>]*>([^<]*)</g;let m;while(m=re.exec(svg))got[m[3]]=[+m[1],+m[2]-5.5];
 const L=st.nodes.filter(n=>!n.container&&got[n.label]);const a=L.map(n=>{const b=r.out.boxes[n.id];return[b[0]+b[2]/2,b[1]+b[3]/2]}),b=L.map(n=>got[n.label]);
 const med=v=>v.sort((x,y)=>x-y)[v.length>>1];const s=[0,1].map(k=>med(a.map((p,i)=>b[i][k]-p[k])));const off=a.map((p,i)=>Math.hypot(b[i][0]-p[0]-s[0],b[i][1]-p[1]-s[1]));
 console.log(d.id,st.name,'matched',L.length,'of',st.nodes.filter(n=>!n.container).length,'same place',off.filter(x=>x<4).length,'mean diff',Math.round(off.reduce((a,b)=>a+b,0)/off.length))});
