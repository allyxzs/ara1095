//! Trilingual page for ARA 1095 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1095 — Urban Agriculture Monitor</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#14532d,transparent),radial-gradient(820px 520px at 112% 112%,#052e16,transparent),#04120a;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#d1fae5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#3ddc84,#22c55e);color:#052e16}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a7d7bb;max-width:740px;line-height:1.55}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.stat small{color:#3ddc84;font-weight:800;letter-spacing:.08em;text-transform:uppercase}.stat b{display:block;font-size:42px;margin-top:6px}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.beds{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:16px}
.bed{border-radius:24px;padding:18px;background:linear-gradient(180deg,rgba(61,220,132,.14),rgba(120,72,20,.28));border:2px solid #666;cursor:pointer}
.bed.thriving{border-color:#3ddc84}.bed.stable{border-color:#a3e635}.bed.attention{border-color:#facc15}.bed.critical{border-color:#ef4444}
.bed.sel{box-shadow:0 0 0 3px #3ddc84,0 0 26px rgba(61,220,132,.45)}
.soil{height:54px;border-radius:14px;margin:14px 0;background:repeating-linear-gradient(90deg,#3f2a12 0 26px,#543813 26px 52px);position:relative;overflow:hidden}
.soil i{position:absolute;left:0;bottom:0;top:0;background:linear-gradient(90deg,rgba(56,189,248,.15),rgba(56,189,248,.55))}
.sprouts{font-size:24px;letter-spacing:8px;color:#3ddc84;text-shadow:0 0 12px rgba(61,220,132,.7)}
.bed b.big{font-size:40px}.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:8px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#38bdf8,#3ddc84)}
.tag{display:inline-block;border-radius:999px;padding:4px 10px;margin:4px 4px 0 0;background:rgba(250,204,21,.18);border:1px solid rgba(250,204,21,.55);color:#fef08a;font-size:13px;font-weight:700}
.meta{display:flex;flex-wrap:wrap;gap:8px 16px;color:#c8ecd6;margin-top:10px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#061a0f;color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#3ddc84,#22c55e);color:#052e16;cursor:pointer;margin-top:12px}
.note{color:#9fc9ae;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1095</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats">
<div class="stat"><small data-i18n="meanhealth"></small><b id="mean">–</b></div>
<div class="stat"><small data-i18n="totalharvest"></small><b id="total">–</b></div>
<div class="stat"><small data-i18n="alerts"></small><b id="nalerts">–</b></div>
<div class="stat"><small data-i18n="harvestsoon"></small><b id="soon">–</b></div>
</section>
<section class="card"><h2 data-i18n="beds"></h2><div class="beds" id="beds"></div>
<h3><span data-i18n="focus"></span>: <span id="focusname">–</span></h3><p id="focusdetail" class="note"></p></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Urban Agriculture Monitor",subtitle:"Your city garden beds at a glance: soil moisture, temperature, expected harvest, days to harvest and pest pressure — with alerts, private and offline.",meanhealth:"Mean health",totalharvest:"Harvest (kg)",alerts:"Active alerts",harvestsoon:"Harvest ≤7d",beds:"Garden beds (neediest first)",focus:"Focus bed",try:"Monitor your beds",tryhint:"Paste JSON like the example ({\"beds\":[...]}) and monitor locally.",analyze:"Monitor",limits:"Honest limits: a local indicator organizer from readings you provide, with fictional demo data on a fixed date. It does not replace an agronomist or official guidance on soil, water, pests or food safety.",moisture:"moisture",temp:"temp",harvest:"harvest",days:"days to harvest",pests:"pests",health:"health",thriving:"thriving",stable:"stable",attention:"needs attention",critical:"critical",dry_soil:"Dry soil — water soon",waterlogged:"Waterlogged — check drainage",heat_stress:"Heat stress — shade/water",cold_stress:"Cold stress — protect beds",pests_high:"High pest pressure",harvest_soon:"Harvest soon",harvest_overdue:"Harvest overdue",noalerts:"No alerts for this bed.",ok:"Beds updated.",err:"Invalid JSON or readings."},
pt:{title:"Monitor de Agricultura Urbana",subtitle:"Seus canteiros urbanos num relance: umidade do solo, temperatura, colheita esperada, dias para colher e pressão de pragas — com alertas, privado e offline.",meanhealth:"Saúde média",totalharvest:"Colheita (kg)",alerts:"Alertas ativos",harvestsoon:"Colheita ≤7d",beds:"Canteiros (mais necessitados primeiro)",focus:"Canteiro em foco",try:"Monitore seus canteiros",tryhint:"Cole JSON como o exemplo ({\"beds\":[...]}) e monitore localmente.",analyze:"Monitorar",limits:"Limites honestos: organizador local de indicadores a partir de leituras que você fornece, com dados demo fictícios em data fixa. Não substitui agrônomo nem orientação oficial sobre solo, água, pragas ou segurança alimentar.",moisture:"umidade",temp:"temp.",harvest:"colheita",days:"dias p/ colheita",pests:"pragas",health:"saúde",thriving:"florescendo",stable:"estável",attention:"precisa de atenção",critical:"crítico",dry_soil:"Solo seco — regue logo",waterlogged:"Encharcado — confira a drenagem",heat_stress:"Estresse de calor — sombra/água",cold_stress:"Estresse de frio — proteja os canteiros",pests_high:"Pressão alta de pragas",harvest_soon:"Colheita próxima",harvest_overdue:"Colheita atrasada",noalerts:"Sem alertas neste canteiro.",ok:"Canteiros atualizados.",err:"JSON ou leituras inválidas."},
es:{title:"Monitor de Agricultura Urbana",subtitle:"Tus canteros urbanos de un vistazo: humedad del suelo, temperatura, cosecha esperada, días para cosechar y presión de plagas — con alertas, privado y sin conexión.",meanhealth:"Salud media",totalharvest:"Cosecha (kg)",alerts:"Alertas activas",harvestsoon:"Cosecha ≤7d",beds:"Canteros (más necesitados primero)",focus:"Cantero en foco",try:"Monitorea tus canteros",tryhint:"Pega JSON como el ejemplo ({\"beds\":[...]}) y monitorea localmente.",analyze:"Monitorear",limits:"Límites honestos: organizador local de indicadores a partir de lecturas que aportas, con datos demo ficticios en fecha fija. No sustituye a un agrónomo ni la orientación oficial sobre suelo, agua, plagas o seguridad alimentaria.",moisture:"humedad",temp:"temp.",harvest:"cosecha",days:"días p/ cosecha",pests:"plagas",health:"salud",thriving:"floreciendo",stable:"estable",attention:"necesita atención",critical:"crítico",dry_soil:"Suelo seco — riega pronto",waterlogged:"Encharcado — revisa el drenaje",heat_stress:"Estrés de calor — sombra/agua",cold_stress:"Estrés de frío — protege los canteros",pests_high:"Presión alta de plagas",harvest_soon:"Cosecha próxima",harvest_overdue:"Cosecha atrasada",noalerts:"Sin alertas en este cantero.",ok:"Canteros actualizados.",err:"JSON o lecturas no válidas."}};
let lang=localStorage.getItem("ara1095-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("mean").textContent=data.mean_health.toFixed(1);
 document.getElementById("total").textContent=data.total_harvest_kg.toFixed(1);
 document.getElementById("nalerts").textContent=data.alert_count;
 document.getElementById("soon").textContent=data.harvest_soon;
 document.getElementById("beds").innerHTML=data.beds.map((a,i)=>
  '<article class="bed '+a.status+(i===sel?" sel":"")+'" data-i="'+i+'"><div class="sprouts">♧ ♧ ♧ ♧</div><strong>'+a.bed+' · '+a.crop+'</strong>'
  +'<div class="soil"><i style="width:'+a.moisture+'%"></i></div>'
  +'<b class="big">'+a.health.toFixed(0)+'</b> <span>'+t.health+' · '+t[a.status]+'</span>'
  +'<div class="meta"><span>'+t.moisture+' '+a.moisture+'%</span><span>'+t.temp+' '+a.temp_c+'°C</span><span>'+t.harvest+' '+a.harvest_kg+' kg</span><span>'+a.days_to_harvest+' '+t.days+'</span><span>'+t.pests+' '+a.pests+'/10</span></div>'
  +'<div class="bar"><i style="width:'+a.moisture+'%"></i></div>'
  +a.alerts.map(x=>'<span class="tag">'+t[x]+'</span>').join("")+'</article>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const a=data.beds[sel];
 document.getElementById("focusname").textContent=a.bed+" · "+a.crop;
 document.getElementById("focusdetail").textContent=a.alerts.length?a.alerts.map(x=>t[x]).join(" · "):t.noalerts;}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1095-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/monitor",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({beds:[{bed:"Rooftop A",crop:"Tomatoes",moisture:62,temp_c:26,harvest_kg:12.5,days_to_harvest:4,pests:2}]},null,2);
apply();
</script></body></html>
"#;
