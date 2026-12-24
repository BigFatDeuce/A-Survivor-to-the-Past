'use strict';
// La page du labo : onglets de resultats et lancement des tests. Le banc d'essai est dans bench.js. `STATIC` (page exportee) : les
// resultats et les images sont dans le fichier, sans serveur ni banc.
const $=(s,e=document)=>e.querySelector(s), $$=(s,e=document)=>[...e.querySelectorAll(s)];
const STATIC=window.STATIC;
const esc=s=>String(s??'').replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const icon=(i,c='')=>`<img class="px ${c}" src="${STATIC?STATIC.pics[i]||'':'/icon/'+i}" alt="" loading="lazy">`;
const fr=(x,d=0)=>Number(x).toLocaleString('fr-FR',{maximumFractionDigits:d});
const time=s=>s<60?`${Math.max(1,Math.round(s))} s`:s<3600?`${Math.round(s/60)} min`:`${Math.floor(s/3600)} h ${String(Math.round(s%3600/60)).padStart(2,'0')}`;
const day=t=>new Date(t*1000).toLocaleString('fr-FR',{day:'numeric',month:'short',hour:'2-digit',minute:'2-digit'});
const signed=x=>`${x>0?'+':x<0?'−':''}${fr(Math.abs(x))} %`;
const TABS={banc:'Banc d’essai',dps:'DPS',liens:'Interactions',stages:'Stages',persos:'Personnages',bilan:'À regarder',tests:'Tests'};
if(STATIC){delete TABS.banc;delete TABS.tests}
const WORD={bug:'À corriger',alerte:'À vérifier',fort:'Trop fort',faible:'Trop faible',info:'À savoir'};
let S,V,job={state:'libre'},tab=location.hash.slice(1).split('=')[0],run='',old='';
if(!TABS[tab])tab=Object.keys(TABS)[0];
const pick={sections:new Set(),precision:1,weapons:new Set()};

async function call(path,body){
 const r=await fetch('/api/'+path,body&&{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
 const j=await r.json();if(!r.ok)throw Error(j.error||'Erreur');return j}
async function refresh(){
 [S,V]=STATIC?[STATIC.setup,STATIC.view]:await Promise.all([call('setup'),call('view'+(run?'?run='+encodeURIComponent(run):''))]);
 mine.key='';head();draw()}

/* ---- en-tete ---- */
const what=h=>h.seul.length?h.seul.slice(0,2).join(', ')+(h.seul.length>2?'…':''):h.sections.length>=6?'tous les tests':h.sections.map(s=>(S.sections[s]||s).split(' ')[0]).join(', ');
const label=h=>`${day(h.date)} · ${what(h)}`;
function head(){
 $('#tabs').innerHTML=Object.entries(TABS).map(([k,v])=>`<button role="tab" data-tab="${k}" aria-selected="${k===tab}">${v}</button>`).join('');
 // le banc mesure en direct : il ne lit aucune mesure rangee
 $('#src').hidden=!!STATIC||tab==='banc'||tab==='tests';
 $('#run').innerHTML=`<option value="">Les plus récentes</option>`+S.history.map(h=>`<option value="${h.id}" ${h.id===run?'selected':''}>${esc(label(h))}</option>`).join('')}
$('#run').onchange=e=>{run=e.target.value;refresh()};
$('#tabs').onclick=e=>{const b=e.target.closest('button');if(b)go(b.dataset.tab)};
function go(t){tab=t;history.replaceState(0,'','#'+t);head();draw();$(`[data-tab=${t}]`).scrollIntoView({block:'nearest',inline:'center'})}
/** Ouvre le banc sur un reglage. */
function bench(o){if(STATIC)return;Bench.take(o);go('banc');scrollTo({top:0,behavior:'smooth'})}
const arm=i=>S.weapons.find(w=>w.id===i), stat=i=>S.stats.find(s=>s.id===i), item=i=>S.items.find(x=>x.id===i);
/** Bonus en mots : « Puissance +20 %, Quantité +1 ». */
const num=(s,v)=>{const x=Math.abs(v);return(v>0?'+':v<0?'−':'')+(stat(s)?.pct?fr(100*x)+' %':fr(x,1))};
const words=L=>L.map(([s,v])=>`${stat(s)?.name||s} ${num(s,v)}`).join(', ');
const gather=L=>{const t={};for(const[s,v]of L)t[s]=(t[s]||0)+v;for(const s in t)t[s]=Math.round(t[s]*1e4)/1e4;return t};
/** Ce qu'un objet donne a ce niveau : les niveaux s'ajoutent. */
const itemStats=(id,l)=>item(id).levels.slice(0,l).flat();
const none=t=>`<div class="panel"><p>${t}</p></div>`;
const seg=(d,o,cur,c='')=>`<span class="seg ${c}">${Object.entries(o).map(([k,v])=>`<button data-set="${d}" data-v="${k}" aria-pressed="${String(k)===String(cur)}">${v}</button>`).join('')}</span>`;
const when=k=>V.dates[k]?`<span class="soft small push">mesuré le ${day(V.dates[k])}</span>`:'';
const bar=(v,top,color,text)=>`<div class="bar"><div class="track"><i style="width:${100*Math.min(1,v/top)}%;background:${color}"></i></div><b class="num">${text}</b></div>`;

/* ---- travail en cours ---- */
function showJob(){
 const j=job,box=$('#job');if(j.state==='libre'){box.innerHTML='';return}
 const on=j.state==='cours', left=on?Math.max(0,j.steps.slice(j.n).reduce((a,s)=>a+s.est,0)-j.now):0;
 const word={cours:'',fini:'Terminé',arrete:'Arrêté',rate:'Le test a échoué'}[j.state];
 if(box.dataset.id!==j.id+j.state){box.dataset.id=j.id+j.state;
  box.innerHTML=`<div class="panel job ${j.state}"><div class="head" style="margin:0">${icon(on?'link/walk_side':j.state==='fini'?'icon_triforce_full':'link/idle_down','walk')}<div><h2>${on?'':word+' : '}${esc(j.title)}</h2><span class="soft num" id="left"></span></div>
   ${on?'<button class="btn stop push" data-do="stop">Arrêter</button>':`<span class="push links">${j.state==='fini'?'<button class="btn go" data-do="result">Voir le résultat</button>':''}<button class="btn" data-do="hide">Fermer</button></span>`}</div>
   ${on?`<div class="steps">${j.steps.map(s=>`<div style="flex-grow:${Math.max(.6,Math.sqrt(s.est/20))}"><i><b></b></i><span>${esc(s.label)}</span></div>`).join('')}</div>`:''}${j.error?`<pre>${esc(j.error)}</pre>`:''}</div>`}
 if(on)$$('.steps div',box).forEach((d,k)=>{d.className=k<j.n?'done':k===j.n?'on':'';$('b',d).style.width=k<j.n?'100%':k===j.n?Math.min(96,100*j.now/j.steps[k].est)+'%':'0'});
 $('#left',box).textContent=on?`depuis ${time(j.total)}, reste environ ${time(left||5)}`:`en ${time(j.stopped??=j.total)}`}
let hidden='',timer;
const busy=()=>$$('[data-need]').forEach(b=>b.disabled=job.state==='cours'||b.dataset.need==='no');
async function poll(){
 try{const was=job.state,j=await call('state'),v=S.bench.v;S.bench=j.bench;if(S.bench.v!==v||S.bench.busy||S.bench.error)Bench.news();
  if(j.id!==hidden){j.stopped=j.id===job.id?job.stopped:undefined;job=j;showJob();if(was==='cours'&&j.state!=='cours')await refresh()}
  busy();$('#lost')?.remove()}
 catch{if(!$('#lost'))$('#job').insertAdjacentHTML('beforebegin','<div class="panel" id="lost">Le labo ne répond plus. La page reprendra dès qu’il sera rouvert.</div>')}
 clearTimeout(timer);timer=setTimeout(poll,job.state==='cours'?1000:4000)}
async function launch(body){try{hidden='';job=await call('start',body);showJob();busy();clearTimeout(timer);timer=setTimeout(poll,1000);scrollTo({top:0,behavior:'smooth'})}catch(e){alert(e.message)}}

/* ---- DPS ---- */
const D={scene:'foule',kind:'tout',mode:'liste',sort:'max',state:'max',col:'foule'};
const SITU={foule:'Dans la foule',boss:'Boss, 1 contre 1',melee:'Boss dans la foule',cible:'Une cible immobile'};
const STATE={un:'Niveau 1',max:'Niveau max',cap:'Au cap',libre:'Sans cap'}, TONE={un:'var(--s1)',max:'var(--s2)',cap:'var(--s3)',libre:'var(--s4)'};
const KIND={tout:'Toutes',base:'Armes de base',fusion:'Fusions'};
/** Lignes d'une arme par etat : niveau 1, dernier niveau (sans bonus), bonus au cap, sans cap. */
function table(){
 const T={};
 for(const r of V.power.rows){const t=T[r.id]??={id:r.id},w=arm(r.id);if(!w)continue;if(r.state==='cap'||r.state==='libre')t[r.state]=r;else{if(r.state==='1'&&!w.fusion)t.un=r;if(!t.max||+r.state>+t.max.state)t.max=r}}
 return Object.values(T).filter(t=>arm(t.id)&&t.max&&(D.kind==='tout'||arm(t.id).fusion===(D.kind==='fusion')))}
/** « Mes bonus » : les memes mesures avec la panoplie du banc, faites a l'instant par le navigateur. */
const mine={key:'',vals:{},n:0};
function rank(){
 const g=Bench.mine(), key=JSON.stringify(g)+D.scene;if(mine.key===key)return;
 mine.key=key;mine.vals={};mine.n=0;Pool.open(S.bench.v);
 const L=S.weapons;L.forEach(w=>Bench.rate(w.id,w.levels,D.scene).then(v=>{if(mine.key!==key)return;mine.vals[w.id]=v;mine.n++;clearTimeout(rank.t);rank.t=setTimeout(()=>tab==='dps'&&draw(),150)},()=>{}))}
function dps(){
 if(!V.power)return none('Aucune arme dans cette mesure. Onglet Tests : « DPS des armes ».');
 const M={liste:'Classement',carte:'Carte',boss:'Boss par boss',tableau:'Tout en chiffres'};
 const ctl=D.mode==='liste'?seg('scene',SITU,D.scene):seg('state',STATE,D.state);
 return`<div class="panel"><div class="head"><h2>DPS de chaque arme, sur 1 minute</h2>${when('armes')}<p class="soft">Dégâts par seconde, arme seule. Au cap : tous les bonus à leur maximum. Sans cap : tout ce que le jeu peut donner, comme si rien ne l’arrêtait.${V.power.stale?' <b style="color:var(--gold)">Le jeu a changé depuis cette mesure.</b>':''}</p></div>
 <div class="sort" style="margin-bottom:16px">${seg('mode',M,D.mode)}${seg('kind',KIND,D.kind)}${ctl}</div>${{liste:ladder,carte:map,boss:duels,tableau:sheet}[D.mode]()}</div>`}
const val=(t,s)=>s==='mine'?mine.vals[t.id]:t[s]?.[D.scene][0];
function ladder(){
 const T=table(), withMine=!!mine.key, keys=[...Object.keys(STATE),...withMine?['mine']:[]];
 if(!keys.includes(D.sort))D.sort='max';
 const top=Math.max(1,...T.flatMap(t=>['max','cap','libre'].map(s=>val(t,s)||0))), n=v=>v==null?'–':fr(v,v<10?1:0);
 T.sort((a,b)=>(val(b,D.sort)??-1)-(val(a,D.sort)??-1));
 const names={...STATE,mine:'Mes bonus'}, tone={...TONE,mine:'var(--mine)'};
 return`${STATIC?'':`<div class="links" style="margin-bottom:8px"><button class="btn mini" data-do="mine" ${S.bench.v?'':'disabled'}>Classer avec mes bonus du banc</button><span class="soft small">${withMine?mine.n<S.weapons.length?`mesure en cours, ${mine.n} sur ${S.weapons.length}`:`bonus du banc : ${Bench.name()}`:'mesuré à l’instant, dans cette page'}</span></div>`}
 <div class="rows"><div class="row h ${withMine?'p5':'p4'}"><span></span><span class="nm"></span><span class="nest"></span>${keys.map(k=>`<button data-set="sort" data-v="${k}" aria-pressed="${D.sort===k}" title="Classer par : ${names[k]}"><i style="background:${tone[k]}"></i>${names[k]}</button>`).join('')}</div>
 ${T.map(t=>`<button class="row ${withMine?'p5':'p4'}" data-dps="${t.id}">${icon(arm(t.id).icon)}<span class="nm">${esc(arm(t.id).name)}</span><span class="nest">${['libre','cap','max','un'].filter(s=>t[s]).map(s=>`<i style="width:${100*val(t,s)/top}%;background:${TONE[s]}"></i>`).join('')}${withMine&&mine.vals[t.id]!=null?`<i class="m" style="width:${100*Math.min(1,mine.vals[t.id]/top)}%"></i>`:''}</span>${keys.map(k=>`<span class="n num ${k===D.sort?'on':''}">${n(val(t,k))}</span>`).join('')}</button>`).join('')}</div>`}
const median=L=>{const a=L.filter(x=>x>0).sort((x,y)=>x-y);return a.length?a[a.length>>1]:1};
/** Nuage d'armes, deux axes logarithmiques. */
function cloud(P,{c='map',h=[],x='',y='',corner=true,open=()=>''}={}){
 const lim=k=>{const L=P.map(p=>p[k]).filter(v=>v>0);return[Math.min(...L)/1.25,Math.max(...L)*1.25]}, X=lim('x'), Y=lim('y'), at=(v,[a,b])=>100*Math.min(1,Math.max(0,Math.log(Math.max(v,a)/a)/Math.log(b/a)));
 const ticks=([a,b])=>[.5,1,2,5,10,20,50,100,200,500,1000,2000].filter(t=>t>a&&t<b);
 return`<div class="${c}" style="position:relative">${c!=='map'?'':ticks(X).map(t=>`<div class="grid" style="left:${at(t,X)}%;top:0;bottom:0;width:1px"></div><span class="t num" style="left:${at(t,X)}%;bottom:-20px;transform:translateX(-50%)">${t}</span>`).join('')+ticks(Y).map(t=>`<div class="grid" style="bottom:${at(t,Y)}%;left:0;right:0;height:1px"></div><span class="t num" style="bottom:${at(t,Y)}%;right:calc(100% + 6px);transform:translateY(50%)">${t}</span>`).join('')}
 ${x?`<span class="axis" style="right:0;bottom:-42px">${x} →</span>`:''}${y?`<span class="axis" style="left:10px;top:8px">↑ ${y}</span>`:''}${corner&&c==='map'?'<span class="corner" style="right:12px;top:10px">forte partout</span><span class="corner" style="left:12px;bottom:10px">faible partout</span>':''}
 ${P.map(p=>`<button class="dot ${arm(p.id).fusion?'f':''}" ${open(p)} data-tipt="${esc(p.tip)}" aria-label="${esc(arm(p.id).name)}" style="left:${at(p.x,X)}%;top:${100-at(p.y,Y)}%">${icon(arm(p.id).icon)}</button>`).join('')}</div>`}
function map(){
 const P=table().filter(t=>t[D.state]).map(t=>{const r=t[D.state];return{id:t.id,x:r.foule[0],y:r.boss[0],tip:`<b>${esc(arm(t.id).name)}</b><span>foule <b style="font-size:inherit">${fr(r.foule[0],1)}</b></span><span>boss <b style="font-size:inherit">${fr(r.boss[0],1)}</b></span>`}});
 return cloud(P,{x:'DPS dans la foule',y:'DPS contre un boss, 1 contre 1',open:p=>`data-dps="${p.id}"`})}
const cell=(v,top)=>`background:color-mix(in oklab,var(--boss) ${Math.round(82*Math.sqrt(Math.min(1,v/top)))}%,var(--night))`;
function duels(){
 const T=table().filter(t=>t[D.state]), B=V.power.bosses.map(i=>S.bosses.find(b=>b.id===i)).filter(Boolean), top=Math.max(...T.flatMap(t=>t[D.state].bosses));
 T.sort((a,b)=>b[D.state].boss[0]-a[D.state].boss[0]);
 const best=B.map((_,k)=>Math.max(...T.map(t=>t[D.state].bosses[k])));
 return`<p class="soft small" style="margin-bottom:8px">DPS contre chaque boss de fin de stage, seul à seul. En gras : la meilleure arme contre ce boss. Touche une case pour voir le combat.</p><div class="scroll"><table class="heat"><tr><th></th>${B.map(b=>`<th title="${esc(b.name)}">${icon(b.icon)}<small>${esc(b.name.split(' ')[0])}</small></th>`).join('')}<th>Moyenne</th></tr>
 ${T.map(t=>`<tr><td><button class="who" data-dps="${t.id}">${icon(arm(t.id).icon)}<span class="nm">${esc(arm(t.id).name)}</span></button></td>${t[D.state].bosses.map((v,k)=>`<td><button style="${cell(v,top)}${v===best[k]?';font-weight:800;outline:2px solid var(--gold);outline-offset:-2px':''}" data-dps="${t.id}" data-boss="${B[k]?.id}">${fr(v,v<10?1:0)}</button></td>`).join('')}<td><b class="num">${fr(t[D.state].boss[0],1)}</b></td></tr>`).join('')}</table></div>`}
const COLS={foule:['Foule',r=>r.foule[0]],boss:['Boss seul',r=>r.boss[0]],melee:['Boss, dans la foule',r=>r.melee[0]],melee_tout:['Boss + foule, en tout',r=>r.melee_tout[0]],cible:['Une cible',r=>r.cible[0]],hits:['Touches/s',r=>r.hits],volley:['Ennemis par coup',r=>r.volley],crit:['Critiques %',r=>r.crit],held:['Ennemis figés %',r=>r.held],tiles:['Zone (cases)',r=>r.tiles],edge:['Portée (px)',r=>r.edge],near:['Distance tenue',r=>r.near]};
function sheet(){
 const T=table().filter(t=>t[D.state]), f=COLS[D.col][1];T.sort((a,b)=>f(b[D.state])-f(a[D.state]));
 return`<div class="scroll"><table><tr><th></th>${Object.entries(COLS).map(([k,[n]])=>`<th class="r ${k===D.col?'on':''}"><button data-set="col" data-v="${k}" aria-pressed="${k===D.col}">${n}</button></th>`).join('')}</tr>${T.map(t=>`<tr><td><button class="who" data-dps="${t.id}">${icon(arm(t.id).icon)}${esc(arm(t.id).name)}</button></td>${Object.entries(COLS).map(([k,[,g]])=>{const v=g(t[D.state]);return`<td class="r num ${k===D.col?'on':''}">${fr(v,v<100?1:0)}</td>`}).join('')}</tr>`).join('')}</table></div>`}

/* ---- interactions ---- */
const L={mode:'bonus',m:'foule',kind:'base',duo:'',all:false};
const GAIN={foule:'Dégâts autour',cible:'Dégâts sur une cible',zone:'Zone couverte',portee:'Portée',touches:'Touches'};
/** Ecart en couleur : bleu en plus, orange en moins, gris sans effet. */
const tint=g=>{const a=Math.abs(g)<1?0:Math.min(1,.22+Math.sqrt(Math.abs(g)/100)*.62);return`background:${a?`color-mix(in oklab,var(--${g>0?'boss':'foule'}) ${Math.round(100*a)}%,#2b2952)`:'#23213f'};color:${a?'var(--ink)':'var(--soft)'}`};
function liens(){
 const M={bonus:'Bonus et objets',duos:'Duos d’armes',fusions:'Fusions',parties:'Objets en partie'};
 return`<div class="panel"><div class="head"><h2>Qui agit sur quoi</h2>${when({bonus:'bonus',duos:'duos',fusions:'armes',parties:'objets'}[L.mode])}</div><div class="sort" style="margin-bottom:14px">${seg('lmode',M,L.mode)}</div>${{bonus:matrix,duos,fusions,parties:objects}[L.mode]()}</div>`}
function matrix(){
 if(!V.links)return'<p>Pas encore mesuré. Onglet Tests : « Effet des bonus ».</p>';
 const d=V.links, m=d.metrics.indexOf(L.m), R=d.rows.filter(r=>arm(r.id)&&(L.kind==='tout'||arm(r.id).fusion===(L.kind==='fusion')));
 const cols=d.boosts.map((b,k)=>({b,k,s:stat(b),i:item(b)})).filter(c=>c.k&&(c.s||c.i)), stats=cols.filter(c=>c.s), items=cols.filter(c=>c.i);
 const H=c=>c.s?`<th data-tipt="${esc(`<b>${c.s.name}</b>à son cap : ${num(c.b,c.s.cap)}`)}">${esc({Might:'Puiss.',Cooldown:'Rech.',Amount:'Quant.',Speed:'Vitesse',Duration:'Durée'}[c.b]||c.s.name)}<small class="num">${num(c.b,c.s.cap)}</small></th>`:`<th data-item="${c.b}">${icon(c.i.icon)}</th>`;
 const line=(r,c)=>{const v=r.values[c.k][m],b=r.values[0][m],g=b?100*(v/b-1):0;return`<td><button style="${tint(g)}" data-link="${r.id}:${c.b}" data-tipt="${esc(`<b>${esc(arm(r.id).name)} + ${esc((c.s||c.i).name)}</b>${d.metrics.map((k,n)=>{const p=r.values[0][n],q=p?100*(r.values[c.k][n]/p-1):0;return`<span>${GAIN[k]} <b style="font-size:inherit">${Math.abs(q)<1?'aucun effet':signed(q)}</b></span>`}).join('')}`)}">${Math.abs(g)<1?'·':(g>0?'+':'−')+fr(Math.abs(g))}</button></td>`};
 return`<div class="sort" style="margin-bottom:12px">${seg('lm',GAIN,L.m)}${seg('lkind',KIND,L.kind)}</div><p class="soft small" style="margin-bottom:8px">Ce que chaque bonus à son cap, et chaque objet au dernier niveau, change à l’arme au dernier niveau, en %. Un point : aucun effet. Un bonus que l’arme ne sait pas utiliser devient des dégâts, d’où les +20 % de Vitesse au marteau. Touche une case pour voir les deux côte à côte.</p>
 <div class="scroll" style="max-height:78vh"><table class="heat"><tr><th></th>${stats.map(H).join('')}<th class="gap"></th>${items.map(H).join('')}</tr>${R.map(r=>`<tr><td><button class="who" data-dps="${r.id}">${icon(arm(r.id).icon)}<span class="nm">${esc(arm(r.id).name)}</span></button></td>${stats.map(c=>line(r,c)).join('')}<td class="gap"></td>${items.map(c=>line(r,c)).join('')}</tr>`).join('')}</table></div>`}
function duos(){
 if(!V.duos)return'<p>Pas encore mesuré. Onglet Tests : « Duos d’armes ».</p>';
 const P=V.duos.filter(p=>arm(p[0])&&arm(p[1])&&(!L.duo||p[0]===L.duo||p[1]===L.duo)).map(p=>p[1]===L.duo?[p[1],p[0],...p.slice(2)]:p).sort((a,b)=>b[2]-a[2]);
 const top=Math.max(10,...P.map(p=>Math.abs(p[2]))), n=L.duo?L.all?P.length:8:10, row=p=>`<button class="duoR" data-pair="${p[0]}:${p[1]}">${icon(arm(p[0]).icon)}${icon(arm(p[1]).icon)}<span>${L.duo?esc(arm(p[1]).name):`${esc(arm(p[0]).name)} et ${esc(arm(p[1]).name)}`}</span><span class="diverge"><i style="${p[2]>=0?'left:50%;border-radius:0 4px 4px 0;background:var(--boss)':'right:50%;border-radius:4px 0 0 4px;background:var(--foule)'};width:${50*Math.abs(p[2])/top}%"></i></span><b class="num">${Math.abs(p[2])<1?'=':signed(p[2])}</b><span class="r soft num">${fr(p[4])}</span></button>`;
 const H='<div class="duoR soft small" style="padding-bottom:0"><span></span><span></span><span></span><span></span><span class="r">ensemble</span><span class="r">DPS</span></div>';
 return`<p class="soft small" style="margin-bottom:10px">Dans la foule, dégâts des deux armes portées ensemble, comparés à la somme de chacune seule. En plus : elles s’aident (ennemis figés, rassemblés, repoussés au bon endroit). En moins : elles se gênent. Touche un duo pour le voir.</p>
 <div class="picks" style="margin-bottom:16px"><button class="pick small" data-set="duo" data-v="" aria-pressed="${!L.duo}">Tous</button>${S.weapons.map(w=>`<button class="pick" data-set="duo" data-v="${w.id}" data-name="${esc(w.name)}" aria-label="${esc(w.name)}" aria-pressed="${L.duo===w.id}">${icon(w.icon)}</button>`).join('')}</div>
 ${L.all&&L.duo?`<h3>${esc(arm(L.duo).name)} avec chaque arme</h3><div class="pairs">${H}${P.map(row).join('')}</div>`:`<div class="duoG"><div><h3>${L.duo?`Les meilleures avec : ${esc(arm(L.duo).name)}`:'Les duos qui s’aident le plus'}</h3><div class="pairs">${H}${P.slice(0,n).map(row).join('')}</div></div><div><h3>${L.duo?'Les moins bonnes':'Les duos qui se gênent le plus'}</h3><div class="pairs">${H}${P.slice(-n).reverse().map(row).join('')}</div></div></div>`}
 ${L.duo?`<p style="margin-top:12px"><button class="btn mini" data-do="all">${L.all?'Seulement les extrêmes':'Voir toutes les armes'}</button></p>`:''}`}
function fusions(){
 if(!V.power)return'<p>Pas encore mesuré. Onglet Tests : « DPS des armes ».</p>';
 const k=D.kind;D.kind='tout';const T=Object.fromEntries(table().map(t=>[t.id,t.max]));D.kind=k;
 const F=S.weapons.filter(w=>w.fusion&&T[w.id]&&T[w.source]).map(w=>({w,o:arm(w.source),g:['foule','boss','cible'].map(m=>T[w.id][m][0]/Math.max(.01,T[w.source][m][0])).concat(T[w.id].tiles/Math.max(.1,T[w.source].tiles))})).sort((a,b)=>b.g[0]-a.g[0]);
 const top=Math.max(...F.flatMap(f=>f.g.slice(0,2)));
 return`<p class="soft small" style="margin-bottom:10px">Ce que la fusion multiplie, par rapport à l’arme de base à son dernier niveau. Touche une ligne pour voir les deux côte à côte.</p><div class="scroll"><table><tr><th>Fusion</th><th>Recette</th><th class="r">Foule</th><th class="r">Boss</th><th class="r">Une cible</th><th class="r">Zone</th></tr>
 ${F.map(({w,o,g})=>`<tr><td><button class="who" data-fuse="${w.id}">${icon(w.icon)}${esc(w.name)}</button></td><td><span class="who">${icon(o.icon)}+${icon(item(w.with)?.icon||'')}<span class="soft small">${esc(o.name)} et ${esc(item(w.with)?.name||w.with)}</span></span></td>${g.map((x,n)=>`<td class="r num" style="${n<2?`background:linear-gradient(90deg,transparent ${100-90*x/top}%,#2f5fb066 ${100-90*x/top}%)`:''}"><b class="${x<1.05?'down':''}">×${fr(x,1)}</b></td>`).join('')}</tr>`).join('')}</table></div>`}
function objects(){
 if(!V.items.length)return'<p>Pas encore mesuré. Onglet Tests : « Objets en partie ».</p>';
 const tone=(x,inv)=>Math.abs(x)<5?'soft':(x>0)!==!!inv?'up':'down', C=[['dps','Dégâts autour'],['boss_dps','Sur une cible'],['kills','Vaincus'],['taken','Dégâts subis',1],['rupees','Rubis']];
 const table=(t,p,R)=>R.length?`<h3 style="margin-top:18px">${t}</h3><p class="soft small">${p}</p><div class="scroll"><table><tr><th></th>${C.map(c=>`<th class="r">${c[1]}</th>`).join('')}</tr>
 ${R.map(i=>`<tr><td><span class="who" ${i.icon?`data-item="${i.id}"`:''}>${i.icon?icon(i.icon):''}${esc(i.name)}</span></td>${C.map(([k,,inv])=>`<td class="r num ${tone(i[k][0],inv)}" title="marge ±${fr(i[k][1],1)} %">${Math.abs(i[k][0])<Math.max(2,i[k][1])?'·':signed(i[k][0])}</td>`).join('')}</tr>`).join('')}</table></div>`:'';
 return`<p class="soft small">Quatre armes portées par un joueur simulé, dans de vraies hordes. Un point : pas d’écart net, le hasard d’une partie pèse plus.</p>${table('Chaque objet au dernier niveau','Écart avec la même partie sans l’objet.',V.items.filter(i=>i.icon))}${table('Un seul bonus','La même mesure, pour situer les objets.',V.items.filter(i=>!i.icon))}`}

/* ---- a regarder ---- */
function bilan(){
 if(!V.dates.verdicts)return none('Cette mesure ne donne pas de verdict : il faut les stages, les bugs ou toutes les armes.');
 const F=V.findings, bugs=F.filter(f=>f.kind==='bug'||f.kind==='alerte').length, C=F.filter(f=>!f.far);
 const far=(k,t)=>{const L=F.filter(f=>f.far&&f.kind===k);return L.length?`<div><h3><span class="tag ${k}">${t}</span></h3><div class="pairs"><div class="spot soft small"><span></span><span></span><span class="r">foule</span><span class="r">boss</span><span class="r">piste</span></div>${L.map(f=>`<button class="spot" data-dps="${f.id}">${icon(arm(f.id).icon)}<span>${esc(arm(f.id).name)}${arm(f.id).fusion?' <span class="soft small">fusion</span>':''}</span><b class="num">${fr(f.far[0])} %</b><b class="num">${fr(f.far[1])} %</b><span class="r soft num">dégâts ×${fr(f.far[2],2)}</span></button>`).join('')}</div></div>`:''};
 return`<div class="panel"><div class="head"><h2>${bugs?`${bugs} point${bugs>1?'s':''} à vérifier`:V.checked?'Aucun bug trouvé':'À regarder'}</h2>${when('verdicts')}<p class="soft">Ce que le labo a trouvé seul.</p></div>
 <div class="cards">${C.map(f=>`<div class="card"><span class="tag ${f.kind}">${WORD[f.kind]}</span> <span class="soft small">· ${esc(f.area)}</span><h3>${esc(f.title)}</h3><p class="soft small">${esc(f.detail)}</p>${f.id&&!STATIC?`<p style="margin-top:10px"><button class="btn mini" data-dps="${f.id}">Voir sur le banc</button></p>`:''}</div>`).join('')||'<p>Rien à signaler.</p>'}</div></div>
 ${C.length<F.length?`<div class="panel"><div class="head"><h2>Armes loin des autres</h2><p class="soft">Au dernier niveau, sans bonus. 100 % : l’arme médiane, parmi les armes de base ou parmi les fusions. Piste : de quoi revenir près des autres. À toi de juger si l’écart est voulu.</p></div><div class="duoG">${far('fort','Au-dessus')}${far('faible','En dessous')}</div></div>`:''}`}

/* ---- stages ---- */
function stages(){
 if(!V.stages.length&&!V.loot.length)return none('Aucun stage dans cette mesure. Onglet Tests : « Stages et boss ».');
 const W={'en route':'Joueur moyen, en Normal',heros:'Très bon joueur, en Héros'}, T={'en route':'var(--boss)',heros:'var(--foule)'};
 const topF=Math.max(3,...V.stages.flatMap(s=>Object.keys(W).map(k=>s.who[k]?.falls||0)))*1.05, topB=Math.max(60,...V.stages.flatMap(s=>Object.keys(W).flatMap(k=>[s.who[k]?.mid||0,s.who[k]?.final||0])))*1.05;
 const key=`<span class="key">${Object.entries(W).map(([k,t])=>`<span><i style="background:${T[k]}"></i>${t}</span>`).join('')}</span>`;
 const O=V.loot, topL=Math.max(150,...O.map(x=>x.secs))*1.05;
 return(V.stages.length?`<div class="panel"><div class="head"><h2>Difficulté</h2>${key}${when('stages')}<p class="soft">Combien de fois le joueur simulé tombe à zéro cœur dans une partie.</p></div>
 <div class="rows">${V.stages.map(s=>`<div class="row">${icon((s.last||s.boss)?.icon||'link')}<span>${esc(s.name)}</span><span class="bars">${Object.keys(W).filter(k=>s.who[k]).map(k=>bar(s.who[k].falls,topF,T[k],fr(s.who[k].falls,1))).join('')}</span></div>`).join('')}</div></div>
 <div class="panel"><div class="head"><h2>Durée des boss</h2>${key}</div><div class="rows">${V.stages.flatMap(s=>[['mid',s.boss],['final',s.last]].filter(x=>x[1]).map(([p,b])=>`<div class="row">${icon(b.icon)}<span>${esc(b.name)}<br><span class="soft small">${esc(s.name)}</span></span><span class="bars">${Object.keys(W).filter(k=>s.who[k]?.[p]).map(k=>bar(s.who[k][p],topB,T[k],fr(s.who[k][p])+' s')).join('')||'<span class="soft small">jamais vaincu dans ces parties</span>'}</span></div>`)).join('')}</div></div>`:'')
 +(O.length?`<div class="panel"><div class="head"><h2>Objets spéciaux</h2><span class="key"><span><i style="background:var(--good);opacity:.5"></i>voulu : ${V.want[0]} à ${V.want[1]} s</span></span>${when('butin')}<p class="soft">Temps moyen entre deux objets trouvés, sans Chance.</p></div>
 <div class="rows">${O.map(s=>`<div class="row">${icon('chest_big/closed')}<span>${esc(s.name)}</span><span class="bars"><div class="bar"><div class="track"><u style="left:${100*V.want[0]/topL}%;width:${100*(V.want[1]-V.want[0])/topL}%"></u><i style="width:${100*s.secs/topL}%;background:var(--boss)"></i></div><b class="num">${s.secs} s</b></div></span></div>`).join('')}</div></div>`:'')}

/* ---- personnages ---- */
const P={who:'persos',sort:'depart',find:''};
const COL={depart:'DPS au départ',foule:'DPS, arme au max',boss:'DPS sur un boss, arme au max',gain:'Effet de ses bonus',hearts:'Résistance'}, LOT={foule:'Dégâts, foule',boss:'Dégâts, boss',hearts:'Résistance'};
const plain=s=>s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'');
function persos(){
 const C=V.chars.filter(c=>c.set===(P.who==='lots'));
 if(!V.chars.length)return none('Aucun personnage dans cette mesure. Onglet Tests : « Personnages et lots ».');
 const lot=P.who==='lots', cols=lot?LOT:COL, by=cols[P.sort]?P.sort:'foule', gap=lot||by==='gain', all=[...C].sort((a,b)=>b[by]-a[by]), top=Math.max(...C.map(c=>Math.abs(c[by])))*1.02, R=all.map((c,k)=>[k+1,c]).filter(([,c])=>plain(c.name).includes(plain(P.find)));
 return`<div class="panel"><div class="head"><h2>${P.who==='lots'?'Lots de statistiques':'Personnages'}</h2>${when('personnages')}<p class="soft">${lot?'Ce que chaque lot change, en moyenne sur toutes les armes de départ.':by==='hearts'?'Cœurs au départ, armure comprise.':by==='gain'?'Dégâts en plus ou en moins que la même arme sans bonus.':'Une minute au banc avec son arme et ses bonus.'} Du plus fort au plus faible.${by==='hearts'?'':' Course, Chance de butin, Attraction et Croissance ne se voient pas ici.'}</p></div>
 <div class="sort" style="margin-bottom:14px">${seg('pwho',{persos:'Personnages',lots:'Lots'},P.who)}${seg('psort',cols,by)}<input type="search" id="find" value="${esc(P.find)}" placeholder="Chercher" aria-label="Chercher" style="width:200px"></div>
 <div class="rows">${R.map(([k,c])=>`<${STATIC?'div':'button'} class="row" ${STATIC?'':`data-char="${c.id}"`}>${icon(c.icon)}<span><span class="soft small num">${k}. </span>${esc(c.name)}${lot?'':`<br><span class="soft small">${esc(c.weapon)}</span>`}</span><span class="bars">${bar(Math.abs(c[by]),top,gap&&c[by]<0?'var(--bad)':gap?'var(--good)':'var(--boss)',gap?signed(c[by]):fr(c[by],1))}</span></${STATIC?'div':'button'}>`).join('')||'<p>Personne de ce nom dans cette mesure.</p>'}</div></div>`}

/* ---- tests ---- */
let diff=null;
const share=s=>{if(!pick.weapons.size||!S.arms.includes(s))return 1;const k=S.weapons.filter(w=>[...pick.weapons].some(p=>w.id.includes(p))).length/S.weapons.length;return s==='duos'?k*k:k};
const cost=s=>S.estimate[s+pick.precision]*share(s);
const same=L=>L.length===pick.sections.size&&L.every(s=>pick.sections.has(s));
const canPick=()=>pick.sections.size&&[...pick.sections].every(s=>S.arms.includes(s));
function tests(){
 if(!canPick())pick.weapons.clear();
 const total=[...pick.sections].reduce((a,s)=>a+cost(s),4), sum=(p,L)=>L.reduce((a,s)=>a+S.estimate[s+p],4);
 const PR=[['Les armes','DPS, bonus et duos',S.arms,1,'icon_sword'],['Avis rapide','Tout, en gros traits',S.all,0,'icon_boots'],['Mesure complète','Tout, avec précision',S.all,1,'icon_book']];
 const o=(v,L=S.history)=>L.map(h=>`<option value="${h.id}" ${h.id===v?'selected':''}>${esc(label(h))}</option>`).join('');
 const before=old||(S.history.slice(1).find(h=>h.sections.some(s=>S.history[0].sections.includes(s)))||S.history[1])?.id;
 return`<div class="panel"><div class="head"><h2>Que veux-tu mesurer ?</h2><p class="soft">Ces mesures remplissent les autres onglets. Elles tournent sur ce PC, le jeu n’est pas modifié.</p></div>
 <div class="presets">${PR.map((p,k)=>`<button class="preset" aria-pressed="${pick.precision===p[3]&&same(p[2])}" data-preset="${k}">${icon(p[4])}<span><b>${p[0]}</b><span class="soft small">${p[1]}, ${time(sum(p[3],p[2]))}</span></span></button>`).join('')}</div>
 <div class="group"><h3>Les tests</h3><div class="checks">${Object.entries(S.sections).map(([s,n])=>`<label class="check"><input type="checkbox" data-sec="${s}" ${pick.sections.has(s)?'checked':''}><span>${n}</span><span class="soft small num">${time(cost(s))}</span></label>`).join('')}</div></div>
 ${canPick()?`<div class="group"><h3>Les armes <span class="soft small">${pick.weapons.size?[...pick.weapons].map(i=>esc(arm(i).name)).join(', '):'toutes ; touche une arme pour ne mesurer qu’elle'}</span></h3><div class="picks">${S.weapons.map(w=>`<button class="pick" data-w="${w.id}" data-name="${esc(w.name)}" aria-label="${esc(w.name)}" aria-pressed="${pick.weapons.has(w.id)}">${icon(w.icon)}</button>`).join('')}</div></div>`:''}
 <div class="launch"><span>Précision</span><span class="seg">${S.precision.map((p,k)=>`<button data-prec="${k}" aria-pressed="${pick.precision===k}">${p}</button>`).join('')}</span>
 <span class="soft num">${pick.sections.size?`environ ${time(total)}`:'choisis au moins un test'}</span>
 <button class="btn go push" data-do="start" data-need="${pick.sections.size?'':'no'}" ${pick.sections.size&&job.state!=='cours'?'':'disabled'}>Lancer</button></div></div>
 ${agree()}
 ${S.history.length>1?`<div class="panel"><div class="head"><h2>Comparer deux mesures</h2><p class="soft">Seuls les écarts trop grands pour être dus au hasard s’affichent.</p></div>
 <div class="links"><label>Avant <select id="cold">${o(before)}</select></label><label>Après <select id="cnew">${o(S.history[0]?.id)}</select></label><button class="btn" data-do="compare">Comparer</button></div>
 ${diff?diff.length?`<div class="scroll" style="margin-top:16px;max-height:70vh"><table><tr><th>Quoi</th><th>Mesure</th><th class="r">Avant</th><th class="r">Après</th><th class="r">Écart</th></tr>${diff.slice(0,300).map(d=>`<tr><td>${esc(d.who)}</td><td class="soft">${esc(d.what)}</td><td class="r num">${fr(d.old,1)}</td><td class="r num">${fr(d.new,1)}</td><td class="r num"><b>${signed(d.gap)}</b></td></tr>`).join('')}</table></div>`:'<p style="margin-top:16px">Aucun écart net entre ces deux mesures.</p>':''}</div>`:''}
 <div class="panel"><div class="head"><h2>Toutes les mesures</h2><a class="btn mini push" style="color:inherit;text-decoration:none" href="/export" download="labo.html">Télécharger la page et ses résultats</a></div><div class="scroll"><table><tr><th>Date</th><th>Contenu</th><th class="r">Durée</th><th></th></tr>${S.history.map(h=>`<tr><td>${day(h.date)}</td><td>${esc(what(h))}</td><td class="r num">${time(h.secs)}</td><td class="r"><button class="btn mini" data-run="${h.id}">Voir</button></td></tr>`).join('')}</table></div></div>`}
/** Le banc contre les vraies parties : de quoi savoir si ses chiffres valent quelque chose. */
function agree(){
 const A=V.agreement;if(!A)return'';
 const grade=r=>r>=.8?'très bon':r>=.6?'bon':r>=.4?'moyen':'faible';
 return`<div class="panel"><div class="head"><h2>Le banc dit-il vrai ?</h2><p class="soft">Chaque arme : son DPS sur le banc (vers la droite) et sa force dans ${A.games} parties de vrais joueurs (vers le haut). Si les armes suivent la diagonale, le banc les classe comme les joueurs. 1 : le même ordre ; 0 : aucun rapport.</p></div>
 <div class="fits">${A.rows.map(r=>`<div><h3>${r.scene==='foule'?'Foule':'Boss'}, ${r.group}</h3><p class="soft small">accord ${grade(r.rank)} : <b class="num">${fr(r.rank,2)}</b></p>${cloud(r.dots.filter(d=>arm(d[0])).map(([id,x,y])=>({id,x,y,tip:`<b>${esc(arm(id).name)}</b><span>banc <b style="font-size:inherit">${fr(x,1)}</b></span><span>vraies parties <b style="font-size:inherit">${fr(y,1)}</b></span>`})),{c:'fit',corner:false})}</div>`).join('')}</div></div>`}

/* ---- commandes ---- */
const VIEW_OF={dps,liens,stages,persos,bilan,tests};
function draw(){
 if(!STATIC)Bench.show(tab==='banc');
 $('#view').hidden=tab==='banc';if(tab!=='banc')$('#view').innerHTML=VIEW_OF[tab]()}
const SCENE={foule:'crowd',boss:'boss',melee:'boss_crowd',cible:'target'}, BONUS={cap:'cap',libre:'free'};
const SETTER={scene:v=>{D.scene=v;if(mine.key)rank()},kind:v=>D.kind=v,mode:v=>D.mode=v,sort:v=>D.sort=v,state:v=>D.state=v,col:v=>D.col=v,lmode:v=>L.mode=v,lm:v=>L.m=v,lkind:v=>L.kind=v,duo:v=>{L.duo=v;L.all=false},pwho:v=>P.who=v,psort:v=>P.sort=v};
document.addEventListener('click',async e=>{
 const b=e.target.closest('button');if(!b||b.disabled)return;const d=b.dataset;
 if(d.b)return Bench.press(b);
 if(d.set){SETTER[d.set](d.v);return draw()}
 // une ligne d'un tableau : le banc montre la meme arme, dans le meme etat et la meme situation
 if(d.dps){if(STATIC)return;const list=tab==='dps'&&D.mode==='liste',k=tab!=='dps'?'max':list?D.sort:D.state;
  return bench({w:d.dps,lv:k==='un'?1:arm(d.dps).levels,mode:BONUS[k]||'none',scene:d.boss?'boss':list?SCENE[D.scene]:'grid',...d.boss?{boss:d.boss}:{},...k==='mine'?Bench.mine():{}})}
 if(STATIC&&(d.link||d.pair||d.fuse||d.char))return;
 if(d.link){const[w,x]=d.link.split(':');bench({w,lv:arm(w).levels,mode:'mine',mine:{items:item(x)?{[x]:item(x).levels.length}:{},bonus:stat(x)?{[x]:stat(x).cap}:{}},ref:'bare',scene:L.m==='cible'?'target':'grid'});return Bench.compare()}
 if(d.pair){const[x,y]=d.pair.split(':');return bench({w:x,lv:arm(x).levels,extra:[[y,arm(y).levels]],scene:'crowd',ref:'bare'})}
 if(d.fuse){bench({w:d.fuse,lv:1,scene:'grid',ref:'max'});return Bench.compare()}
 if(d.char){const set=d.char.startsWith('custom.');const c=S.chars.find(x=>x.id===d.char);return bench({w:set?'sword':c.weapon,lv:1,mode:'mine',mine:{[set?'set':'char']:set?d.char.slice(7):d.char},scene:'crowd',ref:'one'})}
 if(d.prec){pick.precision=+d.prec;return draw()}
 if(d.w){pick.weapons.has(d.w)?pick.weapons.delete(d.w):pick.weapons.add(d.w);return draw()}
 if(d.preset){const k=+d.preset;pick.sections=new Set(k===0?S.arms:S.all);pick.precision=k===1?0:1;return draw()}
 if(d.run){run=d.run;await refresh();return result(S.history.find(x=>x.id===run))}
 switch(d.do){
  case'mine':rank();D.sort='mine';return draw();
  case'all':L.all=!L.all;return draw();
  case'start':return launch({sections:[...pick.sections],precision:pick.precision,weapons:[...pick.weapons]});
  case'stop':b.disabled=true;return call('stop',{});
  case'hide':hidden=job.id;job={state:'libre'};$('#job').dataset.id='';return showJob();
  case'result':run='';await refresh();return result(S.history.find(x=>x.id===job.result.run));
  case'compare':old=$('#cold').value;{const n=$('#cnew').value;diff=await call(`compare?new=${encodeURIComponent(n)}&old=${encodeURIComponent(old)}`);draw();$('#cnew').value=n}}
});
/** L'onglet qui montre une mesure. */
function result(h){const s=h.sections;go(s.length>=6||s[0]==='anomalies'?'bilan':s.includes('armes')?'dps':s.includes('bonus')||s.includes('duos')||s.includes('objets')?'liens':s.includes('personnages')?'persos':'stages');
 if(tab==='liens'){L.mode=s.includes('bonus')?'bonus':s.includes('duos')?'duos':'parties';draw()}}
document.addEventListener('input',e=>{if(e.target.dataset?.in)Bench.input(e,false);else if(e.target.id==='find'){P.find=e.target.value;const at=e.target.selectionStart;draw();const f=$('#find');f.focus();f.setSelectionRange(at,at)}});
document.addEventListener('change',e=>{const s=e.target.dataset?.sec;if(e.target.dataset?.in&&e.target.type==='range')Bench.input(e,true);else if(s){e.target.checked?pick.sections.add(s):pick.sections.delete(s);draw();$(`[data-sec=${s}]`).focus()}});
document.addEventListener('toggle',e=>{if(e.target.dataset?.k)Bench.toggle(e.target.dataset.k,e.target.open)},true);
// bulle : nom d'une arme, effet d'un objet ou d'une relique, ou texte tout pret
document.addEventListener('pointermove',e=>{
 const t=$('#tip'),el=e.pointerType==='mouse'&&e.target.closest?.('[data-tipt],[data-name],[data-item],[data-relic]');if(!el){t.style.display='none';return}
 const d=el.dataset;let h=d.tipt||(d.name&&`<b>${esc(d.name)}</b>`);
 if(d.item){const i=item(d.item);h=i&&`<b>${esc(i.name)}</b>${i.levels.map((_,k)=>`<span>niveau ${k+1}<span>${esc(words(Object.entries(gather(itemStats(i.id,k+1)))))}</span></span>`).join('')}`}
 if(d.relic){const r=S.relics.find(x=>x.id===d.relic);h=`<b>${esc(r.name)}</b>${esc(words(r.stats))}`}
 if(!h)return;t.innerHTML=h;t.style.display='block';t.style.left=Math.max(4,Math.min(innerWidth-t.offsetWidth-8,e.clientX+16))+'px';t.style.top=Math.max(4,e.clientY+t.offsetHeight+24>innerHeight?e.clientY-t.offsetHeight-12:e.clientY+16)+'px'});
onhashchange=()=>{const[t,...x]=location.hash.slice(1).split('=');if(t==='banc'&&x.length){try{Bench.take(JSON.parse(decodeURIComponent(x.join('='))))}catch{}go('banc')}else if(TABS[t]&&t!==tab)go(t)};
(async()=>{
 const x=location.hash.split('=').slice(1).join('=');
 [S,V]=STATIC?[STATIC.setup,STATIC.view]:await Promise.all([call('setup'),call('view')]);
 S.arms?.forEach(s=>pick.sections.add(s));
 if(!STATIC&&tab==='banc'&&x){try{Bench.take(JSON.parse(decodeURIComponent(x)))}catch{}}
 head();draw();if(!STATIC)poll()})();
