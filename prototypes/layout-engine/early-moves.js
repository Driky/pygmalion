// PROTOTYPE. node early-moves.js [plans.json]: per step, how many Nodes move, and how many of them had room to stay where they were.
const fs=require('fs'),vm=require('vm'),c=vm.createContext({console,JSON});vm.runInContext(['scenes.js','situations.js'].map(f=>fs.readFileSync(__dirname+'/'+f,'utf8')).join('\n')+';this.S=SITUATIONS',c);
const P=JSON.parse(fs.readFileSync(process.argv[2]||__dirname+'/plans.json'));
for(const s of c.S)for(const e of['tala','shoal']){const p=P[s.id+'|'+e];if(!p)continue;const L=s.list(false),mv=[],x=[];let sum=0;
 L.forEach((g,i)=>{x.push(p[i].m.crossings);if(!i)return;const a=p[i-1].out.boxes,b=p[i].out.boxes;const m=g.nodes.filter(n=>!n.container&&a[n.id]&&b[n.id]&&Math.hypot(a[n.id][0]-b[n.id][0],a[n.id][1]-b[n.id][1])>2);sum+=m.length;
  // the step is needless if keeping every old Node still leaves the new ones clear where they are, relative to a neighbour
  mv.push(m.length)});
 const loose=L.map(g=>g.nodes.filter(n=>!n.container&&!g.edges.some(e=>e.s===n.id||e.t===n.id)).map(n=>n.id).join('/')).map((v,i)=>v&&i+':'+v).filter(Boolean);
 console.log((s.id+'|'+e).padEnd(16),'moved',String(sum).padStart(3),'['+mv.join(' ')+']','crossings ['+x.join(' ')+']',e==='tala'&&loose.length?'loose '+loose.join(' '):'')}
