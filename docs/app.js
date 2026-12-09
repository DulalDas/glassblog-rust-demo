(async()=>{
const $=s=>document.querySelector(s);
const posts=await (await fetch('data/posts.json')).json();
const bn=n=>String(n).replace(/\d/g,d=>'০১২৩৪৫৬৭৮৯'[d]);
const stage=$('#stage');
stage.innerHTML=posts.map((p,i)=>`<article class="card" style="--ch1:${p.hue}"><span class="n">${bn(i+1)}</span><small>${p.cat}</small><h3>${p.title}</h3><p>${p.excerpt}</p><em>${bn(p.mins)} মিনিট পড়া · নমুনা পোস্ট</em></article>`).join('');
const cards=[...stage.children];
$('#dots').innerHTML=posts.map(()=>'<b></b>').join('');
const dots=[...$('#dots').children];
const cm=new Map();posts.forEach((p,i)=>{if(!cm.has(p.cat))cm.set(p.cat,{h:p.hue,i})});const cats=[...cm];
$('#chips').innerHTML=cats.map(([c,o])=>`<button class="chip" style="--c:${o.h}" data-i="${o.i}">${c}</button>`).join('');
const chips=[...$('#chips').children];
const st=await (await fetch('data/stack.json')).json();
$('#stack').innerHTML='<h4>Rust</h4><ul>'+st.rust.map(x=>`<li>${x}</li>`).join('')+'</ul><h4>Rust নয়</h4><ul>'+st.not_rust.map(x=>`<li>${x}</li>`).join('')+'</ul>';
$('#info').onclick=()=>{$('#sheet').hidden=false};$('#close').onclick=()=>{$('#sheet').hidden=true};

const {instance}=await WebAssembly.instantiateStreaming(fetch('deck.wasm'),{});
const w=instance.exports,N=posts.length,STRIDE=24;
function cardW(){return Math.min(innerWidth*.78,340)}
function layout(){const cw=cardW();document.documentElement.style.setProperty('--cw',cw+'px');document.documentElement.style.setProperty('--ch',Math.min(innerHeight*.58,460)+'px');w.set_size(cw)}
w.init(N,cardW());layout();addEventListener('resize',layout);
window.__deck={w,N};

// input: JS only forwards numbers to Rust
let drag=null,lastInput=0,moved=0,gyro=false,permAsked=false;
function setPointerFx(e){
  const r=stage.getBoundingClientRect();
  w.set_tilt((e.clientX-r.width/2)/(r.width/2),(e.clientY-r.height/2)/(r.height/2));
  w.set_light(e.clientX/r.width,e.clientY/r.height);
}
stage.addEventListener('pointerdown',e=>{
  if(!permAsked&&window.DeviceOrientationEvent&&DeviceOrientationEvent.requestPermission){permAsked=true;DeviceOrientationEvent.requestPermission().catch(()=>{})}
  stage.setPointerCapture(e.pointerId);drag={x:e.clientX,id:e.pointerId};moved=0;w.drag_start();setPointerFx(e);lastInput=performance.now();stage.style.cursor='grabbing';
});
stage.addEventListener('pointermove',e=>{
  lastInput=performance.now();
  if(drag){const dx=e.clientX-drag.x;moved=Math.max(moved,Math.abs(dx));w.drag_move(dx)}
  setPointerFx(e);
});
function up(e){
  if(!drag)return;drag=null;stage.style.cursor='grab';w.drag_end();
  if(moved<6){ // tap on a side card brings it to the front
    const el=document.elementFromPoint(e.clientX,e.clientY)?.closest('.card');
    if(el)w.goto_card(cards.indexOf(el));
  }
  w.set_tilt(0,0);lastInput=performance.now();
}
stage.addEventListener('pointerup',up);stage.addEventListener('pointercancel',up);
addEventListener('keydown',e=>{if(e.key==='ArrowRight')w.goto_card(Math.min(N-1,w.active()+1));if(e.key==='ArrowLeft')w.goto_card(Math.max(0,w.active()-1))});
chips.forEach(c=>c.onclick=()=>w.goto_card(+c.dataset.i));
addEventListener('deviceorientation',e=>{
  if(e.gamma==null||drag)return;gyro=true;
  w.set_tilt(Math.max(-1,Math.min(1,e.gamma/25)),Math.max(-1,Math.min(1,((e.beta||45)-50)/25)));
  w.set_light(.5+Math.max(-1,Math.min(1,e.gamma/25))*.4,.3+Math.max(-1,Math.min(1,((e.beta||45)-50)/25))*.3);lastInput=performance.now();
});

const reduce=matchMedia('(prefers-reduced-motion: reduce)').matches;
let shown=-1;
function frame(ms){
  const idle=(!reduce&&ms-lastInput>1800&&!gyro)?1:(!reduce&&ms-lastInput>1800?1:0);
  w.update(ms/1000,idle);
  const o=new Float32Array(w.memory.buffer,w.out_ptr(),N*STRIDE);
  for(let i=0;i<N;i++){
    const b=i*STRIDE,s=cards[i].style;
    s.transform='matrix3d('+Array.prototype.join.call(o.subarray(b,b+16),',')+')';
    s.opacity=o[b+16];s.zIndex=Math.round(o[b+17]);s.pointerEvents=o[b+16]<.05?'none':'auto';
    s.setProperty('--lx',o[b+18].toFixed(1)+'%');s.setProperty('--ly',o[b+19].toFixed(1)+'%');
  }
  const a=w.active();
  if(a!==shown){shown=a;const h=posts[a].hue;document.body.style.setProperty('--h',h);
    dots.forEach((d,i)=>d.classList.toggle('on',i===a));chips.forEach(c=>c.classList.toggle('on',+c.dataset.c===h||(posts[a].cat===c.textContent)));}
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
})();
