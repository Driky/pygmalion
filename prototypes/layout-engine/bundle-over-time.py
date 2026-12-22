s=open('page.html').read()
def r(a,b,c=1):
    global s
    assert a in s,a[:60]; s=s.replace(a,b,c)
r('PROTOTYPE: TALA or Shoal','PROTOTYPE: layout over time')
r('<h1>TALA or Shoal?','<h1>How should a Diagram change over time?')
i=s.index('<p>Both engines');j=s.index('<div class="row" id="dia">')
s=s[:i]+'<p>The same Timeline, three ways. Press Play, then turn on the early insert and play again. The view never moves, so everything you see move really moves. Dashed outlines, once the early insert is on, show where Nodes were at this moment before that edit.</p>\n'+s[j:]
r('<div class="row" id="dirs"><b>Direction</b></div><div class="row" id="modes"><b>On a change</b></div>','<div class="row" id="eng"><b>Engine</b></div><div class="row" id="re"><b>Lay out again</b></div>')
i=s.index('<div class="row"><b>By hand</b>');j=s.index('<div class="panes"')
s=s[:i]+'<div class="row"><b>Playback</b><button id="play">Play</button><label>Transition <input type="range" id="dur" min="300" max="3000" value="1400" step="100"> <span id="dv">1.4 s</span></label></div>\n'+s[j:]
r('class="panes"','class="panes stack"')
r('.panes.stack svg{height:440px}','.panes.stack svg{height:300px}.ghost{fill:none;stroke:var(--bad);stroke-dasharray:4 4;opacity:.7}')
r('<script>/*SCENES*/</script>','<script>/*SCENES*/</script><script>/*OVERTIME*/</script>')
# logic
i=s.index("const MODES=");j=s.index("async function load()")
s=s[:i]+"""let W;const S={d:DIAGRAMS[0],k:0,ins:false,engine:'shoal',re:new Set()};
const EN={hold:{name:'Hold',sub:'nothing already there moves; the new Node takes a free spot'},room:{name:'Make room',sub:'Nodes shift to open a gap, and never change order (rough algorithm)'},again:{name:'Lay out again',sub:'a new layout at every step, lined up with the one before'}};
"""+s[j:]
i=s.index("const list=()=>");j=s.index("const bb=o=>")
s=s[:i]+"""const list=()=>story(S.d,S.ins);let T;
function compute(){T??=makeOverTime(call,story);for(const h in EN){const e=EN[h];e.err=null;try{const re=h==='again'?new Set():S.re;e.base=T.solve(S.d,S.engine,h,false,re);e.all=S.ins?T.solve(S.d,S.engine,h,true,re):e.base;const u={boxes:{},routes:{}};[...e.all,...e.base].forEach((s,i)=>{for(const k in s.out.boxes)u.boxes[i+k]=s.out.boxes[k];for(const k in s.out.routes)u.routes[i+k]=s.out.routes[k]});e.view=bb(u)}catch(x){e.err=x.message;e.all=null}}}
function go(k,re){if(re||!EN.hold.all)compute();const from=S.k;S.k=k;for(const h in EN){const e=EN[h];if(!e.all){e.cur=null;paint(h);continue}const s=e.all[k],old=!re&&k!==from?e.cur:null;e.prevS=k?e.all[k-1]:null;e.cur={...s,pins:{}};e.old=e.prevS;animate(h,old,e.cur)}ui()}
let tm;function play(){clearTimeout(tm);go(0);let k=0;const next=()=>{if(++k<list().length){go(k);tm=setTimeout(next,+$('#dur').value+900)}};tm=setTimeout(next,900)}
"""+s[j:]
r("(now-t0)/1000)","(now-t0)/+$('#dur').value)")
r("va=bb(a.out),vb=bb(b.out),","")
r("mix(va,vb,s),true","0,true")
r("e.vb=vb||bb(o)","e.vb=e.view")
r("const box=(n,cl)=>","if(S.ins&&S.k>=S.d.insert[2]&&!moving){const b=e.base[Math.max(S.k-1,S.d.insert[2]-1)];for(const n of b.g.nodes)if(!n.container){const r=b.out.boxes[n.id];el('rect',{class:'ghost',x:r[0]-3,y:r[1]-3,width:r[2]+6,height:r[3]+6,rx:8},svg)}}\n const box=(n,cl)=>")
r(";g.onpointerdown=ev=>drag(ev,en,n.id)","")
r("cursor:grab}","}",2)
i=s.index("function stats(en)");j=s.index("load().then")
s=s[:i]+"""function stats(h){const e=EN[h],m=e.cur.m,f=x=>`<b>${x.n} of ${x.of}</b>`+(x.n?`, ${x.mean} px on average, ${x.flips}% of pairs changed order`:'');const bad=m.overlaps+m.escapes;e.st.innerHTML=`<b>${m.crossings}</b> crossings · <b>${m.bends}</b> bends · ${Math.round(m.width)} × ${Math.round(m.height)}${bad?` · <span class="bad">${bad} overlaps</span>`:''}${e.prevS?`<br>Moved in this Transition: ${f(moved(e.prevS,e.cur))}`:''}${S.ins&&S.k>=S.d.insert[2]?`<br>Moved at this moment by the early insert: ${f(moved(e.base[Math.max(S.k-1,S.d.insert[2]-1)],e.cur))}`:''}`}
function btn(p,t,on,f,title){const b=document.createElement('button');b.textContent=t;b.setAttribute('aria-pressed',on);if(title)b.title=title;b.onclick=()=>{clearTimeout(tm);f()};p.append(b)}
function ui(){const keep=n=>{while(n.children.length>1)n.lastChild.remove();return n};let p=keep($('#dia'));DIAGRAMS.forEach(d=>btn(p,d.name,d===S.d,()=>{S.d=d;S.re.clear();S.ins=false;go(0,1)},d.note));
 p=keep($('#steps'));list().forEach((s,i)=>btn(p,s.name,i===S.k,()=>go(i)));btn(p,'Early insert',S.ins,()=>{S.ins=!S.ins;go(S.ins?S.k+(S.k>=S.d.insert[2]):Math.max(0,S.k-(S.k>=S.d.insert[2])),1)},'Go back and insert a Node before the second step');
 p=keep($('#eng'));[['shoal','Shoal'],['tala','TALA']].forEach(([v,t])=>btn(p,t,v===S.engine,()=>{S.engine=v;go(S.k,1)}));
 p=keep($('#re'));S.d.steps.slice(1).forEach(([n])=>btn(p,'at "'+n+'"',S.re.has(n),()=>{S.re.has(n)?S.re.delete(n):S.re.add(n);go(S.k,1)},'Top two panes: the author asks for a new layout in this Transition'))}
$('#play').onclick=play;$('#dur').oninput=()=>$('#dv').textContent=(+$('#dur').value/1000).toFixed(1)+' s';
for(const k in EN){const s=document.createElement('section');s.innerHTML=`<header><h2>${EN[k].name}</h2><span>${EN[k].sub}</span></header>`;EN[k].svg=el('svg',{role:'img','aria-label':EN[k].name+' arrangement'},s);EN[k].st=document.createElement('div');EN[k].st.className='st';s.append(EN[k].st);$('#panes').append(s)}
"""+s[j:]
i=s.index("load().then");j=s.index("go(+(h.get('k')")
s=s[:i]+"load().then(()=>{const h=new URLSearchParams(location.hash.slice(1));if(h.get('d'))S.d=DIAGRAMS.find(d=>d.id===h.get('d'));if(h.get('e'))S.engine=h.get('e');if(h.get('i'))S.ins=true;if(h.get('re'))S.re.add(S.d.steps.at(-1)[0]);"+s[j:]
s=s.replace("S.sel===n.id?'sel':'',","")
src=open('tala-or-shoal.html').read();import re
w=re.search(r'id="wasm"[^>]*>([^<]*)<',src).group(1)
r('[sample(a.out.routes[k]),sample(b.out.routes[k])]','pairUp(a.out.routes[k],b.out.routes[k])')
s=s.replace('/*SCENES*/',open('scenes.js').read()).replace('/*OVERTIME*/',open('morph.js').read()+open('over-time.js').read()).replace('/*WASM*/',w)
open('over-time.html','w').write(s)
