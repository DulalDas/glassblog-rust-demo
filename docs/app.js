(async()=>{
const $=s=>document.querySelector(s);
// content from the Rust (Axum) API
const posts=await (await fetch('data/posts.json')).json();
$('#list').innerHTML=posts.map(p=>`<article class="card glass" style="--h:${p.hue}"><small>${p.cat}</small><h3>${p.title}</h3><p>${p.excerpt}</p><em>${p.mins} মিনিট পড়া</em></article>`).join('');
const cats=[...new Map(posts.map(p=>[p.cat,p.hue]))];
$('#chips').innerHTML=cats.map(([c,h])=>`<span class="chip" style="--h:${h}">${c}</span>`).join('');
const st=await (await fetch('data/stack.json')).json();
$('#stack').innerHTML='<h4>Rust</h4><ul>'+st.rust.map(x=>`<li>${x}</li>`).join('')+'</ul><h4>Rust নয়</h4><ul>'+st.not_rust.map(x=>`<li>${x}</li>`).join('')+'</ul>';

// 3D: Rust WASM computes everything, JS only draws
const cv=$('#gl'),gl=cv.getContext('webgl',{alpha:true,antialias:true,premultipliedAlpha:false});
if(!gl)return;
const {instance}=await WebAssembly.instantiateStreaming(fetch('scene.wasm'),{});
const w=instance.exports;w.init();
const mem=()=>w.memory.buffer;
const knot=new Float32Array(mem(),w.knot_ptr(),w.knot_verts()*6).slice();
const sph=new Float32Array(mem(),w.sphere_ptr(),w.sphere_verts()*6).slice();
const N=w.instances();
function sh(t,src){const o=gl.createShader(t);gl.shaderSource(o,src);gl.compileShader(o);if(!gl.getShaderParameter(o,gl.COMPILE_STATUS))console.error(gl.getShaderInfoLog(o));return o}
const pr=gl.createProgram();
gl.attachShader(pr,sh(gl.VERTEX_SHADER,`attribute vec3 p,n;uniform mat4 m,v,pj;uniform float k;varying vec3 N,W;
void main(){vec4 w=m*vec4(p,1.);W=w.xyz;N=mat3(m)*n/k;gl_Position=pj*v*w;}`));
gl.attachShader(pr,sh(gl.FRAGMENT_SHADER,`precision mediump float;varying vec3 N,W;uniform vec3 eye;uniform float t,hue;
vec3 pal(float x){return .5+.5*cos(6.2831*(x+vec3(0.,.33,.67)));}
void main(){vec3 n=normalize(N),vv=normalize(eye-W);float f=pow(1.-abs(dot(n,vv)),1.6);
vec3 L=normalize(vec3(-.5,.8,.6));float sp=pow(max(dot(reflect(-L,n),vv),0.),60.);
vec3 irid=pal(f*.8+hue+n.y*.2+t*.03);
vec3 c=mix(vec3(.45,.6,1.)*.5,irid,f)+sp;
gl_FragColor=vec4(c,clamp(.38+f*.7+sp,0.,1.));}`));
gl.linkProgram(pr);gl.useProgram(pr);
function buf(d){const b=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,b);gl.bufferData(gl.ARRAY_BUFFER,d,gl.STATIC_DRAW);return b}
const kb=buf(knot),sb=buf(sph);
const U=n=>gl.getUniformLocation(pr,n),ap=gl.getAttribLocation(pr,'p'),an=gl.getAttribLocation(pr,'n');
gl.enableVertexAttribArray(ap);gl.enableVertexAttribArray(an);
gl.enable(gl.BLEND);gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);gl.clearColor(0,0,0,0);
function persp(fy,a,n,f){const t=1/Math.tan(fy/2);return new Float32Array([t/a,0,0,0,0,t,0,0,0,0,(f+n)/(n-f),-1,0,0,2*f*n/(n-f),0])}
function trans(z,y){return new Float32Array([1,0,0,0,0,1,0,0,0,0,1,0,0,y||0,z,1])}
let px=0,py=0,tx=0,ty=0;
addEventListener('pointermove',e=>{tx=e.clientX/innerWidth*2-1;ty=-(e.clientY/innerHeight*2-1)});
addEventListener('deviceorientation',e=>{if(e.gamma!=null){tx=Math.max(-1,Math.min(1,e.gamma/30));ty=Math.max(-1,Math.min(1,(e.beta-45)/30))}});
function size(){const d=Math.min(devicePixelRatio||1,2);cv.width=innerWidth*d;cv.height=innerHeight*d;gl.viewport(0,0,cv.width,cv.height)}
addEventListener('resize',size);size();
const reduce=matchMedia('(prefers-reduced-motion: reduce)').matches;
function frame(ms){
 const t=ms/1000;px+=(tx-px)*.06;py+=(ty-py)*.06;
 const sc=Math.min(1,scrollY/(innerHeight*1.2));
 w.update(reduce?0:t,px,py,sc);
 const mats=new Float32Array(mem(),w.mats_ptr(),N*16);
 gl.clear(gl.COLOR_BUFFER_BIT);
 const a=cv.width/cv.height,portrait=a<1;
 gl.uniformMatrix4fv(U('pj'),false,persp(.9,a,.1,50));
 gl.uniformMatrix4fv(U('v'),false,trans(portrait?-10:-7.5,portrait?1.4:0));
 gl.uniform3f(U('eye'),0,0,portrait?10:7.5);gl.uniform1f(U('t'),t);
 for(let i=0;i<N;i++){
  const b=i?sb:kb,cnt=i?sph.length/6:knot.length/6;
  gl.bindBuffer(gl.ARRAY_BUFFER,b);gl.vertexAttribPointer(ap,3,gl.FLOAT,false,24,0);gl.vertexAttribPointer(an,3,gl.FLOAT,false,24,12);
  const m=mats.subarray(i*16,i*16+16);
  gl.uniformMatrix4fv(U('m'),false,m);gl.uniform1f(U('k'),Math.hypot(m[0],m[1],m[2]));gl.uniform1f(U('hue'),i*.13);
  gl.drawArrays(gl.TRIANGLES,0,cnt);
 }
 requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
})();
