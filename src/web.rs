//! Trilingual page for ARA 1003 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1003 — River Guardian</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#7c2d12,transparent),radial-gradient(800px 500px at 110% 110%,#451a03,transparent),#140b03;color:#fff7ed}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffedd5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f59e0b,#f97316);color:#431407}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#e7c9a9;max-width:720px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.matrix{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px}
.risk{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:2px solid #666}
.risk.red{border-color:#ef4444}.risk.amber{border-color:#f59e0b}.risk.green{border-color:#22c55e}
.dot{width:26px;height:26px;border-radius:50%;display:inline-block;vertical-align:middle;margin-right:10px}
.red .dot{background:#ef4444;box-shadow:0 0 16px #ef4444}.amber .dot{background:#f59e0b;box-shadow:0 0 16px #f59e0b}.green .dot{background:#22c55e;box-shadow:0 0 16px #22c55e}
.risk b{font-size:40px;display:block;margin-top:8px}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:10px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#f59e0b,#f97316)}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#f59e0b}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#170d02;color:#fff7ed;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#f59e0b,#f97316);color:#431407;cursor:pointer;margin-top:12px}
.note{color:#d6b48c;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1003</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2><span data-i18n="matrix"></span> — <span id="reachname">–</span></h2>
<div class="matrix" id="matrix"></div>
<h3 data-i18n="plan"></h3><ul id="actions"></ul></section>
<section class="card"><h2 data-i18n="ranking"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"River Guardian",subtitle:"A riverside guard post for prevention: flood, erosion, pollution and drought risk per reach, with a prevention plan — private and offline.",matrix:"Risk matrix",plan:"Prevention plan",ranking:"Priority ranking by reach",try:"Assess your reaches",tryhint:"Paste JSON like the example ({\"reaches\":[...]}) with scores 0–10 and assess locally.",analyze:"Assess",limits:"Honest limits: a local prevention organizer based on scores you provide. It does not replace official monitoring agencies or civil defense; in an emergency follow official guidance.",flood:"Flood",erosion:"Erosion",pollution:"Pollution",drought:"Drought",low:"low",moderate:"moderate",high:"high",critical:"critical",overall:"overall",inspect_dikes:"Inspect dikes and levees",clear_drains:"Clear drains and culverts",alert_residents:"Alert riverside residents",plant_riparian:"Plant riparian vegetation",stabilize_banks:"Stabilize eroding banks",monitor_cracks:"Monitor cracks and slides",trace_sources:"Trace pollution sources",sample_water:"Sample water quality",notify_authority:"Notify the environmental authority",save_water:"Promote water saving",protect_springs:"Protect springs and headwaters",plan_rationing:"Plan fair water rationing",ok:"Assessment updated.",err:"Invalid JSON or scores."},
pt:{title:"Guardião de Rios",subtitle:"Posto de guarda ribeirinho para prevenção: risco de enchente, erosão, poluição e seca por trecho, com plano de prevenção — privado e offline.",matrix:"Matriz de riscos",plan:"Plano de prevenção",ranking:"Ranking de prioridade por trecho",try:"Avalie seus trechos",tryhint:"Cole JSON como o exemplo ({\"reaches\":[...]}) com notas 0–10 e avalie localmente.",analyze:"Avaliar",limits:"Limites honestos: organizador local de prevenção a partir de notas que você fornece. Não substitui órgãos oficiais de monitoramento nem a defesa civil; em emergência siga as orientações oficiais.",flood:"Enchente",erosion:"Erosão",pollution:"Poluição",drought:"Seca",low:"baixo",moderate:"moderado",high:"alto",critical:"crítico",overall:"geral",inspect_dikes:"Inspecionar diques e taludes",clear_drains:"Desobstruir drenos e bueiros",alert_residents:"Alertar moradores ribeirinhos",plant_riparian:"Plantar mata ciliar",stabilize_banks:"Estabilizar margens erodidas",monitor_cracks:"Monitorar trincas e deslizamentos",trace_sources:"Rastrear fontes de poluição",sample_water:"Coletar amostras de água",notify_authority:"Notificar o órgão ambiental",save_water:"Promover economia de água",protect_springs:"Proteger nascentes e cabeceiras",plan_rationing:"Planejar racionamento justo",ok:"Avaliação atualizada.",err:"JSON ou notas inválidas."},
es:{title:"Guardián de Ríos",subtitle:"Puesto de guardia ribereño para la prevención: riesgo de inundación, erosión, contaminación y sequía por tramo, con plan de prevención — privado y sin conexión.",matrix:"Matriz de riesgos",plan:"Plan de prevención",ranking:"Ranking de prioridad por tramo",try:"Evalúa tus tramos",tryhint:"Pega JSON como el ejemplo ({\"reaches\":[...]}) con notas 0–10 y evalúa localmente.",analyze:"Evaluar",limits:"Límites honestos: organizador local de prevención a partir de notas que aportas. No sustituye a los organismos oficiales de monitoreo ni a defensa civil; en una emergencia sigue las indicaciones oficiales.",flood:"Inundación",erosion:"Erosión",pollution:"Contaminación",drought:"Sequía",low:"bajo",moderate:"moderado",high:"alto",critical:"crítico",overall:"general",inspect_dikes:"Inspeccionar diques y taludes",clear_drains:"Desobstruir drenajes y alcantarillas",alert_residents:"Alertar a vecinos ribereños",plant_riparian:"Plantar vegetación ribereña",stabilize_banks:"Estabilizar márgenes erosionadas",monitor_cracks:"Monitorear grietas y deslizamientos",trace_sources:"Rastrear fuentes de contaminación",sample_water:"Tomar muestras de agua",notify_authority:"Notificar al organismo ambiental",save_water:"Promover el ahorro de agua",protect_springs:"Proteger nacientes y cabeceras",plan_rationing:"Planificar racionamiento justo",ok:"Evaluación actualizada.",err:"JSON o notas no válidas."}};
let lang=localStorage.getItem("ara1003-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function light(v){return v>=7?"red":v>=4?"amber":"green";}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],a=data.ranking[sel];
 document.getElementById("reachname").textContent=a.reach;
 document.getElementById("matrix").innerHTML=["flood","erosion","pollution","drought"].map(k=>
  '<div class="risk '+light(a[k])+'"><span class="dot"></span><strong>'+t[k]+'</strong><b>'+a[k].toFixed(1)+'</b><div class="bar"><i style="width:'+(a[k]*10)+'%"></i></div></div>').join("");
 document.getElementById("actions").innerHTML=a.actions.map(x=>"<li>"+t[x]+"</li>").join("");
 document.getElementById("rows").innerHTML=data.ranking.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+r.reach+'</strong><span>'+t.overall+' '+r.overall.toFixed(2)+' · '+t[r.level]+' · '+t[r.dominant]+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1003-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({reaches:[{reach:"Foz Serena",flood:8.4,erosion:6.1,pollution:7.2,drought:2}]},null,2);
apply();
</script></body></html>
"#;
