// Un fil du navigateur qui mesure sans image, avec le meme code que le jeu a l'ecran : d'abord `{open}` (le jeu deja compile), puis
// des questions `{what, ask}` -> `{got}` ou `{error}`, dans l'ordre.
let begin;
const ready=new Promise(r=>begin=r);
async function open({v,module,dir}){
 const [pak,game]=await Promise.all([fetch(`/${dir}/data.pak?v=${v}`).then(r=>r.arrayBuffer()),import(`/${dir}/game.js?v=${v}`)]);
 self.astpPak=new Uint8Array(pak);
 await game.default({module_or_path:module});
}
onmessage=async({data:d})=>{
 if(d.open)return begin(open(d.open));
 try{await ready;const got=JSON.parse(self.banc[d.what](JSON.stringify(d.ask)));if(got.error)throw Error(got.error);postMessage({got})}
 catch(e){postMessage({error:String(e.message||e)})}
};
