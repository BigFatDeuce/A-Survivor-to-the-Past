'use strict';
// Onglet « Banc d'essai » : le vrai jeu dans la page (live.html), la panoplie du heros, et les mesures d'une minute faites par des
// fils du navigateur (measure.js) avec le meme code. `S`, `$`, `esc`, `icon`, `fr`... viennent de page.js.

/* ---- mesures sans image ---- */
const pool=()=>({hands:[],queue:[],done:new Map(),v:'',failed:'',
 open(v,dir='bench'){
  if(!v||this.v===v)return;
  this.hands.forEach(h=>h.w.terminate());this.done.clear();this.queue=[];this.failed='';this.v=v;
  // un fil par paire de coeurs : le jeu a l'ecran garde les siens
  const n=Math.max(1,Math.min(4,Math.floor((navigator.hardwareConcurrency||4)/2)));
  const code=WebAssembly.compileStreaming(fetch(`/${dir}/game_bg.wasm?v=${v}`));
  this.hands=Array.from({length:n},()=>{
   const h={w:new Worker('/measure.js',{type:'module'}),job:null};
   h.w.onmessage=({data:d})=>{const j=h.job;h.job=null;d.error?(this.failed=d.error,this.done.delete(j.key),j.no(Error(d.error))):j.ok(d.got);this.pump()};
   h.w.onerror=e=>{this.failed=e.message||'mesure impossible'};
   return h});
  code.then(module=>this.hands.forEach(h=>h.w.postMessage({open:{v,module,dir}}))).catch(e=>this.failed=String(e.message||e));
 },
 ask(what,q,prio=1,group='banc'){
  const key=what+JSON.stringify(q), had=this.done.get(key);
  if(had){had.prio=Math.max(had.prio,prio);had.group=group;return had.p}
  const j={key,what,q,prio,group};j.p=new Promise((ok,no)=>{j.ok=ok;j.no=no});j.p.catch(()=>{});
  this.done.set(key,j);this.queue.push(j);
  if(this.done.size>2000)this.done.delete(this.done.keys().next().value);
  this.pump();return j.p},
 pump(){for(const h of this.hands)if(!h.job&&this.queue.length){
  let k=0;this.queue.forEach((j,i)=>{if(j.prio>this.queue[k].prio)k=i});
  const j=h.job=this.queue.splice(k,1)[0];h.w.postMessage({what:j.what,ask:j.q})}},
 // les questions pas encore posees d'un reglage abandonne
 drop(group){this.queue=this.queue.filter(j=>{if(j.group!==group)return true;this.done.delete(j.key);j.no(Error('abandon'));return false})}});
// `Past` : la version du jeu gardee avant les derniers changements (`lab.py avant`), ouverte quand on s'y compare
const Pool=pool(), Past=pool();

const Bench=(()=>{
const clone=x=>JSON.parse(JSON.stringify(x)), sum=(a,b)=>a+b, mean=L=>L.length?L.reduce(sum,0)/L.length:0;
const BARE={items:{},bonus:{},caps:true,char:'',set:'',shop:false,fairy:false,relics:[],card:{damage:0,area:0,cooldown:0,amount:0}};
// `tuned` : essais d'equilibrage des autres armes ; `all` : grille de toutes les armes (0 : fermee, sinon leur niveau, 99 : le dernier)
const DEF={w:'hammer',lv:1,mode:'none',mine:BARE,extra:[],tweak:{},tuned:{},all:0,scene:'grid',who:'robot',boss:'ganon',map:'swamp',at:330,crowd:120,hp:1,foe:'buzz_blob',distance:60,angle:0,big:false,seed:1,ref:'one'};
// la situation de chaque mesure d'une minute : la meme que dans les grands tableaux
const STD={who:'robot',map:'swamp',at:330,crowd:120,enemy_hp:1,foe:'buzz_blob',boss:'ganon',angle:0,big:false,seed:1};
const SCENES={grid:'Ennemis autour',target:'Une cible',crowd:'Foule',boss:'Boss',boss_crowd:'Boss et foule',stage:'Vraie vague'};
const ABOUT={grid:'Des ennemis immobiles tout autour : la zone se lit d’un coup d’œil.',target:'Un seul ennemi, à la distance et du côté que tu veux.',crowd:'Une foule qui poursuit le héros et ne meurt jamais.',
 boss:'Le boss se bat pour de vrai, seul à seul, avec une vie sans fin.',boss_crowd:'Le même boss au milieu de la foule.',stage:'La vraie horde du stage à ce moment-là : elle arrive, meurt et revient.'};
const STEP_SECS=5, CARD={damage:['Dégâts',.3],area:['Zone',.2],cooldown:['Recharge',.08],amount:['Projectile',1]};
const TWEAK={damage:['Dégâts',.25,3],cooldown:['Temps entre deux attaques',.4,2],area:['Zone',.4,2.5],boss:['Dégâts aux boss',.25,3],speed:['Vitesse des tirs',.4,2.5],duration:['Durée',.4,2.5],amount:['Projectiles en plus',-3,5],pierce:['Ennemis traversés en plus',-3,8]};
const RANGE={Might:[-50,150,5],Area:[-50,150,5],Cooldown:[-30,50,1],Amount:[-2,6,1],Speed:[-50,150,5],Duration:[-50,175,5],Luck:[-50,150,5]};
let B=clone(DEF), pin=null, side=false, cycle=0, most=null, tiers={}, shots=[], made=false, live=false, open={}, find='', pickKind='chars', note='';
const VIEW={zones:true,bodies:true,area:true,rings:true,numbers:true,zoom:1,speed:1,paused:false,sound:0};

/* ---- ce que porte le heros ---- */
const levels=b=>{const w=arm(b.w);return w.source?arm(w.source):w};
/** Toutes les etapes d'une arme : ses niveaux, puis ses fusions. */
const steps=b=>{const o=levels(b);return[...Array.from({length:o.levels},(_,k)=>({w:o.id,lv:k+1})),...S.weapons.filter(w=>w.source===o.id).map(w=>({w:w.id,lv:1}))]};
const moved=t=>Object.entries(t).filter(([k,v])=>v!==(k==='amount'||k==='pierce'?0:1));
/** La panoplie du moment avec une autre arme. Un essai d'equilibrage reste a l'arme pour laquelle il a ete fait. */
const worn=(w,lv)=>w===B.w?{...B,lv}:{...B,w,lv,tweak:B.tuned[w]||{},extra:B.extra.filter(e=>e[0]!==w)};
function wear(w,lv){
 const b=worn(w,lv);
 if(w!==B.w){b.tuned={...B.tuned};delete b.tuned[w];if(moved(B.tweak).length)b.tuned[B.w]=B.tweak}
 B=b}
const stepName=s=>arm(s.w).fusion?arm(s.w).name:`Niveau ${s.lv}`;
const caps=()=>Object.fromEntries(S.stats.filter(s=>s.fight&&s.cap!=null).map(s=>[s.id,s.cap]));
/** Objets, bonus, maximums et cartes d'une panoplie. */
function gear(b){
 if(b.mode==='cap')return{...BARE,bonus:caps()};
 if(b.mode==='free')return{...BARE,bonus:Object.fromEntries((most||[]).filter(([s])=>stat(s)?.fight)),caps:false};
 return b.mode==='mine'?b.mine:BARE}
/** Tous les bonus hors objets : personnage ou lot, boutique, fee, reliques, puis ce qui est regle a la main. */
const others=g=>[...(g.set?S.sets.find(s=>s.id===g.set)?.stats:g.char?S.chars.find(c=>c.id===g.char)?.stats:null)||[],...g.shop?S.shop:[],...g.fairy?S.fairy:[],...g.relics.flatMap(r=>S.relics.find(x=>x.id===r)?.stats||[])];
const totals=g=>gather([...others(g),...Object.entries(g.bonus),...Object.entries(g.items).flatMap(([i,l])=>itemStats(i,l))]);
const better=(s,v)=>s==='Cooldown'||s==='DashCooldown'?-v:v;
const counted=(g,s,v)=>{const c=stat(s)?.cap;return g.caps&&c!=null&&better(s,v)>better(s,c)?c:v};
const setup=(b,over)=>{
 const g=gear(b), k=g.card;
 return{weapons:[[b.w,b.lv],...b.extra],items:Object.entries(g.items).filter(x=>x[1]),stats:Object.entries(gather([...others(g),...Object.entries(g.bonus)])).filter(x=>x[1]),
  card:{damage:.3*k.damage,area:.2*k.area,cooldown:.08*k.cooldown,amount:k.amount},caps:g.caps,tweak:moved(b.tweak),
  scene:b.scene,who:b.who,boss:b.boss,map:b.map,at:b.at,crowd:b.crowd,enemy_hp:b.hp,foe:b.foe,distance:b.distance,angle:b.angle,big:b.big,seed:b.seed,...over}};
/** Tout se compare au meme reglage dans la version d'avant. */
const before=()=>B.ref==='old'&&!!S.bench.old;
/** Le reglage auquel tout se compare. */
function ref(){
 if(before())return B;
 const bare={...B,mode:'none',extra:[],tweak:{}};
 if(B.ref==='pin'&&pin)return{...B,...clone(pin)};
 const o=levels(B);
 return B.ref==='bare'?bare:{...bare,w:o.id,lv:B.ref==='max'?o.levels:1}}
const refName=()=>before()?'avant les changements':B.ref==='pin'&&pin?`épinglé : ${pinName()}`:{bare:'sans bonus',max:`${levels(B).name}, dernier niveau, sans bonus`,one:'niveau 1, sans bonus'}[B.ref];
const MODE={none:'sans bonus',cap:'bonus au cap',free:'sans cap',mine:'ma panoplie'};
const pinName=()=>`${arm(pin.w).name}${arm(pin.w).fusion?'':` niv. ${pin.lv}`}, ${MODE[pin.mode]}`;

/* ---- jeu a l'ecran ---- */
const text=k=>JSON.stringify(setup(k?ref():B));
const api=s=>{try{return s.f.contentWindow.banc}catch{return null}};
function fit(s){
 // toujours un multiple exact de l'ecran du jeu (640 x 360), puis ramene a la place : meme vue que dans une partie
 const w=s.el.clientWidth, d=devicePixelRatio||1;if(!w)return;
 const n=Math.max(2,Math.min(4,Math.ceil(w*d/640-.01))), c=640*n/d;
 Object.assign(s.f.style,{width:c+'px',height:c*9/16+'px',transform:`scale(${w/c})`})}
const watch=new ResizeObserver(L=>L.forEach(e=>{const s=shots.find(s=>s.el===e.target);if(s)fit(s)}));
function screens(){
 const box=$('#screens'), n=side?2:1;if(!box)return;
 if(!S.bench.v){box.innerHTML=`<div class="shot"><div class="wait">${S.bench.error?`<b>Le jeu du banc ne se prépare pas.</b><pre style="text-align:left">${esc(S.bench.error.slice(-700))}</pre>`:`${icon('link/walk_side')}<span>Le jeu se prépare pour cette page.<br>Quelques minutes, seulement quand il a changé.</span>`}</div></div>`;shots=[];return}
 const past=side&&before();
 if(shots.length!==n||shots.v!==S.bench.v||shots.past!==past){
  watch.disconnect();box.innerHTML='';shots=[];shots.v=S.bench.v;shots.past=past;
  for(let k=0;k<n;k++){
   const el=document.createElement('div'), f=document.createElement('iframe'), sent=text(k);
   el.className='shot';f.title='Le jeu';f.allow='autoplay; fullscreen; gamepad';f.onload=()=>f.contentWindow.addEventListener('keydown',leave,true);
   f.src=`/live.html?${k&&past?'avant&v='+S.bench.old:'v='+S.bench.v}#s=`+encodeURIComponent(JSON.stringify({setup:JSON.parse(sent),view:VIEW}));
   el.append(f);el.insertAdjacentHTML('beforeend',`<span class="name ${k?'r':''}"></span>`);
   box.append(el);shots.push({el,f,sent,ready:false});watch.observe(el);fit(shots[k])}}
 box.className='screens'+(side?' two':'')+(B.who==='me'?' play':'');names()}
function names(){shots.forEach((s,k)=>{const b=k?ref():B;$('.name',s.el).textContent=(k?before()?'Avant : ':'Référence : ':before()&&side?'Maintenant : ':'')+`${arm(b.w).name}${arm(b.w).fusion?'':`, niveau ${b.lv}`}${b.mode==='none'?'':', '+MODE[b.mode]}`})}
/** Envoie au jeu ce qui a change ; `force` recommence la scene. */
function send(force){shots.forEach((s,k)=>{const t=text(k);if(s.ready&&(force||t!==s.sent)){s.sent=t;api(s)?.set(t)}});names()}
const look=()=>shots.forEach(s=>s.ready&&api(s)?.view(JSON.stringify({...VIEW,paused:VIEW.paused||!live})));
let later;
/** Une chose a change : le jeu suit, puis les mesures. */
// plein ecran ; la ou le navigateur le refuse (iPhone), le banc prend toute la page
function wide(on){
 $('.stage')?.classList.toggle('wide',on);document.body.style.overflow=on?'hidden':'';
 if(on)$('.stage').requestFullscreen?.().catch(()=>{});else if(document.fullscreenElement)document.exitFullscreen()}
addEventListener('fullscreenchange',()=>{if(!document.fullscreenElement)wide(false)});
const leave=e=>{if(e.key==='Escape'&&$('.stage.wide'))wide(false)};
addEventListener('keydown',leave);
function changed(full=true){
 // la grille suit le niveau de l'arme a l'ecran
 if(B.all&&!cycle&&!arm(B.w).fusion&&B.lv!==levelIn(arm(B.w)))B.all=B.lv===arm(B.w).levels?99:B.lv;
 clearTimeout(later);later=setTimeout(()=>{send();measures();link()},full?0:140);
 if(full)draw()}
const tick=()=>{
 if(!live||!shots.length)return;
 for(const[k,s]of shots.entries()){
  if(!s.ready&&api(s)?.state('')){s.ready=true;const t=text(k);if(t!==s.sent){s.sent=t;api(s).set(t)}look()}}
 const s=shots[0].ready&&api(shots[0])?.state('');if(s)meter(JSON.parse(s),shots[1]?.ready&&api(shots[1]).state(''));
 if(cycle&&!VIEW.paused&&Date.now()-cycle>STEP_SECS*1000/Math.min(1,VIEW.speed)){const L=steps(B),i=L.findIndex(x=>x.w===B.w&&x.lv===B.lv),n=L[(i+1)%L.length];wear(n.w,n.lv);cycle=Date.now();changed()}};
setInterval(tick,200);

/* ---- compteur en direct ---- */
const bossy=()=>B.scene==='boss'||B.scene==='boss_crowd';
function meter(m,other){
 const el=$('#meter');if(!el)return;
 const pick=bossy()?1:0, E=m.each.slice(-60), top=Math.max(1,...E.map(e=>e[0])), o=other&&JSON.parse(other);
 const last=m.each.slice(-4,-1).map(e=>e[pick]), W=100/60, hue=['var(--foule)','var(--boss)'];
 const val=m[pick?'boss':'dps'], full=m.secs>=60;
 const rows=[...m.rows].sort((a,b)=>b.dps-a.dps), all=Math.max(1e-9,m.dps);
 const now=M.now.ecran, was=M.ref.ecran, n1=v=>fr(v,v<100?1:0);
 el.innerHTML=`<div><div class="big num">${m.secs<3?'…':n1(val)}</div><span class="soft small">dégâts/s ${pick?'au boss ':''}sur ${full?time(m.secs):fr(m.secs)+' s'}${o&&o.secs>=3?`, référence <b class="num">${n1(o[pick?'boss':'dps'])}</b>`:''}<br>${now?.t===turn?`sur 1 minute : <b class="num" style="color:var(--ink)">${n1(now.v)}</b>${was?.t===turn&&!M.same?` <span class="num ${now.v>=was.v?'up':'down'}">${gapText(now.v,was.v)}</span>`:''}`:'&nbsp;'}</span></div>
 <svg class="spark" viewBox="0 0 100 40" preserveAspectRatio="none" role="img" aria-label="Dégâts de chaque seconde">${E.map((e,i)=>`<rect x="${i*W+.12}" y="${40-40*e[0]/top}" width="${W-.24}" height="${40*e[0]/top}" fill="${hue[0]}"/>${e[1]?`<rect x="${i*W+.12}" y="${40-40*e[1]/top}" width="${W-.24}" height="${40*e[1]/top}" fill="${hue[1]}"/>`:''}`).join('')}</svg>
 <div class="facts num"><span>3 dernières s <b>${fr(mean(last),1)}</b></span>${pick?`<span>en tout <b>${fr(m.dps||0,1)}</b></span>`:''}<span>touches/s <b>${fr(m.hits,1)}</b></span><span>ennemis par coup <b>${fr(m.volley,1)}</b></span><span>critiques <b>${fr(100*m.crit)} %</b></span>${m.held>.005?`<span>ennemis figés <b>${fr(100*m.held)} %</b></span>`:''}${m.kills?`<span>vaincus/min <b>${fr(m.kills)}</b></span>`:''}${m.hurts?`<span>coups reçus/min <b>${fr(m.hurts)}</b></span>`:''}
 ${m.each.some(e=>e[1])?`<span class="key"><span><i style="background:${hue[1]}"></i>au boss</span><span><i style="background:${hue[0]}"></i>aux autres</span></span>`:''}</div>
 ${rows.length>1?`<div class="who-hits">${rows.map(r=>`<div>${icon(arm(r.weapon)?.icon||'icon_lantern')}<span>${esc(arm(r.weapon)?.name||'Brûlure')}</span><span class="track"><i style="width:${100*r.dps/all}%;background:var(--s2)"></i></span><b class="num" style="text-align:right">${fr(r.dps,1)} · ${fr(100*r.dps/all)} %</b></div>`).join('')}</div>`:''}`}

/* ---- dessin de l'onglet ---- */
const seg=(d,o,cur,c='')=>`<span class="seg ${c}">${(Array.isArray(o)?o:Object.entries(o)).map(([k,v])=>`<button data-b="${d}" data-v="${k}" aria-pressed="${String(k)===String(cur)}">${v}</button>`).join('')}</span>`;
const SVG={play:'M5 3l12 7-12 7z',pause:'M4 3h4v14H4zM12 3h4v14h-4z',step:'M3 3l9 7-9 7zM13 3h3v14h-3z',again:'M10 3a7 7 0 1 1-6.6 4.7l2 .7A4.9 4.9 0 1 0 10 5.1V8L5.5 4 10 0z',full:'M2 2h6v2H4v4H2zM12 2h6v6h-2V4h-4zM2 12h2v4h4v2H2zM16 12h2v6h-6v-2h4z',plus:'M9 4h2v5h5v2h-5v5H9v-5H4V9h5z',minus:'M4 9h12v2H4z'};
const tool=(d,name,p,on)=>`<button class="btn ic" data-b="${d}" title="${name}" aria-label="${name}" ${on==null?'':`aria-pressed="${on}"`}><svg viewBox="0 0 20 20"><path d="${SVG[p]}"/></svg></button>`;
const options=(L,cur)=>L.map(([k,v])=>`<option value="${k}" ${String(k)===String(cur)?'selected':''}>${esc(v)}</option>`).join('');
const clock=s=>`${Math.floor(s/60)}:${String(Math.round(s%60)).padStart(2,'0')}`;
function build(){
 $('#bench').innerHTML=`<div class="stack"><div class="panel" style="padding:12px 14px"><div class="arms" id="arms"></div></div>
 <div class="bench" id="layout"><div class="left"><div class="panel stage"><div class="sit" id="sit"></div><div id="screens" class="screens"></div><div id="all"></div><div class="chap" id="levels"></div><div class="tools" id="tools"></div><div class="meter" id="meter"></div></div><div class="panel" id="minute"></div></div>
 <div class="right"><div class="panel side" id="side"></div></div></div>
 <div id="found" class="stack"></div></div>`;made=true}
function draw(){
 if(!made)build();
 const o=levels(B);
 $('#layout').className='bench'+(side?' duo':'');
 $('#arms').innerHTML=S.weapons.filter(w=>!w.fusion).map(w=>{const F=S.weapons.filter(x=>x.source===w.id);
  return`<div class="fam ${w.id===o.id?'on':''}"><button class="wpn" data-b="arm" data-v="${w.id}" data-name="${esc(w.name)}" aria-label="${esc(w.name)}" aria-pressed="${w.id===B.w}">${icon(w.icon)}</button><div>${F.map(f=>`<button class="wpn sub" data-b="arm" data-v="${f.id}" data-name="${esc(f.name)}" aria-label="${esc(f.name)}" aria-pressed="${f.id===B.w}">${icon(f.icon)}</button>`).join('')}</div></div>`}).join('');
 situation();chapters();tools();panel();screens();grid()}
/** Les niveaux de l'arme, sous le jeu comme les chapitres d'une video. */
function chapters(){
 const L=steps(B), F=L.filter(s=>arm(s.w).fusion).length;
 $('#levels').innerHTML=`<span class="soft small">Niveau</span><span class="seg full" style="--t:${STEP_SECS/Math.min(1,VIEW.speed)}s">${L.map(s=>{const w=arm(s.w),on=s.w===B.w&&s.lv===B.lv;return`<button class="${on&&cycle?'run':''}" data-b="step" data-v="${s.w}:${s.lv}" ${w.fusion?`data-name="${esc(w.name)}"`:''} aria-label="${esc(stepName(s))}" aria-pressed="${on}">${w.fusion?icon(w.icon)+`<span class="small ${F>1?'opt':''}">${esc(w.name)}</span>`:s.lv}</button>`}).join('')}</span><button class="btn mini" data-b="cycle" aria-pressed="${!!cycle}">${cycle?'Arrêter':'Faire défiler'}</button>`}
function situation(){
 const s=B.scene, still=s==='grid'||s==='target', one=(k,l,L,c)=>`<label>${l}<select data-in="${k}">${options(L,c)}</select></label>`;
 const slide=(k,l,a,b,st,v,t)=>`<label>${l}<input type="range" data-in="${k}" min="${a}" max="${b}" step="${st}" value="${v}"><b class="num" data-out="${k}">${t}</b></label>`;
 const foes=Object.entries(S.foes).filter(([i])=>!S.bosses.some(b=>b.id===i)).map(([i,f])=>[i,f.name]).sort((a,b)=>a[1].localeCompare(b[1],'fr'));
 const bosses=S.bosses.map(b=>[b.id,b.name]), stages=S.stages.map(m=>[m.id,m.name]), long=S.stages.find(m=>m.id===B.map)?.secs||570;
 const when=one('map','Stage',stages,B.map)+slide('at','à',0,long,15,B.at,clock(B.at));
 const O={grid:one('foe','Ennemi',foes,B.foe),
  target:slide('distance','Distance',8,240,4,B.distance,B.distance+' px')+slide('angle','Côté',0,345,15,B.angle,B.angle+'°')+`<label><input type="checkbox" data-in="big" ${B.big?'checked':''}>un boss</label>`+(B.big?one('boss','',bosses,B.boss):one('foe','',foes,B.foe)),
  crowd:slide('crowd','Ennemis',20,300,10,B.crowd,B.crowd)+when,boss:one('boss','Boss',bosses,B.boss),
  boss_crowd:one('boss','Boss',bosses,B.boss)+slide('crowd','Ennemis',20,300,10,B.crowd,B.crowd)+when,stage:when+one('hp','Difficulté',S.difficulties.map(([n,h])=>[h,n]),B.hp)}[s];
 $('#sit').innerHTML=`${seg('scene',SCENES,s,'full')}<div class="opts"><span class="soft small" style="flex-basis:100%">${ABOUT[s]}</span>${O}<span class="push" style="display:flex;align-items:center;gap:9px"><span class="soft small">Héros</span>${seg('who',still?{robot:'Immobile',me:'Moi'}:{robot:'Robot',still:'Immobile',circle:'En rond',me:'Moi'},still&&B.who!=='me'?'robot':B.who)}</span></div>
 ${B.who==='me'?'<span class="small soft">Clique dans le jeu, puis joue au clavier, à la manette ou au doigt.</span>':''}`}
function tools(){
 const on=(k,n)=>`<button data-b="see" data-v="${k}" aria-pressed="${!!VIEW[k]}">${n}</button>`;
 $('#tools').innerHTML=`${tool('pause',VIEW.paused?'Reprendre':'Pause',VIEW.paused?'play':'pause')}${tool('one','Avancer d’une image','step')}${tool('again','Recommencer','again')}
 ${seg('speed',[[.25,'¼'],[.5,'½'],[1,'×1'],[2,'×2']],VIEW.speed)}<span class="seg">${on('zones','Zones')}${on('area','Trace')}${on('bodies','Corps')}${on('rings','Distances')}${on('numbers','Dégâts')}${on('sound','Son')}</span>
 ${tool('out','Reculer','minus')}${tool('in','Zoomer','plus')}<button class="btn mini" data-b="draw" title="Même réglage, autre hasard">Autre tirage</button>
 <span class="push links" style="gap:8px"><button class="btn mini" data-b="side" aria-pressed="${side}">Côte à côte</button><button class="btn mini ${film.rec?'rec':''}" data-b="film">${film.rec?'Arrêter le film':'Filmer'}</button>${tool('full','Plein écran','full')}</span>`}
const details=(k,t,right,body)=>`<details data-k="${k}" ${open[k]?'open':''}><summary>${t}<span>${right}</span></summary><div>${body}</div></details>`;
function panel(){
 const w=arm(B.w), o=levels(B), g=gear(B), T=totals(g), n=Object.values(g.items).filter(Boolean).length, F=S.weapons.filter(x=>x.source===o.id);
 const from=[g.set?S.sets.find(s=>s.id===g.set)?.name:g.char?S.chars.find(c=>c.id===g.char)?.name:'',g.shop?'boutique':'',g.fairy?'fée':'',g.relics.length?`${g.relics.length} relique${g.relics.length>1?'s':''}`:''].filter(Boolean).join(', ');
 const rest=Object.entries(T).filter(([s,v])=>!stat(s)?.fight&&v), cards=Object.values(g.card).reduce(sum,0), tried=moved(B.tweak);
 $('#side').innerHTML=`<div class="arm">${icon(w.icon)}<div><h2>${esc(w.name)}</h2><p class="soft small">${esc(w.desc)}</p></div></div>
 ${F.length?`<div class="links small" style="gap:6px 14px">${F.map(f=>`<span style="display:flex;align-items:center;gap:6px" data-name="${esc(`${o.name} + ${item(f.with)?.name||f.with} = ${f.name}`)}">${icon(o.icon)}+${icon(item(f.with)?.icon||'')}=${icon(f.icon)}</span>`).join('')}</div>`:''}
 <section><h3>Bonus</h3>${seg('mode',{none:'Aucun',cap:'Au cap',free:'Sans cap',mine:'À moi'},B.mode,'full')}
 <label class="switch"><input type="checkbox" data-in="caps" ${g.caps?'checked':''}><span>Caps du jeu <span class="soft small">${g.caps?'actifs : un bonus s’arrête à son maximum':'levés : tous les bonus comptent'}</span></span></label></section>
 <section><div class="bar1"><h3>Objets</h3><span class="soft small push num">${n} sur ${S.limits[1]}</span></div><div class="items">${S.items.map(i=>{const l=g.items[i.id]||0;return`<button class="item ${l?'on':''}" data-b="item" data-v="${i.id}" data-item="${i.id}" aria-label="${esc(i.name)}, niveau ${l}">${icon(i.icon)}<span class="pips">${i.levels.map((_,k)=>`<i class="${k<l?'on':''}"></i>`).join('')}</span></button>`}).join('')}</div>
 <span class="soft small">Chaque clic ajoute un niveau, puis retire l’objet.${note?` <b style="color:var(--gold)">${note}</b>`:''}</span></section>
 <section><h3>Total des bonus <span class="soft small">le trait : le cap</span></h3>${S.stats.filter(s=>s.fight).map(s=>dial(s,T[s.id]||0,g)).join('')}${rest.length?`<span class="soft small">Aussi : ${esc(words(rest))}</span>`:''}</section>
 ${details('from','Personnage, boutique, reliques',esc(from||'aucun'),fromPanel(g))}
 ${details('extra','Autres armes portées',B.extra.length?`${B.extra.length}`:'aucune',extraPanel())}
 ${details('card','Cartes de champion',cards||'aucune',Object.entries(CARD).map(([k,[t,v]])=>`<div class="step"><span>${t} ${k==='amount'?'+1':k==='cooldown'?'−8 %':`+${100*v} %`}</span><button data-b="card" data-v="${k}:-1" aria-label="Moins">−</button><b class="num">${g.card[k]}</b><button data-b="card" data-v="${k}:1" aria-label="Plus">+</button></div>`).join(''))}
 ${details('tweak','Essayer un autre équilibrage',tried.length?`${tried.length} réglage${tried.length>1?'s':''}`:'comme en jeu',`<span class="soft small">Sur une copie : le jeu ne change pas.</span>${Object.entries(TWEAK).map(([k,[t,a,b]])=>{const add=k==='amount'||k==='pierce',v=B.tweak[k]??(add?0:1);return`<label class="stat" style="grid-template-columns:150px minmax(0,1fr) 60px"><span class="small">${t}</span><input type="range" data-in="tweak.${k}" min="${a}" max="${b}" step="${add?1:.05}" value="${v}"><span class="val num" data-out="tweak.${k}">${add?(v>0?'+':'')+v:'×'+fr(v,2)}</span></label>`}).join('')}${tried.length?'<button class="btn mini" data-b="untweak">Remettre comme en jeu</button>':''}`)}
 ${details('keep','Garder et partager',S.kept?.length?`${S.kept.length} gardée${S.kept.length>1?'s':''}`:'',`<div class="keep"><input type="text" id="keepName" maxlength="80" placeholder="Nom de ce réglage" aria-label="Nom de ce réglage"><button class="btn" data-b="keep">Garder</button></div>
 <div class="kept">${(S.kept||[]).map(k=>`<div><button data-b="load" data-v="${k.id}">${esc(k.name)}</button><button class="btn mini" data-b="drop" data-v="${k.id}" aria-label="Oublier ${esc(k.name)}">✕</button></div>`).join('')}</div><button class="btn mini" data-b="copy">${copied?'Lien copié':'Copier le lien de ce réglage'}</button>`)}`}
let copied=false;
/** Un bonus : son total, toutes sources comprises, et la place de son maximum. */
function dial(s,v,g){
 const[a,b,st]=RANGE[s.id], u=s.pct?100:1, x=better(s.id,v)*u, c=s.cap==null?null:better(s.id,s.cap)*u, over=c!=null&&x>=c-1e-6;
 return`<label class="stat"><span>${esc(s.name)}</span><span class="dial"><input type="range" data-in="bonus.${s.id}" min="${a}" max="${b}" step="${st}" value="${x}">${c==null?'':`<s style="left:calc(8px + (100% - 16px)*${(c-a)/(b-a)})"></s>`}</span><span class="val num ${over&&g.caps?'at':''}" data-out="bonus.${s.id}">${dialText(s,v,g)}</span></label>`}
const dialText=(s,v,g)=>{const k=counted(g,s.id,v);return`${v?num(s.id,v):'0'}<small>${s.cap==null?'':k!==v?`compte ${num(s.id,k)}`:g.caps?`cap ${num(s.id,s.cap)}`:'sans cap'}</small>`};
function fromPanel(g){
 const L=pickKind==='chars'?S.chars:S.sets, q=find.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,''), cur=pickKind==='chars'?g.char:g.set;
 const hit=L.filter(c=>c.name.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'').includes(q)), used=g.relics.map(r=>tiers[r]);
 return`${seg('kind',{chars:'Personnages',sets:'Lots de statistiques'},pickKind,'full')}<input type="search" data-in="find" value="${esc(find)}" placeholder="Chercher parmi ${L.length}" aria-label="Chercher">
 <div class="found">${`<button data-b="who2" data-v="" aria-pressed="${!cur}"><span style="width:26px"></span>Aucun</button>`+hit.slice(0,60).map(c=>`<button data-b="who2" data-v="${c.id}" aria-pressed="${c.id===cur}">${icon(c.icon)}<span>${esc(c.name)}<small>${esc(words(c.stats))||'sans bonus'}</small></span></button>`).join('')}</div>
 <label class="switch"><input type="checkbox" data-in="shop" ${g.shop?'checked':''}><span>Toute la boutique <span class="soft small">${esc(words(S.shop.filter(x=>stat(x[0])?.fight)))}</span></span></label>
 <label class="switch"><input type="checkbox" data-in="fairy" ${g.fairy?'checked':''}><span>Grande Fée <span class="soft small">${esc(words(S.fairy.filter(x=>stat(x[0])?.fight)))}</span></span></label>
 <div class="bar1"><span>Reliques</span><span class="soft small push num">${g.relics.length} sur 6 ; 1 légendaire et 2 rares au plus</span></div>
 <div class="items">${S.relics.map(r=>{const on=g.relics.includes(r.id),t=tiers[r.id];return`<button class="item ${on?'on':''}" style="aspect-ratio:1;padding:0;justify-content:center" data-b="relic" data-v="${r.id}" data-relic="${r.id}" aria-label="${esc(r.name)}" ${!on&&(g.relics.length>=6||(t===0&&used.includes(0))||(t===1&&used.filter(x=>x===1).length>=2))?'disabled':''}>${icon(r.icon)}</button>`}).join('')}</div>`}
const extraPanel=()=>`${B.extra.length?`<div class="kept">${B.extra.map(([i,l],k)=>`<div><span style="display:flex;align-items:center;gap:9px;flex:1">${icon(arm(i).icon)}${esc(arm(i).name)}</span>${arm(i).fusion?'':`<span class="seg">${Array.from({length:arm(i).levels},(_,n)=>`<button style="min-height:30px;padding:3px 9px" data-b="extraLv" data-v="${k}:${n+1}" aria-pressed="${l===n+1}">${n+1}</button>`).join('')}</span>`}<button class="btn mini" data-b="extraOut" data-v="${k}" aria-label="Retirer">✕</button></div>`).join('')}</div>`:''}
 ${B.extra.length<S.limits[0]-1?`<div class="picks" style="grid-template-columns:repeat(8,1fr)">${S.weapons.filter(w=>w.id!==B.w&&!B.extra.some(e=>e[0]===w.id)).map(w=>`<button class="pick" data-b="extraIn" data-v="${w.id}" data-name="${esc(w.name)}" aria-label="${esc(w.name)}">${icon(w.icon)}</button>`).join('')}</div>`:''}`;

/* ---- mesures sur une minute ---- */
let turn=0, M={now:{},ref:{},area:[],sheet:[],gain:[],base:null}, frame=0;
const finals=()=>S.bosses.filter(b=>b.final);
const ask=(what,q,p,from=Pool)=>from.ask(what,q,p,'banc');
/** Les dix boss de fin, un par un : le DPS au boss de chacun. */
const duels=(b,p,group,from=Pool)=>Promise.all(finals().map((x,k)=>from.ask('measure',{setup:setup(b,{...STD,scene:'boss',boss:x.id,seed:k+1}),secs:60,seeds:1},p,group).then(r=>r.boss)));
function gauge(b,put,p,from){
 const s=o=>setup(b,{...STD,...o}), one=(k,o,seeds,f,q)=>ask('measure',{setup:s(o),secs:60,seeds},p+q,from).then(r=>put(k,f(r),r),()=>{});
 one('foule',{scene:'crowd'},3,r=>r.dps,5);
 duels(b,p+4,'banc',from).then(L=>put('boss',mean(L),L),()=>{});
 one('cible',{scene:'target',distance:0},1,r=>r.dps,4);
 one('melee',{scene:'boss_crowd'},2,r=>r.boss,3);
 ask('distances',{setup:s({}),ways:4},p+3,from).then(r=>put('loin',0,r),()=>{});
 one('vague',{scene:'stage'},2,r=>r.kills,2)}
/** Le DPS de la situation a l'ecran, sur une minute : moyenne de trois parties, donnee des la premiere. `P` : priorites. */
function minute(b,P,group,put,from=Pool){
 const who=b.who==='me'?'robot':b.who, k=bossy()?'boss':'dps', got=[];
 P.forEach((p,i)=>from.ask('measure',{setup:setup(b,{who,seed:b.seed+i}),secs:60,seeds:1},p,group).then(r=>{got.push(r[k]);put(mean(got),got.length)},()=>{}))}
const soon=()=>{if(!frame)frame=requestAnimationFrame(()=>{frame=0;results();grid()})};
function measures(){
 if(!S.bench.v)return;
 const t=++turn, R=ref();
 if(before())Past.open(S.bench.old,'avant');
 for(const from of[Pool,Past]){from.drop('banc');from.drop('grille')}
 const put=(where)=>(k,v,r)=>{if(t===turn){M[where][k]={v,r,t};soon()}};
 for(const[w,b,p,from]of[['now',B,10,Pool],['ref',R,4,before()?Past:Pool]]){
  gauge(b,put(w),p,from);
  minute(b,[p+6,p+1.5,p+1.5],'banc',(v,n)=>put(w)('ecran',v,n),from)}
 if(B.all)everyone();
 // la zone et la fiche de chaque niveau, avec les bonus du moment
 const L=steps(B);M.area.length=M.sheet.length=L.length;
 L.forEach((x,k)=>{const b={...worn(x.w,x.lv),extra:[]};
  ask('ground',{setup:setup(b,STD),secs:12},8).then(r=>{if(t===turn){M.area[k]={...r,t,step:x};soon()}},()=>{});
  ask('sheet',{setup:setup(b,STD)},7).then(r=>{if(t===turn){M.sheet[k]={...r.arms[0],t,step:x};soon()}},()=>{})});
 gains(t);soon()}
/** Ce que chaque objet (dernier niveau) et chaque bonus (a son cap) ajouterait a la panoplie du moment : ennemis immobiles, memes tirages. */
function gains(t){
 const g=gear(B), T=totals(g), two=(h,distance)=>{const b={...B,mode:'mine',mine:h};return Promise.all([ask('measure',{setup:setup(b,{...STD,scene:'grid'}),secs:20,seeds:1},1),ask('measure',{setup:setup(b,{...STD,scene:'target',distance}),secs:30,seeds:1},1)])};
 const L=[...S.items.filter(i=>(g.items[i.id]||0)<i.levels.length).map(i=>({id:i.id,name:i.name,icon:i.icon,h:{...g,items:{...g.items,[i.id]:i.levels.length}}})),
  ...S.stats.filter(s=>s.fight&&s.cap!=null&&better(s.id,T[s.id]||0)<better(s.id,s.cap)-1e-6).map(s=>({id:s.id,stat:true,name:`${s.name} ${num(s.id,s.cap)}`,h:{...g,bonus:{...g.bonus,[s.id]:(g.bonus[s.id]||0)+s.cap-(T[s.id]||0)}}}))];
 // la cible reste ou la panoplie de depart est a l'aise : seul le bonus change
 M.gain=[];ask('measure',{setup:setup(B,{...STD,scene:'target',distance:0}),secs:30,seeds:1},2).then(r=>two(g,r.near).then(base=>L.forEach(x=>two(x.h,r.near).then(v=>{if(t!==turn)return;M.gain.push({...x,h:null,v:v.map((y,k)=>base[k].dps?100*(y.dps/base[k].dps-1):0)});soon()},()=>{})))).catch(()=>{})}

/* ---- toutes les armes, memes reglages ---- */
// une valeur ne vaut que pour le reglage qui l'a donnee (`key`) ; `set` : nombre de reglages vus, `sorted` : ce que l'ordre montre
const All={vals:{},was:{},key:{},order:[],set:0,sorted:''};
const levelIn=w=>Math.min(B.all,w.levels);
function everyone(){
 let fresh=false;
 for(const w of S.weapons){
  const b=worn(w.id,levelIn(w)), key=JSON.stringify([setup(b),bossy(),before()]);
  if(All.key[w.id]!==key){All.key[w.id]=key;fresh=true}
  minute(b,[15.5,11.5,11.4],'grille',(v,n)=>{if(All.key[w.id]===key){All.vals[w.id]={v,n,key};soon()}});
  if(before())minute(b,[15.5,11.5,11.4],'grille',(v,n)=>{if(All.key[w.id]===key){All.was[w.id]={v,n,key};soon()}},Past)}
 if(fresh)All.set++}
/** La situation en mots. */
function place(){
 const s=B.scene, n=(L,i)=>L.find(x=>x.id===i)?.name, on=`${n(S.stages,B.map)} à ${clock(B.at)}`, still=s==='grid'||s==='target';
 return[{grid:'ennemis autour',target:`une cible à ${B.distance} px`,crowd:`foule de ${B.crowd}, ${on}`,boss:n(S.bosses,B.boss),boss_crowd:`${n(S.bosses,B.boss)} et foule de ${B.crowd}, ${on}`,stage:`vraie vague, ${on}, ${'en '+(S.difficulties.find(d=>d[1]===B.hp)?.[0]||`vie ×${B.hp}`)}`}[s],
  still?'':{circle:'héros en rond',still:'héros immobile'}[B.who]||'robot expert',MODE[B.mode],B.extra.length?`avec ${B.extra.map(e=>arm(e[0]).name).join(', ')}`:''].filter(Boolean).join(', ')}
function grid(){
 const el=$('#all');if(!el)return;
 el.hidden=!S.bench.v||!!Pool.failed;
 if(!B.all){el.innerHTML='<button class="btn every" data-b="all">Comparer toutes les armes avec ces réglages</button>';return}
 const W=S.weapons, past=before(), got=(L,w)=>{const x=L[w.id];return x&&x.key===All.key[w.id]?x:null}, now=w=>{const x=got(All.vals,w);return x&&(!past||got(All.was,w))?x:null}, N=W.map(w=>Math.min(now(w)?.n||0,past?All.was[w.id]?.n||0:3)), least=Math.min(...N);
 // l'ordre ne change que deux fois par reglage : tout a une valeur, puis tout est precis ; jamais sous le doigt entre les deux
 const sign=All.set+(least===3?'b':'a');
 if(!All.order.length)All.order=W.map(w=>w.id);
 if(least&&All.sorted!==sign){All.sorted=sign;const big=i=>past?Math.abs(Math.log((All.vals[i].v||1e-9)/(All.was[i].v||1e-9))):0,d=i=>big(i)<.01?0:big(i);All.order=W.map(w=>w.id).sort((a,b)=>d(b)-d(a)||All.vals[b].v-All.vals[a].v)}
 const mine=All.vals[B.w]?.v, top=Math.max(1e-9,...W.map(w=>All.vals[w.id]?.v||0)), n1=v=>fr(v,v<100?1:0), most=Math.max(...W.map(w=>w.levels)), full=N.reduce(sum,0);
 el.innerHTML=`<div class="every"><div class="bar1"><h3>${bossy()?'DPS au boss':'DPS'} de toutes les armes</h3><span class="soft small num">${full<3*W.length?`${least?'affinage':'mesure'} ${fr(100*full/(3*W.length))} %`:''}</span><span class="push links" style="gap:8px">${S.bench.old?`<span class="soft small">Écart avec</span>${seg('gap',{one:'l’arme à l’écran',old:'avant'},past?'old':'one')}`:''}<span class="soft small">Niveau des armes</span>${seg('allLv',Array.from({length:most},(_,k)=>[k+1,k+1]),Math.min(B.all,most))}<button class="btn mini" data-b="all">Fermer</button></span></div>
 <p class="soft small">Mêmes réglages pour toutes : ${esc(place())}. ${past?'L’écart se lit par rapport à la même arme avant les derniers changements, les plus changées d’abord.':'L’écart se lit par rapport à l’arme à l’écran.'}${W.some(w=>moved(w.id===B.w?B.tweak:B.tuned[w.id]||{}).length)?' <span class="try">En doré : équilibrage à l’essai.</span>':''}</p>
 <div class="cells">${All.order.map(i=>{const w=arm(i),x=All.vals[i],on=i===B.w,ok=now(w),o=past?got(All.was,w)?.v:mine,same=past?false:on,t=moved(on?B.tweak:B.tuned[i]||{}).length;
  return`<button class="cell ${ok?'':'busy'}" data-b="cell" data-v="${i}" aria-pressed="${on}" ><span class="nm ${t?'try':''}">${esc(w.name)}</span>${icon(w.icon)}<b class="num">${x?n1(x.v):'…'}</b><span class="g num ${same||!x||!o||Math.abs(x.v/o-1)<.01?'soft':x.v>o?'up':'down'}">${same?'à l’écran':x&&o?gapText(x.v,o):''}${past&&x&&o&&Math.abs(x.v/o-1)>=.01?`<small>avant ${n1(o)}</small>`:''}</span><s style="width:${x?100*x.v/top:0}%"></s></button>`}).join('')}</div></div>`}

const gapText=(a,b)=>{if(!b||!a)return'';const g=100*(a/b-1);return Math.abs(g)<1?'<span class="soft">=</span>':Math.abs(g)>=300?`×${fr(a/b,1)}`:`${g>0?'+':'−'}${fr(Math.abs(g))} %`};
function results(){
 const el=$('#found');if(!el||!made)return;
 $('#minute').hidden=!S.bench.v;
 if(Pool.failed){$('#minute').innerHTML=`Les mesures ne marchent pas dans ce navigateur : ${esc(Pool.failed)}`;el.innerHTML='';return}
 if(!S.bench.v){el.innerHTML='';return}
 const same=M.same=!before()&&JSON.stringify(setup(B,STD))===JSON.stringify(setup(ref(),STD)), n=M.now, r=M.ref;
 const top=Math.max(1e-9,...['foule','boss','melee','cible'].flatMap(x=>[n[x]?.v||0,same?0:r[x]?.v||0])), line=(k,t,sub,max=top,d=1)=>{const a=n[k],b=same?null:r[k];if(!a)return`<div class="line busy"><span>${t}<small>${sub}</small></span><span></span><span class="v">…</span><span></span></div>`;
  return`<div class="line ${a.t!==turn?'busy':''}"><span>${t}<small>${sub}</small></span><span class="pair"><i style="width:${100*a.v/max}%"></i>${b?`<i style="width:${100*b.v/max}%"></i>`:''}</span><span class="v num">${fr(a.v,a.v<100?d:0)}</span><span class="g num ${b&&Math.abs(a.v/b.v-1)>=.01?a.v>b.v?'up':'down':'soft'}">${b?gapText(a.v,b.v):''}</span></div>`};
 const topV=Math.max(1,n.vague?.v||0,same?0:r.vague?.v||0), bosses=n.boss?.r||[], other=same?null:r.boss?.r, topB=Math.max(1,...bosses,...(other||[]));
 $('#minute').innerHTML=`<div class="head"><h2>DPS sur 1 minute</h2><span class="soft small push">comparé à</span>${seg('ref',{one:'Niveau 1 nu',...arm(B.w).fusion?{max:'Avant fusion'}:{},bare:'Sans bonus',...S.bench.old?{old:'Avant'}:{},...pin?{pin:'Épinglé'}:{}},B.ref)}<button class="btn mini" data-b="pin" title="Tout se comparera à ce réglage">Épingler ce réglage</button>
 <p class="soft small">Dégâts par seconde, 60 secondes jouées par un robot, hasard compris. <span class="key" style="display:inline-flex"><span><i style="background:var(--boss)"></i>maintenant</span>${same?'':`<span><i style="background:var(--ref)"></i>${esc(refName())}</span>`}</span></p></div>
 ${line('foule','Dans la foule','120 ennemis qui poursuivent')}${line('boss','Contre un boss, 1 contre 1','moyenne des 10 boss de fin')}${line('melee','Contre un boss dans la foule','dégâts au boss seulement')}${line('cible','Sur une cible immobile','à la bonne distance')}${line('vague','Vraie vague','ennemis vaincus par minute',topV,0)}
 <details data-k="duel" ${open.duel?'open':''} style="margin-top:8px"><summary>Boss par boss<span>${bosses.length?`de ${fr(Math.min(...bosses),1)} à ${fr(Math.max(...bosses),1)}`:''}</span></summary><div style="gap:0">${finals().map((b,k)=>`<div class="duel">${icon(b.icon)}<span class="pair" data-name="${esc(b.name)}"><i style="width:${100*(bosses[k]||0)/topB}%"></i>${other?`<i style="width:${100*other[k]/topB}%"></i>`:''}</span><b class="num">${bosses.length?fr(bosses[k],1):'…'}</b></div>`).join('')}</div></details>`;
 el.innerHTML=`<div class="duoG z"><div class="panel"><div class="head"><h2>Zone à chaque niveau</h2><p class="soft small">Tout ce que l’arme couvre en 12 secondes, à la même échelle, avec les bonus choisis. Plus c’est clair, plus elle y passe. Cercles : 50 et 100 px.</p></div><div class="areas">${steps(B).map((s,k)=>{const a=M.area[k];return`<button class="area ${a?.t!==turn?'busy':''}" data-b="step" data-v="${s.w}:${s.lv}" aria-pressed="${s.w===B.w&&s.lv===B.lv}"><b>${esc(stepName(s))}</b><canvas width="220" height="220" data-area="${k}"></canvas><span class="num">${a?`${fr(a.tiles)} cases<br>jusqu’à ${fr(a.edge)} px`:'…<br>&nbsp;'}</span></button>`}).join('')}</div></div>
 <div class="panel"><div class="head"><h2>Dégâts selon la distance</h2><p class="soft small">Dégâts par seconde sur un ennemi seul, du contact au bord de l’écran.</p></div>${curve(n.loin,same?null:r.loin)}</div></div>
 <div class="panel"><div class="head"><h2>Ce qui la renforcerait</h2><p class="soft small">Chaque objet au dernier niveau, chaque bonus à son cap, ajouté à la panoplie du moment. Ennemis immobiles : zéro veut vraiment dire aucun effet sur les dégâts.</p></div>${gainList()}</div>
 <div class="panel"><div class="head"><h2>Fiche de l’arme</h2><p class="soft small">Les valeurs que le jeu utilise, bonus compris.</p></div>${sheetTable()}</div>`;
 paintAreas()}
function curve(a,b){
 if(!a)return'<p class="soft">…</p>';
 const X=a.r.at, W=560,H=210,L=44,T=12,x=v=>L+(W-L-8)*v/220, top=Math.max(1,...a.r.dps,...(b?.r.dps||[])), nice=[1,2,5].flatMap(k=>[.1,1,10,100,1000].map(p=>k*p)).sort((p,q)=>p-q).find(s=>top/s<=4), y=v=>T+(H-T-26)*(1-v/top);
 const path=(d,c,w)=>`<polyline points="${X.map((v,i)=>`${x(v)},${y(d[i])}`).join(' ')}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round"/>`;
 const ticks=[];for(let v=0;v<=top;v+=nice)ticks.push(v);
 return`<div class="plot ${a.t!==turn?'busy':''}" data-curve="1"><svg viewBox="0 0 ${W} ${H}">${ticks.map(v=>`<line x1="${L}" x2="${W-8}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)" stroke-width="1"/><text x="${L-8}" y="${y(v)+4}" text-anchor="end">${fr(v,1)}</text>`).join('')}${[0,50,100,150,200].map(v=>`<text x="${x(v)}" y="${H-6}" text-anchor="middle">${v}${v===200?' px':''}</text>`).join('')}
 ${b?path(b.r.dps,'var(--ref)',2):''}${path(a.r.dps,'var(--boss)',2.5)}${X.map((v,i)=>`<g data-tipt="${esc(`<b>à ${v} px</b><span>maintenant <b style="font-size:inherit">${fr(a.r.dps[i],1)}</b></span>${b?`<span>référence <b style="font-size:inherit">${fr(b.r.dps[i],1)}</b></span>`:''}`)}"><rect x="${x(v)-18}" y="${T}" width="36" height="${H-T-24}" fill="transparent"/><circle cx="${x(v)}" cy="${y(a.r.dps[i])}" r="4" fill="var(--boss)" stroke="var(--panel)" stroke-width="2"/></g>`).join('')}</svg></div>`}
function gainList(){
 const L=[...M.gain].sort((a,b)=>b.v[0]+b.v[1]-a.v[0]-a.v[1]), all=S.items.length+7, c=v=>Math.abs(v)<1?'soft':v>0?'up':'down', t=v=>Math.abs(v)<1?'0':`${v>0?'+':'−'}${fr(Math.abs(v))} %`;
 if(!L.length)return'<p class="soft">…</p>';
 if(L.every(g=>g.v.every(v=>Math.abs(v)<1)))return'<p class="soft">Rien de plus : tous les bonus qui comptent sont déjà à leur cap.</p>';
 const H='<div class="gain h"><span></span><span></span><b>autour</b><b>sur 1 cible</b></div>';
 return`<div class="gains">${H.repeat(innerWidth>1080?4:innerWidth>720?2:1)}${L.map(g=>`<button class="gain" data-b="add" data-v="${g.stat?'stat':'item'}:${g.id}" title="Ajouter à la panoplie">${g.icon?icon(g.icon):'<span></span>'}<span>${esc(g.name)}</span><b class="num ${c(g.v[0])}">${t(g.v[0])}</b><b class="num ${c(g.v[1])}">${t(g.v[1])}</b></button>`).join('')}</div>`}
function sheetTable(){
 const L=steps(B), C=M.sheet;if(!C.some(Boolean))return'<p class="soft">…</p>';
 const pc=v=>`${fr(100*v)} %`, sec=v=>`${fr(v,2)} s`, F=[['damage','Dégâts par coup',v=>fr(v,1)],['cooldown','Temps entre deux attaques',sec],['amount','Projectiles ou coups',v=>fr(v)],['area','Taille',v=>`${fr(v,1)} px`],['speed','Vitesse',v=>`${fr(v)} px/s`],['duration','Durée',sec],['pierce','Ennemis touchés au plus',v=>v>90?'tous':fr(v)],['pierced','Dégâts après le premier ennemi',v=>`×${fr(v,2)}`],['bounce','Rebonds, vers un ennemi à barre de vie ou un groupe',v=>fr(v)],['boss','Dégâts aux boss',v=>`×${fr(v,2)}`],['interval','Touche le même ennemi toutes les',sec],['knockback','Recul',v=>fr(v)],['crit','Chance de coup critique',pc],['crit_mult','Coup critique',v=>`×${fr(v,1)}`]];
 const rows=F.filter(([k])=>C.some(c=>c&&c[k]>0&&(k!=='pierced'||c[k]!==1)));
 return`<div class="scroll"><table><tr><th></th>${L.map(s=>`<th class="r ${s.w===B.w&&s.lv===B.lv?'on':''}"><button data-b="step" data-v="${s.w}:${s.lv}">${esc(stepName(s))}</button></th>`).join('')}</tr>${rows.map(([k,t,f])=>`<tr><td>${t}</td>${L.map((s,i)=>{const v=C[i]?.[k],p=i&&!arm(s.w).fusion?C[i-1]?.[k]:arm(s.w).fusion?C[levels(B).levels-1]?.[k]:v;return`<td class="r num ${s.w===B.w&&s.lv===B.lv?'on':''}">${v==null?'…':v!==p?`<b>${f(v)}</b>`:`<span class="soft">${f(v)}</span>`}</td>`}).join('')}</tr>`).join('')}</table></div><p class="soft small" style="margin-top:8px">En blanc : ce qui change par rapport au niveau d’avant (pour une fusion : par rapport au dernier niveau).</p>`}
/** Terrain couvert, releve par la simulation : quatre paliers, du plus sombre au plus clair. */
const HEAT=[[0,0,0,0],[107,36,16,255],[176,67,26,255],[232,112,58,255],[255,196,143,255]], hero=new Image();
function paintAreas(){
 // meme echelle partout : celle des niveaux ; un rayon qui traverse l'ecran sort du cadre
 const top=Math.min(200,Math.max(60,...M.area.slice(0,levels(B).levels).filter(Boolean).map(a=>a.edge)))*1.1;
 $$('[data-area]').forEach(c=>{const a=M.area[c.dataset.area], x=c.getContext('2d'), N=c.width, k=N/(2*top);x.clearRect(0,0,N,N);if(!a)return;
  if(!a.pic){a.pic=new OffscreenCanvas(a.side,a.side);const y=a.pic.getContext('2d'),d=y.createImageData(a.side,a.side);for(let i=0;i<a.cells.length;i++)d.data.set(HEAT[a.cells.charCodeAt(i)-48],4*i);y.putImageData(d,0,0)}
  const w=a.side*a.cell*k;x.imageSmoothingEnabled=false;x.drawImage(a.pic,N/2-w/2,N/2-w/2,w,w);
  x.strokeStyle='#f3f0ff66';x.setLineDash([3,4]);for(const r of[50,100])if(r<top){x.beginPath();x.arc(N/2,N/2,r*k,0,7);x.stroke()}
  // Link a la meme echelle, les pieds au centre
  if(hero.complete&&hero.naturalWidth){x.imageSmoothingEnabled=k<1;const w=hero.naturalWidth*k,h=hero.naturalHeight*k;x.drawImage(hero,N/2-w/2,N/2-h*.72,w,h)}})}
hero.onload=()=>soon();

/* ---- film ---- */
const film={rec:null};
function filming(){
 if(film.rec){film.rec.stop();return}
 const c=shots[0]?.ready&&shots[0].f.contentDocument.getElementById('game');
 if(!c?.captureStream||!window.MediaRecorder){note='Ce navigateur ne sait pas filmer.';return panel()}
 const type=['video/mp4;codecs=avc1.640028','video/mp4','video/webm;codecs=vp9','video/webm'].find(t=>MediaRecorder.isTypeSupported(t)), bits=[];
 const r=film.rec=new MediaRecorder(c.captureStream(60),{mimeType:type,videoBitsPerSecond:8e6});
 r.ondataavailable=e=>bits.push(e.data);
 r.onstop=()=>{film.rec=null;tools();const a=document.createElement('a');a.href=URL.createObjectURL(new Blob(bits,{type}));a.download=`${B.w}_${arm(B.w).fusion?'fusion':'niveau-'+B.lv}.${type.includes('mp4')?'mp4':'webm'}`;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),20000)};
 r.start();tools()}

/* ---- adresse, reglages gardes ---- */
const other=(a,b)=>Object.fromEntries(Object.entries(a).filter(([k,v])=>JSON.stringify(v)!==JSON.stringify(b[k])));
const state=()=>{const o=other(B,DEF);if(B.mode==='mine')o.mine=other(B.mine,BARE);else delete o.mine;if(B.ref==='pin')delete o.ref;return o};
const address=()=>'banc='+encodeURIComponent(JSON.stringify(state()));
const link=()=>{if(live)history.replaceState(0,'','#'+address())};
/** Reprend un reglage venu d'une adresse ou d'un clic : ce que le jeu ne connait pas est laisse de cote. */
function take(o){
 const b=Object.assign(clone(DEF),clone(o||{})), m=Object.assign(clone(BARE),b.mine), has=(L,i)=>L.some(x=>x.id===i), n=(v,d=0)=>Number.isFinite(+v)?+v:d;
 const only=(x,ok)=>Object.fromEntries(Object.entries(x||{}).filter(([k])=>ok(k)).map(([k,v])=>[k,n(v)]));
 for(const k of['at','crowd','hp','distance','angle','seed'])b[k]=n(b[k],DEF[k]);
 if(!arm(b.w))b.w=DEF.w;if(!SCENES[b.scene])b.scene=DEF.scene;if(!MODE[b.mode])b.mode=DEF.mode;if(!['robot','still','circle','me'].includes(b.who))b.who=DEF.who;
 if(!has(S.bosses,b.boss))b.boss=DEF.boss;if(!has(S.stages,b.map))b.map=DEF.map;if(!S.foes[b.foe])b.foe=DEF.foe;b.big=!!b.big;
 const lv=(w,l)=>Math.max(1,Math.min(arm(w).levels,n(l)||arm(w).levels));
 b.lv=lv(b.w,b.lv);b.extra=[].concat(b.extra).filter(e=>arm(e?.[0])&&e[0]!==b.w).slice(0,S.limits[0]-1).map(([w,l])=>[w,lv(w,l)]);b.tweak=only(b.tweak,k=>TWEAK[k]);
 b.tuned=Object.fromEntries(Object.entries(b.tuned||{}).filter(([w])=>arm(w)&&w!==b.w).map(([w,t])=>[w,only(t,k=>TWEAK[k])]));
 // un reglage qui ne dit rien de la grille la laisse comme elle est
 b.all=o?.all==null?B.all:Math.max(0,Math.min(99,Math.round(n(b.all))));
 b.mine={items:only(m.items,item),bonus:only(m.bonus,stat),caps:!!m.caps,char:has(S.chars,m.char)?m.char:'',set:has(S.sets,m.set)?m.set:'',shop:!!m.shop,fairy:!!m.fairy,relics:[].concat(m.relics).filter(i=>has(S.relics,i)).slice(0,6),card:{...BARE.card,...only(m.card,k=>CARD[k])}};
 if((b.ref==='pin'&&!pin)||(b.ref==='max'&&!arm(b.w).fusion)||(b.ref==='old'&&!S.bench.old)||!['one','max','bare','pin','old'].includes(b.ref))b.ref='one';
 B=b}
/** Les boutons du moment deviennent une panoplie a soi, modifiable. */
function adopt(){if(B.mode==='mine')return B.mine;B.mine=Object.assign(clone(BARE),clone(gear(B)));B.mode='mine';return B.mine}

/* ---- commandes ---- */
const DO={
 arm(v){const same=levels(B).id===(arm(v).source||v);wear(v,arm(v).fusion?1:same&&!arm(B.w).fusion?arm(v).levels:Math.min(B.lv,arm(v).levels))},
 step(v){const[w,l]=v.split(':');wear(w,+l);cycle=0},
 cell(v){wear(v,levelIn(arm(v)));cycle=0},
 all(){B.all=B.all?0:arm(B.w).fusion||B.lv===arm(B.w).levels?99:B.lv;if(B.all)setTimeout(()=>$('#all').scrollIntoView({block:'nearest',behavior:'smooth'}),60)},
 allLv(v){B.all=+v===Math.max(...S.weapons.map(w=>w.levels))?99:+v;if(!arm(B.w).fusion)B.lv=levelIn(arm(B.w));cycle=0},
 mode(v){B.mode=v},scene(v){B.scene=v;if(v==='boss'&&!S.bosses.some(b=>b.id===B.boss))B.boss=DEF.boss},
 who(v){B.who=v;if(v==='me')setTimeout(()=>shots[0]?.f.contentWindow.focus(),50)},
 ref(v){B.ref=v},gap(v){B.ref=v},
 item(v){const g=adopt(),l=g.items[v]||0,n=item(v).levels.length;note='';if(!l&&Object.values(g.items).filter(Boolean).length>=S.limits[1]){note=`${S.limits[1]} objets au plus, comme en jeu.`;return}if(l>=n)delete g.items[v];else g.items[v]=l+1},
 add(v){const[k,id]=v.split(':'),g=adopt();if(k==='item'){if(!g.items[id]&&Object.values(g.items).filter(Boolean).length>=S.limits[1]){note=`${S.limits[1]} objets au plus, comme en jeu.`;return}g.items[id]=item(id).levels.length}else g.bonus[id]=(g.bonus[id]||0)+stat(id).cap-(totals(g)[id]||0)},
 relic(v){const g=adopt();g.relics=g.relics.includes(v)?g.relics.filter(x=>x!==v):[...g.relics,v]},
 who2(v){const g=adopt();g.char=g.set='';if(v)g[pickKind==='chars'?'char':'set']=v},
 card(v){const[k,d]=v.split(':'),g=adopt();g.card[k]=Math.max(0,Math.min(20,g.card[k]+ +d))},
 extraIn(v){B.extra.push([v,arm(v).levels])},extraOut(v){B.extra.splice(+v,1)},extraLv(v){const[k,l]=v.split(':');B.extra[k][1]=+l},
 untweak(){B.tweak={}},draw(){B.seed=B.seed%999+1},
 pin(){pin=clone(state());pin=Object.assign(clone(DEF),pin);for(const k of['scene','who','boss','map','at','crowd','hp','foe','distance','angle','big','seed','ref'])delete pin[k];B.ref='pin'},
 load(v){const k=S.kept.find(x=>x.id===v);if(k)take(k.set)}};
/** Sans effet sur les mesures. */
const ONLY={
 pause(){VIEW.paused=!VIEW.paused;look();tools()},one(){VIEW.paused=true;look();shots.forEach(s=>api(s)?.step('1'));tools()},again(){send(true)},
 speed(v){VIEW.speed=+v;look();tools();chapters()},see(v){VIEW[v]=v==='sound'?VIEW.sound?0:.6:!VIEW[v];look();tools()},
 in(){VIEW.zoom=Math.min(4,VIEW.zoom*1.25);look()},out(){VIEW.zoom=Math.max(.4,VIEW.zoom/1.25);look()},
 side(){side=!side;draw();if(side)measures()},full(){wide(!$('.stage').classList.contains('wide'))},film:filming,
 cycle(){cycle=cycle?0:Date.now();if(cycle)VIEW.paused=false,look();chapters();tools()},
 kind(v){pickKind=v;find='';panel()},
 async keep(){const name=$('#keepName').value.trim();if(!name)return $('#keepName').focus();S.kept=await call('keep',{name,set:state()});panel()},
 async drop(v){S.kept=await call('keep',{drop:v});panel()},
 copy(){const u=location.origin+location.pathname+'#'+address();const done=()=>{copied=true;panel();setTimeout(()=>{copied=false;panel()},1800)};
  // hors https, le presse-papiers passe par un champ de texte
  if(navigator.clipboard&&isSecureContext)navigator.clipboard.writeText(u).then(done);else{const t=document.createElement('textarea');t.value=u;document.body.append(t);t.select();document.execCommand('copy');t.remove();done()}}};
function press(b){
 const{b:d,v}=b.dataset;
 if(ONLY[d])return ONLY[d](v);
 if(d!=='item'&&d!=='add')note='';
 DO[d](v);changed()}
function input(e,end){
 const k=e.target.dataset.in, v=e.target.type==='checkbox'?e.target.checked:e.target.value, out=t=>{const o=$(`[data-out="${k}"]`);if(o)o.innerHTML=t};
 if(k==='find'){if(end)return;find=v;const at=e.target.selectionStart;panel();const f=$('[data-in=find]');f.focus();f.setSelectionRange(at,at);return}
 if(k.startsWith('bonus.')){const s=stat(k.slice(6)),g=adopt(),T=totals(g)[s.id]||0,x=better(s.id,+v)/(s.pct?100:1);g.bonus[s.id]=Math.round(((g.bonus[s.id]||0)+x-T)*1e4)/1e4;out(dialText(s,Math.round(x*1e4)/1e4,g))}
 else if(k.startsWith('tweak.')){const n=k.slice(6);B.tweak[n]=+v;out(n==='amount'||n==='pierce'?(v>0?'+':'')+v:'×'+fr(v,2))}
 else if(k==='caps'||k==='shop'||k==='fairy')adopt()[k]=v;
 else if(k==='at'){B.at=+v;out(clock(+v))}else if(k==='distance'){B.distance=+v;out(v+' px')}else if(k==='angle'){B.angle=+v;out(v+'°')}else if(k==='crowd'){B.crowd=+v;out(v)}else if(k==='hp')B.hp=+v;else B[k]=v;
 // un curseur qu'on glisse garde sa prise : tout se redessine quand il est lache
 changed(end||e.target.type!=='range')}
document.addEventListener('keydown',e=>{
 if(!live||B.who==='me'||e.ctrlKey||e.altKey||e.metaKey||/^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName))return;
 const L=steps(B),i=L.findIndex(x=>x.w===B.w&&x.lv===B.lv);
 if(e.key===' '&&e.target.tagName!=='BUTTON'&&e.target.tagName!=='SUMMARY'){e.preventDefault();ONLY.pause()}
 else if(/^[1-9]$/.test(e.key)&&L[e.key-1]){const s=L[e.key-1];wear(s.w,s.lv);cycle=0;changed()}
 else if((e.key==='ArrowRight'||e.key==='ArrowLeft')&&e.target.getAttribute('role')!=='tab'){const s=L[(i+(e.key==='ArrowRight'?1:L.length-1))%L.length];wear(s.w,s.lv);cycle=0;changed()}});

/* ---- tout le monde ---- */
return{
 /** Affiche ou cache l'onglet : cache, le jeu est en pause. */
 show(on){
  live=on;$('#bench').hidden=!on;if(!on){look();return}
  Pool.open(S.bench.v);hero.src='/icon/link/idle_down';
  if(!most&&S.bench.v)Pool.ask('most','',50,'fixe').then(r=>{most=r.stats;tiers=r.tiers;if(B.mode==='free')changed();else if(open.from)panel()},()=>{});
  draw();look();measures();link()},
 /** Le jeu du banc a ete refait (ou se prepare). */
 news(){if(!made||!live)return;if(S.bench.v&&S.bench.v!==shots.v){Pool.open(S.bench.v);this.show(true)}else if(!S.bench.v)screens()},
 take,press,input,
 /** Les deux jeux cote a cote : le reglage et sa reference. */
 compare(){side=true;draw();measures()},
 toggle(k,v){open[k]=v},
 mine:()=>({mode:B.mode,mine:clone(B.mine)}),name:()=>MODE[B.mode],
 /** DPS d'une arme avec les bonus du banc, dans une situation des grands tableaux. */
 async rate(w,lv,scene){
  const b={...clone(DEF),w,lv,mode:B.mode,mine:B.mine}, one=(o,seeds)=>Pool.ask('measure',{setup:setup(b,{...STD,...o}),secs:60,seeds},2,'rang');
  if(scene==='boss')return mean(await duels(b,2,'rang'));
  const r=await one({foule:{scene:'crowd'},melee:{scene:'boss_crowd'},cible:{scene:'target',distance:0}}[scene],scene==='foule'?3:scene==='melee'?2:1);
  return scene==='melee'?r.boss:r.dps}}})();
