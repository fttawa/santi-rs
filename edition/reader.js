"use strict";
(() => {
  const $ = id => document.getElementById(id);
  const book = JSON.parse($("book").textContent);
  const pages = book.pages, full = book.notes.length > 0;
  const narrow = matchMedia("(max-width:900px)");
  const still = matchMedia("(prefers-reduced-motion:reduce)");
  const decoder = new TextDecoder();
  const STORE = `santi.rs/1/${full ? "local" : "public"}/`;
  function get(key, fallback) {
    try { return JSON.parse(localStorage.getItem(STORE+key)) ?? fallback; }
    catch { return fallback; }
  }
  function save(key, value) {
    try { localStorage.setItem(STORE+key, JSON.stringify(value)); return true; }
    catch { return false; }
  }
  const clamp = (n,lo,hi) => Math.max(lo,Math.min(hi,n));
  const pad = (n,size=2) => String(n).padStart(size,"0");
  const select = (button,on) => button.setAttribute("aria-pressed",String(on));
  function el(tag, cls, value) {
    const elem = document.createElement(tag);
    if (cls) elem.className = cls;
    if (value != null) elem.textContent = value;
    return elem;
  }
  function icon(name, cls) {
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns,"svg"), use = document.createElementNS(ns,"use");
    use.setAttribute("href","#i-"+name);
    if (cls) svg.setAttribute("class",cls);
    svg.setAttribute("aria-hidden","true");
    svg.append(use);
    return svg;
  }
  function btn(label,fn,cls="btn",glyph) {
    const button = el("button",cls);
    if (glyph) button.append(icon(glyph));
    button.append(document.createTextNode(label));
    button.addEventListener("click",fn);
    return button;
  }
  let toastTimer;
  function toast(text) {
    $("toast").textContent=text;
    $("toast").hidden=false;
    clearTimeout(toastTimer);
    toastTimer=setTimeout(()=>{$("toast").hidden=true;},2250);
  }
  if (!full) {
    document.querySelector('[data-mode="original"]').hidden=true;
    $("passage").hidden=true;
    $("extras").querySelector("span").textContent="读本说明与快捷键";
  }
  let engine;
  function rust(name, ...args) {
    const packed = engine[name](...args);
    const ptr = Number(packed & 0xffffffffn), len = Number(packed >> 32n);
    return decoder.decode(new Uint8Array(engine.memory.buffer,ptr,len));
  }
  function initialize() {
    try {
      const bytes = Uint8Array.from(atob($("wasm").textContent), c=>c.charCodeAt(0));
      engine = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
      for (const [i,p] of pages.entries()) {
        if (rust("run",i,0)!==p.out || (p.choices && rust("run",i,1)!==p.alt))
          throw Error("Rust output mismatch at "+p.id);
      }
      $("runtime").textContent="Rust · WASM";
      $("runtime").parentNode.classList.add("ready");
    } catch(error) {
      console.warn("本机无法执行内嵌模块，已切换为 Rust 的预生成输出。",error);
      engine=null;
      $("runtime").textContent="Rust · 预生成";
      $("run").title="当前环境无法运行 WebAssembly，显示构建时的 Rust 结果";
      $("run").disabled=true;
    }
    $("wasm").remove();
    $("book").remove();
  }
  let current = 0, mode="pair", alt=false, filter="all", hit=null;
  let readTimer, manualScroll=false;
  let zoom = clamp(Number(get("zoom",0)) || 0,-2,5);
  const saved = new Set(get("marks",[]));
  const volumeHistory = [0,36,72];
  function setDark(dark) {
    document.documentElement.toggleAttribute("data-dark",dark);
    $("theme").replaceChildren(icon(dark?"day":"night"));
    $("theme").setAttribute("aria-label",dark?"切换日间阅读":"切换夜间阅读");
  }
  function resize(n) {
    zoom=clamp(zoom+n,-2,5);
    document.documentElement.style.setProperty("--zoom",zoom+"px");
    $("smaller").disabled=zoom<=-2; $("larger").disabled=zoom>=5; save("zoom",zoom);
  }
  function sidebar(on) {
    document.body.classList.toggle("sidebar-open",on);
    $("menu").setAttribute("aria-expanded",String(on));
    $("screen").hidden=!on || !narrow.matches;
    if (narrow.matches) $("reader").inert=on;
    else $("reader").inert=false;
    if(on) revealSelection();
  }
  function collapse(on) {
    document.body.classList.toggle("collapsed",on);
    $("panel").setAttribute("aria-expanded",String(!on));
    save("collapsed",on);
  }
  function showMenu() {
    if(narrow.matches) sidebar(true); else collapse(false);
  }
  function updatePin() {
    const on=saved.has(pages[current].id);
    select($("savePage"),on);
    $("savePage").title=on?"取消收藏":"收藏本节";
    $("savePage").setAttribute("aria-label",$("savePage").title);
  }
  function markPage() {
    const id=pages[current].id;
    if(saved.has(id)) saved.delete(id); else saved.add(id);
    const persisted=save("marks",[...saved]);
    updatePin(); toc(true);
    toast((saved.has(id)?"已收藏 ":"已取消收藏 ")+id+(persisted?"":" · 仅本次有效"));
  }
  function routeHash(index,view,other=false,paragraph=0) {
    return "#"+pages[index].id+(view==="pair"?"":"/"+view)+(other?"/alt":"")+(paragraph?"/p"+paragraph:"");
  }
  function parseRoute(hash) {
    const [id,...parts]=hash.replace(/^#/,"").split("/");
    let index=pages.findIndex(p=>p.id===id);
    if (index<0) index=0;
    const view=parts.includes("story")?"story":full&&parts.includes("original")?"original":"pair";
    const paragraph=Number((parts.find(s=>/^p\d+$/.test(s))||"p0").slice(1));
    return [index,view,parts.includes("alt"),paragraph];
  }
  function remember(paragraph=0,replace=false) {
    const hash=routeHash(current,mode,alt,paragraph);
    save("place",hash);
    if(hash!==location.hash) {
      try { history[replace?"replaceState":"pushState"](null,"",hash); }
      catch { location.hash=hash; }
    }
  }
  function navigate(i,view="pair",other=false,paragraph=0,match=null,replace=false) {
    if(i<0 || i>=pages.length) return;
    if($("pop").open) $("pop").close();
    clearTimeout(readTimer); manualScroll=false;
    current=i; mode=view; alt=!!(other && pages[i].choices && view==="pair"); hit=match;
    volumeHistory[pages[i].vol-1]=i;
    sidebar(false);
    remember(paragraph,replace);
    render(paragraph);
  }
  function goPage(delta) {
    const n=current+delta;
    if(n<0 || n>=pages.length) return;
    navigate(n,mode);
  }
  function byId(id) {
    return pages.findIndex(p=>p.id===id);
  }
  const paths = [
    ["一封信的去向","从等待第一声回应，到决定什么值得留在门外。",["1.14","1.23","1.24","1.33","2.17","3.13","3.36"]],
    ["谁有权替另一个人决定","沿着几次交接，看一件东西交出去以后，谁还能反悔。",["1.08","1.26","2.09","2.34","3.10","3.11","3.23","3.26"]],
    ["星星与船票","第一张船票替谁买，最后一艘船又带走了什么。",["1.21","2.04","2.25","2.29","2.30","3.07","3.30","3.31"]],
    ["读懂那三个故事","从说谎、讲故事，到一张几百年后才读懂的画。",["2.02","3.17","3.18","3.19","3.20","3.21","3.30"]],
    ["有一种空叫 None","隐藏、失去、等待、未知。四个截然不同的空位。",["1.01","1.03","1.09","1.27","2.18","3.16","3.36"]],
    ["三颗太阳","以预报、计算、一次极小的初值改动，试探天上的秩序。",["1.04","1.12","1.16","1.17","1.18","1.20"]],
  ];
  function related() {
    const box=$("related"); box.replaceChildren();
    if(mode!=="pair") return;
    const path=paths.find(([, , ids])=>ids.includes(pages[current].id));
    if(!path) return;
    const [name,,ids]=path, label=el("span");
    label.append(icon("path"),name);
    box.append(label);
    const pos=ids.indexOf(pages[current].id);
    const others=ids.slice(pos+1).concat(ids.slice(0,pos)).slice(0,2);
    for(const id of others) {
      const idx=byId(id);
      const link=btn(pages[idx].title,()=>navigate(idx),"follow");
      link.prepend(el("em","",id)); box.append(link);
    }
  }
  // Keep original paragraphs as text nodes, including all punctuation. Only
  // this edition's numeric footnotes receive a locally-created button.
  function appendMarked(host, text, key) {
    if (!key) { host.append(document.createTextNode(text)); return; }
    const lower=text.toLowerCase(), needle=key.toLowerCase();
    let begin=0, at;
    while((at=lower.indexOf(needle,begin))>=0) {
      host.append(document.createTextNode(text.slice(begin,at)),el("mark","",text.slice(at,at+key.length)));
      begin=at+key.length;
    }
    host.append(document.createTextNode(text.slice(begin)));
  }
  function appendParagraph(host,line,key="") {
    let start=0;
    for(const match of line.matchAll(/\[(\d+)\]/g)) {
      const n=Number(match[1]), notes=book.notes[pages[current].vol-1];
      const note=notes?.split("\n")[n];
      if(!note) continue;
      appendMarked(host,line.slice(start,match.index),key);
      const ref=btn(match[0],()=>modal(`脚注 ${n}`, [el("p","",note.replace(/^\d+\.\s*/,""))]),"footnote");
      ref.setAttribute("aria-label","脚注 "+n);
      host.append(ref); start=match.index+match[0].length;
    }
    appendMarked(host,line.slice(start),key);
  }
  function variants(q,vol) {
    if(vol===3&&q.includes("青铜时代"))return [q,q.replaceAll("青铜时代","青铜世纪")];
    if(vol===2&&q.includes("青铜世纪"))return [q,q.replaceAll("青铜世纪","青铜时代")];
    return [q];
  }
  function searchHit(p,value) {
    const kind=value.startsWith("rust:")?"rust":value.startsWith("text:")?"text":"all";
    let q=kind==="all"?value:value.slice(5).trim();
    if(!q) return null;
    if(kind==="all") {
      let address=q.replace(/[《》]/g,"").replace(/^三体/,"1.").replace(/^黑暗森林/,"2.").replace(/^死神永生/,"3.")
        .replace(/第/g,".").replace(/[章节]/g,"").replace(/[./：:\s·]+/g,".");
      const a=address.match(/^([123])\.(\d{1,2})$/);
      if(a && +a[1]===p.vol && +a[2]===p.num) return {preview:p.intro,key:"",rank:0};
      for(const key of variants(q,p.vol)) {
        const needle=key.toLowerCase();
        for(const [k,v] of [["title",p.title],["name",p.name],["intro",p.intro],["out",p.out],
             ["note",p.note],["choices",p.choices?.join(" · ")],["alt",p.alt],["group",p.group]]) {
          if(v?.toLowerCase().includes(needle))
            return {preview:k==="title"?p.intro:v,key,alt:k==="alt",rank:k==="title" || k==="name"?1:2};
        }
      }
    }
    if(kind!=="text") {
      const line=p.code.split("\n").find(line=>line.includes(q));
      if(line) return {preview:line.trim(),key:q,code:true,rank:3};
    }
    if(kind!=="rust" && full) {
      for(const key of variants(q,p.vol)) {
        const needle=key.toLowerCase();
        if(!p.text.toLowerCase().includes(needle)) continue;
        const lines=p.text.split("\n");
        const ix=lines.findIndex(l=>l.toLowerCase().includes(needle));
        if(ix>=0) return {preview:lines[ix],key,para:p.first+ix,rank:4};
      }
    }
    return null;
  }
  function toc(center=false) {
    const q=$("search").value.trim(), contents=$("contents");
    $("clearSearch").hidden=!q;
    $("searchBox").querySelector("kbd").hidden=!!q;
    document.querySelectorAll("[data-filter]").forEach(b=>select(b,b.dataset.filter===filter));
    const frag=document.createDocumentFragment();
    const matches=[];
    for(const [i,p] of pages.entries()) {
      if(filter==="branch"&&!p.choices || filter==="saved"&&!saved.has(p.id)) continue;
      if(!q && filter==="all" && p.vol!==pages[current].vol) continue;
      const result=q?searchHit(p,q):null;
      if(!q||result)matches.push({i,p,result});
    }
    if(q) matches.sort((a,b)=>a.result.rank-b.result.rank);
    let section;
    const group=(name,detail)=>{
      const heading=el("div","toc-group",name);
      heading.append(el("small","",detail)); frag.append(heading);
    };
    if(q)group("全书检索",matches.length+" 节");
    if(!matches.length){
      const why=q?(q==="rust:"?"在 rust: 后输入代码，例如 rust:take。":
        q.startsWith("text:")&&!full?"此文件是公开版，原文检索需要本地对照版。":
        "未找到相符的章节。试试「红岸」、「3.36」或「rust:take」。"):"还没有收藏。点一下正文右上方的书签，就能把这一节留在这里。";
      frag.append(el("p","empty",why));
    }
    for(const {i,p,result} of matches) {
      const label=filter==="all"?(p.vol===1?"第一卷 · 三体":p.group):p.book;
      if(!q && section!==label) {
        section=label;
        const total=matches.filter(({p:item})=>filter==="all"?p.vol===1||item.group===p.group:item.vol===p.vol).length;
        group(section,`${pad(total)} ${p.vol===1?"章":"节"}`);
      }
      const entry=btn("",()=>{
        if (result) navigate(i,result.para?"original":"pair",!!result.alt,result.para||0,result);
        else navigate(i,mode);
      }, "toc"+(result?" hit":""));
      entry.title=p.id+" "+p.title;
      entry.setAttribute("aria-current",String(current===i));
      const words=el("span","label"), title=el("span");
      appendMarked(title,p.title,result?.key); words.append(title);
      if(result) {
        const short=el("span","snippet");
        const line=result.preview.replaceAll("\n"," ");
        const at=line.toLowerCase().indexOf(result.key.toLowerCase());
        const start=Math.max(0,at-10), end=Math.max(start+30,at+result.key.length+5);
        const snippet=(start?"…":"")+line.slice(start,end)+(line.length>end?"…":"");
        if(result.para)short.append(document.createTextNode("§"+result.para+" "));
        appendMarked(short,snippet,result.key); words.append(short);
      }
      entry.replaceChildren(el("span","num",q||filter!=="all"?p.id:pad(p.num)),words);
      if(!result) {
        if(saved.has(p.id))entry.append(icon("pin","toc-icon star"));
        else if(p.choices)entry.append(icon("fork","toc-icon"));
      }
      frag.append(entry);
    }
    contents.replaceChildren(frag);
    if(center) revealSelection();
    else contents.scrollTop=0;
  }
  function revealSelection() {
    const contents=$("contents"), active=contents.querySelector('[aria-current="true"]');
    if(!active||!contents.clientHeight)return;
    const box=contents.getBoundingClientRect(), line=active.getBoundingClientRect();
    if(line.top<box.top+15||line.bottom>box.bottom-15) {
      contents.scrollTop+=line.top-box.top-(box.height-line.height)*.47;
    }
  }
  let searchTimer;
  function clearSearch() {
    clearTimeout(searchTimer);
    $("search").value="";
    toc(true);
  }
  function highlight(line) {
    const out=el("span");
    const pattern=/\/\/.*$|"(?:[^"\\]|\\.)*"|'(?:\\.|[^'\\])'|\b(?:pub|fn|type|let|if|else|for|in|mut|const|enum|struct|impl|return|while|loop|break|continue|match|as|use|from|move|ref|where|self|mod|dyn|static)\b|\b(?:Self|String|bool|str|usize|char|Vec|u\d+|i\d+|f\d+|Option|Some|None|Ok|Err|Result|Cell|Rc|BTreeSet|Break|Continue|Drop|OnceCell)\b|\b(?:\d[\d_]*(?:\.\d+)?(?:_[a-z]\d+)?|true|false)\b|[\p{L}_][\p{L}\d_]*!?(?=\s*\()/gu;
    let from=0;
    for(const m of line.matchAll(pattern)){
      out.append(document.createTextNode(line.slice(from,m.index)));
      let t=m[0], cls=t.startsWith("//")?"comm":t.startsWith('"')||t.startsWith("'")?"str":
        /^(?:\d|true$|false$)/.test(t)?"lit":/^(?:[A-Z]|[uif]\d+|str$|bool$|usize$|char$)/.test(t)?"ty":
        /^(?:pub|fn|type|let|if|else|for|in|mut|const|enum|struct|impl|return|while|loop|break|continue|match|as|use|from|move|ref|where|self|mod|dyn|static)$/.test(t)?"kw":"fn";
      out.append(el("span",cls,t));
      from=m.index+t.length;
    }
    out.append(document.createTextNode(line.slice(from)));
    return out;
  }
  function renderCode(host,code) {
    const lines=code.trimEnd().split("\n");
    host.replaceChildren(...lines.map(line=>{
      const match=hit?.code && line.includes(hit.key);
      const row=el("span",match?"line matched":"line");
      row.append(highlight(line)); return row;
    }));
  }
  function call(p) {
    return `${p.name}(${p.choices?String(alt?!p.base:p.base):""})`;
  }
  function program() {
    const p=pages[current];
    return `${p.code}\n\nfn main() {\n    println!("{}", ${call(p)});\n}\n`;
  }
  function download() {
    const url=URL.createObjectURL(new Blob([program()],{type:"text/plain;charset=utf-8"}));
    const link=el("a"); link.href=url; link.download="santi_"+pages[current].id.replace(".","_")+".rs";
    document.body.append(link); link.click(); link.remove();
    setTimeout(()=>URL.revokeObjectURL(url),5000);
  }
  async function copy(button) {
    const text=program();
    let ok=false;
    try { await navigator.clipboard.writeText(text); ok=true; }
    catch {
      const box=el("textarea"); box.value=text; box.readOnly=true;
      Object.assign(box.style,{position:"fixed",left:"-100vw",top:"0"});
      ($("pop").open?$("pop"):document.body).append(box);
      try { box.select(); ok=document.execCommand("copy"); } catch {}
      box.remove(); button.focus({preventScroll:true});
    }
    if(!ok){expand(true);return;}
    const textBefore=button.textContent;
    button.disabled=true; button.replaceChildren(icon("check"),"已复制");
    setTimeout(()=>{button.replaceChildren(icon("copy"),textBefore);button.disabled=false;},1600);
  }
  function expand(manual=false) {
    const source=el("section","source"),code=el("div","code");
    renderCode(code,program()); source.append(code);
    const options=el("div","dialog-row");
    options.append(btn("复制程序",e=>copy(e.currentTarget),"btn","copy"),btn("下载 .rs",download,"btn","save"));
    const items=[source,options];
    if(manual) {
      const area=el("textarea"); area.value=program(); area.readOnly=true;
      area.style.cssText="width:100%;height:190px;font:14px/1.65 var(--mono);";
      items.splice(0,1,el("p","secondary","没有剪贴板权限。可在下方选中全文复制。"),area);
      setTimeout(()=>area.select(),0);
    }
    modal(`${pages[current].id}　完整 Rust 程序`,items,"wide");
  }
  function run(feedback=false) {
    const p=pages[current];
    $("call").textContent=call(p);
    $("choices").querySelectorAll("button").forEach((b,k)=>select(b,k===Number(alt)));
    const text=engine?rust("run",current,Number(alt)):alt?p.alt:p.out;
    const output=$("output");
    output.replaceChildren();
    if(alt)output.append(el("small","","推演 · 仅改变本节"));
    appendMarked(output,text,hit?.key);
    $("outLabel").textContent=engine?"运行结果":"预生成结果";
    if(feedback){
      if(!still.matches) output.animate([{opacity:.28,transform:"translateY(3px)"},{opacity:1,transform:"translateY(0)"}],{duration:260,easing:"ease-out"});
      if(engine) {
        $("outLabel").textContent="运行完成";
        clearTimeout(run.timer);
        run.timer=setTimeout(()=>{$("outLabel").textContent="运行结果";},1250);
      }
    }
  }
  function renderPair(p) {
    $("filename").textContent=`${p.book}.rs`;
    renderCode($("code"),p.code);
    $("note").textContent=p.note;
    $("lab").hidden=p.id!=="1.17";
    if(full) {
      const passage=p.text.split("\n")[p.focus-p.first];
      $("excerpt").replaceChildren();
      appendParagraph($("excerpt"),passage,hit?.key);
      $("readAt").title=`到 part${pad(p.part,4)} 第 ${p.focus} 段`;
    }
    $("choices").replaceChildren();
    p.choices?.forEach((choice,n)=>{
      const button=btn(choice,()=>{
        alt=!!n;
        remember(0,true);
        run(true);
      },"choice",n?"fork":null);
      button.title=`${n?"推演":"原线"} · ${p.arg} = ${n?!p.base:p.base}`;
      $("choices").append(button);
    });
    run();
  }
  function viewText(p,paragraph) {
    const article=$("article");
    const lines=p.text.split("\n"), controls=el("div","article-links");
    controls.append(el("span","",`原文　§${p.first}–${p.first+lines.length-1}`),
      btn("跳到选段",()=>goPara(p.focus),"go","pin"));
    article.replaceChildren(controls);
    const sections=document.createDocumentFragment();
    for(const [i,line] of lines.entries()){
      const n=p.first+i;
      const row=el("p","para"+(/^(?:【|第[一二三四五六七八九十]+[章节部]|《时间之外的往事》|[上中下]部|序　章)/.test(line) && line.length<70?" subtitle":""));
      row.id="para-"+n;
      const anchor=btn(n,()=>goPara(n),"anchor");
      anchor.title="定位至段落 "+n; anchor.setAttribute("aria-label","定位至段落 "+n);
      row.append(anchor);
      appendParagraph(row,line,hit?.key);
      sections.append(row);
    }
    article.append(sections);
    if(paragraph)goPara(paragraph,false);
  }
  function goPara(n,record=true){
    const row=$("para-"+n); if(!row) return;
    clearTimeout(readTimer);manualScroll=false;
    $("article").querySelectorAll(".focus").forEach(e=>e.classList.remove("focus"));
    row.classList.add("focus");
    row.scrollIntoView({block:"start"});
    if(record)remember(n,true);
  }
  function story(p){
    const article=$("article");article.replaceChildren();
    const controls=el("div","article-links");
    controls.append(el("span","","本卷改写 · 原线连读"),btn("从本卷开头读",()=>navigate(current-p.num+1,"story"),"go","book"));
    article.append(controls);
    for(let i=current;i<p.vol*36;i++){
      const s=pages[i], part=el("section","story");
      part.dataset.index=i;
      const h=el("h2","",s.title);
      h.prepend(el("span","id",s.id));
      part.append(h,el("p","",engine?rust("run",i,0):s.out),btn(s.choices?"读代码与分支":"读代码",()=>navigate(i),"go","code"));
      article.append(part);
    }
    if(p.vol<3) article.append(btn("接着读《"+pages[p.vol*36].book+"》",()=>navigate(p.vol*36,"story"),"btn","right"));
    else article.append(btn("回到全书开头",()=>navigate(0,"story"),"btn","left"));
  }
  function updateNav() {
    const p=pages[current];
    document.title=`${p.id} ${p.title} · 三体.rs`;
    for(const [key,delta] of [["next",1],["prev",-1]]) {
      const other=pages[current+delta];
      $(key).disabled=!other;
      $(key).querySelector(".neighbor").textContent=other?.title??"";
      $(key).title=other?`${other.id}　${other.title}`:"";
    }
    $("number").textContent=pad(current+1,3);
    $("progress").style.width=((current+1)/pages.length*100)+"%";
    updatePin();
    toc(true);
  }
  function render(paragraph) {
    const p=pages[current];
    document.querySelectorAll("[data-volume]").forEach(b=>select(b,+b.dataset.volume===p.vol));
    document.querySelectorAll("[data-mode]").forEach(b=>select(b,b.dataset.mode===mode));
    $("eyebrow").replaceChildren(el("span","",p.vol===1?`第 ${pad(p.num)} 章`:`第 ${pad(p.num)} 节`),
      el("span","separator","/"),el("b","",p.group));
    $("title").textContent=p.title;
    $("title").classList.toggle("long",p.title.length>9);
    $("plate").querySelector("use").setAttribute("href","#plate"+p.vol);
    $("intro").textContent=p.intro;
    updateNav();
    $("pair").hidden=mode!=="pair";
    $("article").hidden=mode==="pair";
    $("scroll").scrollTop=0;
    related();
    if(mode==="pair") renderPair(p);
    else if(mode==="story") story(p);
    else viewText(p,paragraph);
    if(hit?.code) $("code").querySelector(".matched")?.scrollIntoView({block:"nearest"});
  }
  // Record what is being read, not just the first scene that opened the volume.
  function followScroll() {
    if(mode==="pair" || !manualScroll) return;
    const box=$("scroll"), top=$("tools").getBoundingClientRect().bottom+18;
    const atBottom=box.scrollTop+box.clientHeight>=box.scrollHeight-2;
    if(mode==="story"){
      const parts=Array.from($("article").querySelectorAll(".story"));
      const shown=atBottom?parts.at(-1):parts.find(p=>p.getBoundingClientRect().bottom>top);
      if(!shown || current===+shown.dataset.index) return;
      current=+shown.dataset.index;
      volumeHistory[pages[current].vol-1]=current;
      remember(0,true);
      updateNav();
    } else {
      const parts=Array.from($("article").querySelectorAll(".para"));
      const shown=parts.find(p=>p.getBoundingClientRect().bottom>top);
      if(shown) remember(box.scrollTop>40?Number(shown.id.slice(5)):0,true);
    }
  }
  for(const type of ["wheel","pointerdown","touchstart"]) {
    $("scroll").addEventListener(type,()=>{manualScroll=true;},{passive:true});
  }
  $("scroll").addEventListener("scroll",()=>{
    if(mode==="pair" || !manualScroll) return;
    clearTimeout(readTimer);
    readTimer=setTimeout(followScroll,110);
  },{passive:true});
  window.addEventListener("pagehide",followScroll);
  let cleanup=null;
  function resetModal() {
    if(cleanup) cleanup();
    cleanup=null;
  }
  function modal(title,items,kind="") {
    resetModal();
    const dialog=$("pop");
    $("dialogTitle").textContent=title;
    dialog.className=kind;
    $("dialogBody").replaceChildren(...items);
    if(!dialog.open) dialog.showModal();
    dialog.scrollTop=0;
  }
  function pathDialog() {
    const list=paths.map(([name,about,ids])=>{
      const entry=el("div","path"), links=el("div","dialog-row");
      for(const id of ids) {
        const index=byId(id), p=pages[index];
        const link=btn(p.title,()=>navigate(index));
        link.prepend(el("em","",id));
        links.append(link);
      }
      entry.append(el("strong","",name),el("p","secondary",about),links);
      return entry;
    });
    modal("跨卷阅读线索",list);
  }
  function info() {
    const top=el("p","","《三体.rs》选取刘慈欣《三体》三部曲中的 108 个场景，每一节都是可以单独编译的中文 Rust 程序。卷一按原作的 36 章排列，卷二与卷三各自编成 36 节。含全书剧透。");
    const about=el("p","",full?"这是本地对照版。原著来自导入的 EPUB，保留段落与脚注。文中的 § 数字是该 EPUB 内容文件内的段落号。":"这是公开版，收录改写、源码和阅读线索。用项目中的导入工具和匹配的 EPUB，可以在本地构建原文对照版。");
    const wasm=engine?"「运行」会调用内嵌的 Rust WebAssembly。复制或下载得到的是带 main 的完整程序，可在本机用 rustc --edition=2024 编译。":"当前浏览器未能运行内嵌的 WebAssembly，显示的是构建读本时保存的 Rust 结果。仍可复制或下载程序。";
    const items=[top,about,el("h3","","阅读和运行"),el("p","","改写保留了人物的选择，也加入想象的细节、对白和算例。带分支图标的 43 节可以选择另一种结果。推演只影响眼前这一节。"),el("p","",wasm)];
    if(full){
      const links=el("div","dialog-row");
      for(const [i,name] of ["获奖感言","第一卷后记","纪年对照表"].entries()){
        links.append(btn(name,()=>{
          const text=book.extras[i].split("\n");
          const heading=text.shift();
          modal(heading,[el("p","supplement",text.join(i===2?"\n":"\n\n")),btn("返回附录",info,"btn","left")]);
        }));
      }
      items.push(el("h3","","原书附录"),links);
    }
    const ks=el("p","secondary");
    for(const [key,hint] of [["← →","翻节"],["/","检索全书"],["B","收藏"],["Ctrl Enter","运行"],["Esc","关闭"]]){
      ks.append(el("kbd","",key),hint+"　");
    }
    const keys=el("div","dialog-row");
    for(const term of ["1.24","rust:drop",full?"text:蓝色空间":"五公斤"]) {
      keys.append(btn(term,()=>{
        $("pop").close(); showMenu(); filter="all"; $("search").value=term; toc(); $("search").focus();
      }));
    }
    const modeNote=el("p","secondary","本页不联网。上次阅读位置、字号和收藏仅保存在当前浏览器允许的本地存储中。换文件或换浏览器可能无法保留。");
    items.push(el("h3","","快捷键和检索示例"),ks,keys,el("h3","","阅读记录"),modeNote);
    modal("关于这份读本",items);
  }
  function orbitDialog() {
    if(!engine) {
      modal("三体轨道实验",[el("p","","此浏览器无法运行内嵌的 WebAssembly。请在支持 WebAssembly 的浏览器打开文件，或用命令行运行 santi orbit 0。")]);
      return;
    }
    const panel=el("div","orbit-screen");
    const canvas=el("canvas");
    canvas.setAttribute("role","img");
    canvas.setAttribute("aria-label","三个等质量天体的平面轨道");
    const controls=el("div","orbit-controls"), status=el("span","number");
    const time=el("input"); time.type="range"; time.min="0";time.max="1080";time.value="0";
    time.setAttribute("aria-label","模拟时刻");
    const settings=el("div","orbit-settings");
    const selectOffset=el("select");
    for(const [n,text] of [[0,"0"],[1,"+0.001"],[50,"+0.050"]]){
      const opt=el("option","",text);opt.value=n;selectOffset.append(opt);
    }
    const label=el("label","","横向偏移"); label.append(selectOffset);
    const overlay=el("input"); overlay.type="checkbox"; overlay.checked=true;
    const compare=el("label","","对照初始轨道");compare.prepend(overlay);
    const drift=el("small");
    settings.append(label,compare,drift);
    const traces=new Map();
    const getTrace=offset=>{
      if(!traces.has(offset)) traces.set(offset,JSON.parse(rust("orbit",offset)));
      return traces.get(offset);
    };
    const base=getTrace(0);
    const sceneOffset=pages[current].id==="1.17" && alt?1:0;
    selectOffset.value=sceneOffset;
    let trace=getTrace(sceneOffset), frame=0, playing=!still.matches;
    let request=0, previous=0;
    const colors=["#f57753","#f3ce79","#94d2c8"];
    const ctx=canvas.getContext("2d");
    function draw() {
      const width=canvas.clientWidth;
      if(!width) return;
      const h=width*.5, dpr=Math.min(window.devicePixelRatio||1,3);
      canvas.width=Math.round(width*dpr);canvas.height=Math.round(h*dpr);
      ctx.scale(dpr,dpr);
      const scale=width*.359;
      const point=(row,i)=>[width/2+row[i*2]*scale,h/2-row[i*2+1]*scale];
      ctx.strokeStyle="#9cb5ad22";ctx.lineWidth=1;
      ctx.beginPath();
      for(let k=-5;k<=5;k++){
        ctx.moveTo(width/2+scale*k/4,0);ctx.lineTo(width/2+scale*k/4,h);
        ctx.moveTo(0,h/2+scale*k/4);ctx.lineTo(width,h/2+scale*k/4);
      }
      ctx.stroke();
      const end=Math.floor(frame);
      if(overlay.checked){
        ctx.strokeStyle="#c2d2c780";ctx.setLineDash([3,5]);ctx.beginPath();
        for(let i=0;i<=360;i++){const [x,y]=point(base.frames[i],0);ctx.lineTo(x,y);}
        ctx.stroke();ctx.setLineDash([]);
      }
      for(let j=0;j<3;j++){
        const start=Math.max(0,end-190);
        ctx.strokeStyle=colors[j]; ctx.lineCap="round"; ctx.lineWidth=1.7;
        for(let k=start;k<end;k++){
          ctx.globalAlpha=(1-(end-k)/191)**1.4;
          ctx.beginPath();ctx.moveTo(...point(trace.frames[k],j));
          ctx.lineTo(...point(trace.frames[k+1],j));ctx.stroke();
        }
        const [x,y]=point(trace.frames[end],j), radius=clamp(width/92,4.4,8.5);
        ctx.fillStyle=colors[j];ctx.globalAlpha=.14;
        ctx.beginPath();ctx.arc(x,y,radius*2.3,0,2*Math.PI);ctx.fill();
        ctx.globalAlpha=1;ctx.beginPath();ctx.arc(x,y,radius,0,2*Math.PI);ctx.fill();
        ctx.font="12px monospace";ctx.fillText("ABC"[j],x+radius+5,y-4);
      }
      time.value=end;
      status.textContent=(end/360).toFixed(2)+" T";
      drift.textContent="最大相对能量误差 "+trace.drift.toExponential(2);
    }
    function tick(now) {
      if(!playing) return;
      if(previous) frame=Math.min(1080,frame+Math.min(now-previous,100)*.042);
      previous=now; draw();
      if(frame>=1080) setPlay(false);
      else request=requestAnimationFrame(tick);
    }
    function setPlay(on) {
      playing=on;previous=0;cancelAnimationFrame(request);
      play.replaceChildren(icon(playing?"stop":"run"));
      play.title=playing?"暂停":"播放";play.setAttribute("aria-label",play.title);
      if(on){if(frame>=1080)frame=0;request=requestAnimationFrame(tick);}
    }
    const play=btn("",()=>setPlay(!playing),"icon");
    const reset=btn("归零",()=>{frame=0;previous=0;draw();},"");
    time.addEventListener("input",()=>{setPlay(false);frame=+time.value;draw();});
    selectOffset.addEventListener("change",()=>{trace=getTrace(+selectOffset.value);draw();});
    overlay.addEventListener("change",draw);
    controls.append(play,time,status,reset);panel.append(canvas,controls);
    const comment=el("p","secondary","三颗星的质量相同。保持初速度不变，移动中间那一颗，再把参考系移回质心。虚线是未扰动的八字轨道。拖动时间条，切换偏移量，可在同一时刻比较。");
    const details=el("p","secondary","T 表示八字轨道的一个近似周期。Rust 用速度 Verlet 法求出三个周期的轨迹。这是平面牛顿引力实验，与第 17 章的一维例题不同。短时间的偏离不能单独证明混沌。");
    const link=btn("读《三体问题》",()=>navigate(byId("1.17")),"go","book");
    modal("三体轨道实验",[panel,settings,comment,details,link],"orbit");
    const observer=new ResizeObserver(draw);observer.observe(canvas);
    draw(); setPlay(playing);
    cleanup=()=>{observer.disconnect();cancelAnimationFrame(request);playing=false;};
  }

  $("pop").addEventListener("close",()=>{if(!$("pop").open)resetModal();});
  $("pop").addEventListener("click",e=>{
    if(e.target!==$("pop"))return;
    const bounds=$("pop").getBoundingClientRect();
    if(e.clientX<bounds.left || e.clientX>bounds.right || e.clientY<bounds.top || e.clientY>bounds.bottom)$("pop").close();
  });
  $("close").onclick=()=>$("pop").close();
  $("brand").onclick=()=>{filter="all";clearSearch();navigate(0);};
  $("menu").onclick=()=>sidebar(!document.body.classList.contains("sidebar-open"));
  $("panel").onclick=()=>collapse(!document.body.classList.contains("collapsed"));
  $("screen").onclick=()=>sidebar(false);
  narrow.addEventListener("change",()=>sidebar(false));
  $("theme").onclick=()=>{
    const value=!document.documentElement.hasAttribute("data-dark");
    setDark(value);save("dark",value);
  };
  $("larger").onclick=()=>resize(1);
  $("smaller").onclick=()=>resize(-1);
  $("info").onclick=$("extras").onclick=()=>{sidebar(false);info();};
  $("openPaths").onclick=()=>{sidebar(false);pathDialog();};
  $("openOrbit").onclick=$("lab").onclick=()=>{sidebar(false);orbitDialog();};
  $("savePage").onclick=markPage;
  $("copy").onclick=e=>copy(e.currentTarget);
  $("expand").onclick=()=>expand();
  $("download").onclick=download;
  $("run").onclick=()=>run(true);
  $("prev").onclick=()=>goPage(-1);
  $("next").onclick=()=>goPage(1);
  $("readAt").onclick=()=>navigate(current,"original",false,pages[current].focus);
  $("search").addEventListener("input",()=>{
    clearTimeout(searchTimer);
    searchTimer=setTimeout(()=>toc(),65);
  });
  $("clearSearch").onclick=()=>{clearSearch();$("search").focus();};
  $("search").addEventListener("keydown",e=>{
    if(e.isComposing)return;
    if(e.key==="Enter"){
      e.preventDefault();clearTimeout(searchTimer);toc();
      const first=$("contents").querySelector("button");
      if(first){$("search").blur();first.click();}
    } else if(e.key==="Escape"){
      e.preventDefault();e.stopPropagation();clearSearch();$("search").blur();
    }
  });
  document.querySelectorAll("[data-volume]").forEach(button=>button.onclick=()=>{
    filter="all"; $("search").value=""; navigate(volumeHistory[+button.dataset.volume-1],mode);
  });
  document.querySelectorAll("[data-filter]").forEach(button=>button.onclick=()=>{
    filter=button.dataset.filter;toc();
  });
  document.querySelectorAll("[data-mode]").forEach(button=>button.onclick=()=>{
    const next=button.dataset.mode;
    if(mode!==next)navigate(current,next);
    else $("scroll").scrollTop=0;
  });
  document.addEventListener("keydown",e=>{
    if(e.defaultPrevented || e.isComposing || $("pop").open || e.altKey) return;
    if(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)return;
    if(e.ctrlKey || e.metaKey){
      if(e.key==="Enter" && mode==="pair" && engine){e.preventDefault();run(true);}
      return;
    }
    if(["PageDown","PageUp","End","Home","ArrowDown","ArrowUp"," "].includes(e.key)){
      if(e.key===" " && e.target instanceof HTMLButtonElement)return;
      if($("sidebar").contains(e.target) && narrow.matches)return;
      e.preventDefault();manualScroll=true;
      const box=$("scroll");
      if(e.key==="Home" || e.key==="End")box.scrollTop=e.key==="Home"?0:box.scrollHeight;
      else box.scrollBy(0, (["PageUp","ArrowUp"].includes(e.key)?-1:1)*
          (e.key.startsWith("Arrow")?48:Math.max(80,box.clientHeight-100)));
      return;
    }
    if(e.key==="ArrowLeft"){e.preventDefault();goPage(-1);}
    if(e.key==="ArrowRight"){e.preventDefault();goPage(1);}
    if(e.key==="/"){e.preventDefault();showMenu();$("search").focus();$("search").select();}
    if(e.key==="Escape"){sidebar(false);clearSearch();}
    if(e.key==="b"||e.key==="B")markPage();
    if(e.key==="?")info();
  });
  window.addEventListener("popstate",()=>{
    const [i,view,other,n]=parseRoute(location.hash);
    navigate(i,view,other,n,null,true);
  });
  setDark(get("dark",false));
  resize(0);collapse(get("collapsed",false));sidebar(false);
  initialize();
  const [i,view,other,n]=parseRoute(location.hash||get("place","#1.01"));
  navigate(i,view,other,n,null,true);
})();
