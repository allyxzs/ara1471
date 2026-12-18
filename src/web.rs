//! Trilingual page for ARA 1471 (EN default, PT, ES): volunteer badge board.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1471 — Citizen Science Sky</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#831843,transparent),radial-gradient(820px 520px at 112% 112%,#4a044e,transparent),#14060f;color:#fdf2f8}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fce7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f472b6,#e879f9);color:#3b0a24}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#f5c6de;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.totals{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.total{border-radius:20px;padding:16px;background:rgba(244,114,182,.12);border:1px solid rgba(244,114,182,.35)}
.total small{display:block;color:#f9a8d4;font-weight:700;text-transform:uppercase;letter-spacing:.06em;font-size:12px}
.total b{font-size:clamp(26px,4vw,38px);display:block;margin-top:6px;overflow-wrap:anywhere}
.board{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:16px}
.proj{border-radius:26px;padding:20px 16px;text-align:center;background:rgba(255,255,255,.06);border:2px solid rgba(255,255,255,.12);cursor:pointer}
.proj.sel{border-color:#f472b6;box-shadow:0 0 24px rgba(244,114,182,.45)}
.medal{width:148px;height:148px;margin:4px auto 12px;border-radius:50%;display:grid;place-items:center;position:relative}
.medal .core{width:112px;height:112px;border-radius:50%;background:#1d0a18;display:flex;flex-direction:column;align-items:center;justify-content:center;border:1px solid rgba(244,114,182,.5)}
.star{width:30px;height:30px;background:linear-gradient(180deg,#fbcfe8,#f472b6);clip-path:polygon(50% 0,63% 35%,100% 35%,70% 57%,82% 100%,50% 74%,18% 100%,30% 57%,0 35%,37% 35%)}
.medal b{font-size:26px;margin-top:4px}
.proj h3{margin:6px 0 8px;font-size:19px;overflow-wrap:anywhere}
.tag{display:inline-block;border-radius:999px;padding:4px 12px;background:rgba(244,114,182,.18);border:1px solid rgba(244,114,182,.5);color:#fbcfe8;font-size:13px;font-weight:700;margin:2px}
.badges{display:flex;flex-wrap:wrap;gap:7px;justify-content:center;margin-top:12px}
.badge{width:44px;height:44px;border-radius:50%;display:grid;place-items:center;font-size:11px;font-weight:800;text-align:center;padding:3px;border:2px solid rgba(255,255,255,.18);color:#a87b94;background:rgba(255,255,255,.05)}
.badge.earned{border-color:#f472b6;color:#3b0a24;background:radial-gradient(circle at 35% 30%,#fbcfe8,#f472b6 70%);box-shadow:0 0 14px rgba(244,114,182,.65)}
.meta{color:#f5c6de;font-size:14px;line-height:1.6;margin-top:10px;overflow-wrap:anywhere}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:12px}
.stat{border-radius:18px;padding:14px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12)}
.stat small{display:block;color:#f9a8d4;font-weight:700;font-size:12px;text-transform:uppercase;letter-spacing:.05em}
.stat b{font-size:24px;display:block;margin-top:5px;overflow-wrap:anywhere}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#1d0a18;color:#fdf2f8;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f472b6,#e879f9);color:#3b0a24;cursor:pointer;margin-top:12px}
.note{color:#e8b4d0;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1471</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><div class="totals" id="totals"></div></section>
<section class="card"><h2 data-i18n="board"></h2><div class="board" id="board"></div></section>
<section class="card"><h2><span data-i18n="detail"></span> — <span id="selname">–</span></h2>
<div class="stats" id="stats"></div><p class="note" id="nextline"></p></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="track"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Citizen Science Sky",subtitle:"A volunteer badge board for citizen-science astronomy: progress to each project goal, days left at the current pace, badges earned by contribution thresholds and community totals — private and offline.",board:"Volunteer badge board",detail:"Project detail",try:"Track your projects",tryhint:"Paste JSON like the example ({\"projects\":[...]}) with name, category, contributions, goal, volunteers, hours and per_day, and track locally.",track:"Track",limits:"Honest limits: a local tracker for numbers you provide. It does not connect to any citizen-science platform, verify classifications or replace the projects' official records.",projects:"Projects",contributions:"Contributions",volunteers:"Volunteers",hours:"Hours",overall:"Overall progress",badges:"Badges earned",goal:"Goal",remaining:"Remaining",eta:"Days to goal",days:"days",done:"Goal reached",unknown:"No pace yet",per_day:"Per day",per_volunteer:"Per volunteer",level:"Level",next_badge:"Next badge",to_next:"contributions to go",all_badges:"All badges earned",galaxies:"Galaxies",exoplanets:"Exoplanets",asteroids:"Asteroids",stars:"Stars",comets:"Comets",nebulae:"Nebulae",completed:"Completed",advanced:"Advanced",active:"Active",starting:"Starting",seeded:"Seeded",stargazer:"Stargazer",observer:"Observer",classifier:"Classifier",hunter:"Hunter",veteran:"Veteran",legend:"Legend",ok:"Board updated.",err:"Invalid JSON or project data."},
pt:{title:"Céu da Ciência Cidadã",subtitle:"Quadro de medalhas de voluntários da astronomia cidadã: progresso até a meta de cada projeto, dias restantes no ritmo atual, medalhas por limiares de contribuições e totais da comunidade — privado e offline.",board:"Quadro de medalhas dos voluntários",detail:"Detalhe do projeto",try:"Acompanhe seus projetos",tryhint:"Cole JSON como o exemplo ({\"projects\":[...]}) com name, category, contributions, goal, volunteers, hours e per_day, e acompanhe localmente.",track:"Acompanhar",limits:"Limites honestos: acompanhador local dos números que você fornece. Não se conecta a nenhuma plataforma de ciência cidadã, não verifica classificações nem substitui os registros oficiais dos projetos.",projects:"Projetos",contributions:"Contribuições",volunteers:"Voluntários",hours:"Horas",overall:"Progresso geral",badges:"Medalhas conquistadas",goal:"Meta",remaining:"Restantes",eta:"Dias até a meta",days:"dias",done:"Meta alcançada",unknown:"Sem ritmo ainda",per_day:"Por dia",per_volunteer:"Por voluntário",level:"Nível",next_badge:"Próxima medalha",to_next:"contribuições faltando",all_badges:"Todas as medalhas conquistadas",galaxies:"Galáxias",exoplanets:"Exoplanetas",asteroids:"Asteroides",stars:"Estrelas",comets:"Cometas",nebulae:"Nebulosas",completed:"Concluído",advanced:"Avançado",active:"Ativo",starting:"Começando",seeded:"Semeado",stargazer:"Observador do céu",observer:"Observador",classifier:"Classificador",hunter:"Caçador",veteran:"Veterano",legend:"Lenda",ok:"Quadro atualizado.",err:"JSON ou dados de projeto inválidos."},
es:{title:"Cielo de Ciencia Ciudadana",subtitle:"Tablero de medallas de voluntarios de la astronomía ciudadana: progreso hasta la meta de cada proyecto, días restantes al ritmo actual, medallas por umbrales de contribuciones y totales de la comunidad — privado y sin conexión.",board:"Tablero de medallas de voluntarios",detail:"Detalle del proyecto",try:"Sigue tus proyectos",tryhint:"Pega JSON como el ejemplo ({\"projects\":[...]}) con name, category, contributions, goal, volunteers, hours y per_day, y síguelo localmente.",track:"Seguir",limits:"Límites honestos: un seguidor local de los números que aportas. No se conecta a ninguna plataforma de ciencia ciudadana, no verifica clasificaciones ni sustituye los registros oficiales de los proyectos.",projects:"Proyectos",contributions:"Contribuciones",volunteers:"Voluntarios",hours:"Horas",overall:"Progreso general",badges:"Medallas ganadas",goal:"Meta",remaining:"Restantes",eta:"Días hasta la meta",days:"días",done:"Meta alcanzada",unknown:"Aún sin ritmo",per_day:"Por día",per_volunteer:"Por voluntario",level:"Nivel",next_badge:"Próxima medalla",to_next:"contribuciones faltantes",all_badges:"Todas las medallas ganadas",galaxies:"Galaxias",exoplanets:"Exoplanetas",asteroids:"Asteroides",stars:"Estrellas",comets:"Cometas",nebulae:"Nebulosas",completed:"Completado",advanced:"Avanzado",active:"Activo",starting:"Empezando",seeded:"Sembrado",stargazer:"Mirador del cielo",observer:"Observador",classifier:"Clasificador",hunter:"Cazador",veteran:"Veterano",legend:"Leyenda",ok:"Tablero actualizado.",err:"JSON o datos de proyecto no válidos."}};
const ALLBADGES=["stargazer","observer","classifier","hunter","veteran","legend"];
let lang=localStorage.getItem("ara1471-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function fmt(n){return Number(n).toLocaleString(lang==="pt"?"pt-BR":lang);}
function etaText(t,p){if(p.eta_days===null)return t.unknown;if(p.eta_days===0)return t.done;return fmt(p.eta_days)+" "+t.days;}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 const tot=[[t.projects,data.count],[t.contributions,fmt(data.total_contributions)],[t.volunteers,fmt(data.total_volunteers)],[t.hours,fmt(data.total_hours)],[t.overall,data.overall_pct.toFixed(1)+"%"],[t.badges,data.badges_earned]];
 document.getElementById("totals").innerHTML=tot.map(x=>'<div class="total"><small>'+x[0]+'</small><b>'+x[1]+'</b></div>').join("");
 document.getElementById("board").innerHTML=data.ranking.map((p,i)=>{
  const pct=Math.min(100,p.progress_pct);
  const chips=ALLBADGES.map(b=>'<span class="badge'+(p.badges.includes(b)?" earned":"")+'" title="'+t[b]+'">'+t[b].slice(0,4)+'</span>').join("");
  return '<article class="proj'+(i===sel?" sel":"")+'" data-i="'+i+'"><div class="medal" style="background:conic-gradient(#f472b6 '+pct+'%,rgba(255,255,255,.12) 0)"><div class="core"><span class="star"></span><b>'+p.progress_pct.toFixed(1)+'%</b></div></div><h3>'+p.name+'</h3><span class="tag">'+(t[p.category]||p.category)+'</span><span class="tag">'+t[p.level]+'</span><div class="badges">'+chips+'</div><p class="meta">'+fmt(p.contributions)+" / "+fmt(p.goal)+" · "+etaText(t,p)+'</p></article>';}).join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const p=data.ranking[sel];
 document.getElementById("selname").textContent=p.name;
 const st=[[t.contributions,fmt(p.contributions)],[t.goal,fmt(p.goal)],[t.remaining,fmt(p.remaining)],[t.eta,etaText(t,p)],[t.volunteers,fmt(p.volunteers)],[t.hours,fmt(p.hours)],[t.per_day,fmt(p.per_day)],[t.per_volunteer,fmt(p.per_volunteer)],[t.level,t[p.level]],[t.badges,p.badges.length+" / "+ALLBADGES.length]];
 document.getElementById("stats").innerHTML=st.map(x=>'<div class="stat"><small>'+x[0]+'</small><b>'+x[1]+'</b></div>').join("");
 document.getElementById("nextline").textContent=p.next_badge?(t.next_badge+": "+t[p.next_badge]+" ("+fmt(p.next_threshold)+") — "+fmt(p.to_next_badge)+" "+t.to_next):t.all_badges;}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1471-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/track",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({projects:[{name:"Galaxy Morphology Quest",category:"galaxies",contributions:48250,goal:60000,volunteers:1840,hours:9650,per_day:420}]},null,2);
apply();
</script></body></html>
"#;
