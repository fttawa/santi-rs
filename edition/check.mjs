// Dependency-free release check. Reads the actual bytes carried in the HTML.
// Usage: node edition/check.mjs [dist/santi.html] [path/to/cli]
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {execFileSync} from "node:child_process";
import {basename} from "node:path";
import vm from "node:vm";

const [, , file="dist/santi.html", cli] = process.argv;
const html = readFileSync(file, "utf8");
const scripts = [...html.matchAll(/<script([^>]*)>([\s\S]*?)<\/script>/g)];
assert.equal(scripts.length, 3);
const {pages,notes,extras} = JSON.parse(scripts[0][2]);
const bytes = Buffer.from(scripts[1][2], "base64");
assert.doesNotMatch(bytes.toString("latin1"), /[A-Za-z]:[\\/][\w\-./\\]+reader\.rs|\/(?:Users|home)\/.*?reader\.rs/);
const mod = new WebAssembly.Module(bytes);
assert.deepEqual(WebAssembly.Module.imports(mod), []);
new vm.Script(scripts[2][2], {filename:file});
const engine = new WebAssembly.Instance(mod).exports;
function decode(value) {
  return new TextDecoder("utf-8", {fatal:true}).decode(
    new Uint8Array(engine.memory.buffer, Number(value & 0xffffffffn), Number(value >> 32n))
  );
}
function command(...args) {
  return execFileSync(cli, args, {encoding:"utf8",maxBuffer:8<<20}).replaceAll("\r\n","\n");
}
const privateEdition = basename(file) === "三体.html";
assert.equal(pages.length, 108);
assert.equal(notes.length, privateEdition?3:0);
assert.equal(extras.length, privateEdition?3:0);
let runs=0, paragraphs=0;
for(const [i,p] of pages.entries()) {
  const vol=Math.floor(i/36)+1, n=i%36+1;
  assert.equal(p.id,`${vol}.${String(n).padStart(2,"0")}`);
  assert.equal("text" in p,privateEdition);
  assert.match(p.code,/^pub fn /);
  assert.equal(p.code.split("(")[0],"pub fn "+p.name);
  if(privateEdition){
    const lines=p.text.split("\n");
    assert.ok(lines[p.focus-p.first],p.id);
    paragraphs+=lines.length;
    if(cli) {
      const printed=command("text",p.id).trimEnd().split("\n").slice(2);
      assert.deepEqual(printed,lines.map((t,j)=>`§${j+p.first}  ${t}`));
    }
  }
  for (let a=0; a<(p.choices?2:1); a++) {
    const result=decode(engine.run(i,a));
    assert.equal(result,a?p.alt:p.out,`${p.id}, branch ${a}`);
    assert.ok(result.length>0);
    if(cli) {
      const arg=p.choices ? String(a?!p.base:p.base) : "";
      const choice=a?["--alt"]:[];
      const src=`${p.code}\n\nfn main() {\n    println!("{}", ${p.name}(${arg}));\n}\n`;
      assert.equal(command("code",p.id,...choice),src);
      assert.ok(command("run",p.id,...choice).endsWith(result+"\n"));
    }
    runs++;
  }
}
assert.equal(runs,151);
assert.equal(paragraphs,privateEdition?11889:0);
assert.equal(decode(engine.run(108,0)),"");
for(const offset of [0,1,50]) {
  const {frames,drift}=JSON.parse(decode(engine.orbit(offset)));
  assert.ok(drift<1e-4 && drift>=0);
  assert.equal(frames.length,1081);
  for(const row of frames) {
    assert.equal(row.length,6);
    for(const n of row)assert.ok(Number.isFinite(n));
    for(const d of [0,1])assert.ok(Math.abs(row[d]+row[d+2]+row[d+4])<2e-7);
  }
}
console.log(`${file}  ·  ${runs} executions  ·  ${paragraphs} paragraphs  ·  3 orbits  ·  OK`);
