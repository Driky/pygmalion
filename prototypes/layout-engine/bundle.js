const fs=require('fs'),z=require('zlib');const w=z.gzipSync(fs.readFileSync(__dirname+'/target/wasm32-unknown-unknown/release/layout_prototype.wasm'),{level:9}).toString('base64');
const h=fs.readFileSync(__dirname+'/page.html','utf8').replace('/*SCENES*/',()=>fs.readFileSync(__dirname+'/scenes.js','utf8')).replace('/*WASM*/',()=>w);
fs.writeFileSync(__dirname+'/tala-or-shoal.html',h);console.log((h.length/1e6).toFixed(1)+' MB');
