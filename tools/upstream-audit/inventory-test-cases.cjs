/* Static inventory, not a Vitest execution. Usage: node inventory-test-cases.cjs <NestJS-root>
 * Requires TypeScript installed (NODE_PATH can point to a global npm install).
 * Expands literal tables and statically sized registration loops. Dynamic
 * registrations are retained and flagged, not assigned a made-up count.
 */
const ts = require('typescript'), fs = require('fs'), path = require('path');
const root = path.resolve(process.argv[2]);
const base = path.join(root, 'packages/core');
function walk(dir) {
  return fs.readdirSync(dir, {withFileTypes: true}).flatMap(e => e.isDirectory() ? walk(path.join(dir,e.name)) : [path.join(dir,e.name)]);
}
function unwrap(n) {
  while (n && (ts.isParenthesizedExpression(n) || ts.isAsExpression(n) || ts.isTypeAssertionExpression(n) || ts.isSatisfiesExpression(n))) n=n.expression;
  return n;
}
const out=[];
for (const file of walk(base).filter(p=>p.endsWith('.spec.ts')).sort()) {
  const rel=path.relative(root,file).split(path.sep).join('/');
  const sf=ts.createSourceFile(rel,fs.readFileSync(file,'utf8'),ts.ScriptTarget.Latest,true);
  function locate(n) {return sf.getLineAndCharacterOfPosition(n.getStart(sf)).line+1;}
  function short(n) {return n ? n.getText(sf).replace(/\s+/g,' ').trim() : '';}
  function title(n) {return n && ts.isStringLiteralLike(n) ? n.text : short(n);}
  function findArray(n, anchor, seen=new Set()) {
    n=unwrap(n); if(!n) return null;
    if(ts.isArrayLiteralExpression(n)) {
      const values=[];
      for(const e of n.elements) {
        if(ts.isSpreadElement(e)) {const a=findArray(e.expression,anchor,seen); if(!a) return null; values.push(...a);}
        else values.push(short(e));
      }
      return values;
    }
    // A map over a statically-sized literal preserves row cardinality; retain
    // the input + callback text rather than pretending to evaluate TypeScript.
    if(ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && n.expression.name.text==='map') {
      const a=findArray(n.expression.expression,anchor,seen);
      if(a) return a.map(v=>`map input ${v}; callback: ${short(n.arguments[0])}`);
    }
    // This exact upstream loop uses the numeric members of RequestMethod except
    // POST. Resolve from the same pinned snapshot, not a hard-coded count.
    if(rel==='packages/core/test/router/router-response-controller.spec.ts' && short(n)==='methods .filter(method => method !== RequestMethod.POST)' && sf.text.includes('const methods = (Object.values(RequestMethod) as unknown[]).filter(')) {
      const efile=path.join(root,'packages/common/enums/request-method.enum.ts');
      const es=ts.createSourceFile(efile,fs.readFileSync(efile,'utf8'),ts.ScriptTarget.Latest,true);
      const en=es.statements.find(x=>ts.isEnumDeclaration(x)&&x.name.text==='RequestMethod');
      if(en && en.members.every(m=>!m.initializer||ts.isNumericLiteral(m.initializer))) return en.members.map(m=>m.name.getText(es)).filter(x=>x!=='POST').map(x=>`RequestMethod.${x}`);
    }
    if(ts.isIdentifier(n) && !seen.has(n.text)) {
      seen.add(n.text);
      // Only resolve preceding const declarations visible in the lexical ancestry.
      for(let scope=anchor;scope;scope=scope.parent) {
        if(!ts.isBlock(scope) && !ts.isSourceFile(scope)) continue;
        for(const stmt of [...scope.statements].reverse()) {
          if(stmt.pos>=anchor.pos || !ts.isVariableStatement(stmt) || !(stmt.declarationList.flags&ts.NodeFlags.Const)) continue;
          for(const d of stmt.declarationList.declarations) if(ts.isIdentifier(d.name)&&d.name.text===n.text) return findArray(d.initializer,d,seen);
        }
      }
    }
    return null;
  }
  function call(n) {
    if(!ts.isCallExpression(n)) return null;
    let target=n.expression, table;
    if(ts.isCallExpression(target)&&ts.isPropertyAccessExpression(target.expression)&&target.expression.name.text==='each') {table=target.arguments[0];target=target.expression.expression;}
    let mode='normal';
    if(ts.isPropertyAccessExpression(target)) {mode=target.name.text;target=target.expression;}
    if(!ts.isIdentifier(target)||!['describe','it','test','specify'].includes(target.text)) return null;
    // The inner it.each(array) is not a declaration; only its outer call is.
    if(mode==='each') return null;
    return {kind:target.text,mode,table,name:title(n.arguments[0])};
  }
  function visit(n,suites=[],registrations=[]) {
    if(ts.isForOfStatement(n)) {
      visit(n.statement,suites,[...registrations,{type:'for_of',values:findArray(n.expression,n),expression:short(n.expression)}]);
      return;
    }
    if(ts.isForStatement(n)||ts.isWhileStatement(n)||ts.isDoStatement(n)||ts.isForInStatement(n)) {
      visit(n.statement,suites,[...registrations,{type:'loop',values:null,expression:short(n).slice(0,160)}]);return;
    }
    if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&['forEach','map'].includes(n.expression.name.text)) {
      const receiver=n.expression.expression;
      const loop={type:n.expression.name.text,values:findArray(receiver,n),expression:short(receiver)};
      for(const a of n.arguments) visit(a,suites,[...registrations,loop]);
      ts.forEachChild(receiver,c=>visit(c,suites,registrations));return;
    }
    const c=call(n);
    if(c) {
      const factors=[...registrations];
      if(c.table) factors.push({type:'each',values:findArray(c.table,n),expression:short(c.table)});
      if(c.kind==='describe') {for(const a of n.arguments.slice(1)) visit(a,[...suites,c.name],factors);return;}
      const line=locate(n), start=n.getStart(sf), column=sf.getLineAndCharacterOfPosition(start).character+1;
      const unknown=factors.filter(f=>!f.values), known=factors.filter(f=>f.values);
      let variants=[[]];
      for(const factor of known) variants=variants.flatMap(v=>factor.values.map((value,i)=>[...v,{type:factor.type,index:i+1,value}]));
      for(let i=0;i<variants.length;i++) {
        const id=`${rel}:${line}:${column}${variants.length>1?'#'+(i+1):''}${unknown.length?'~dynamic':''}`;
        out.push({id,upstream_path:rel,line,column,suite:suites.join(' > '),title:c.name,mode:c.mode,variant:variants[i],registration:unknown.length?'dynamic_count_unresolved':(factors.length?'static_parameterized':'static_single'),unresolved:unknown.map(f=>({type:f.type,expression:f.expression}))});
      }
      return; // do not count assertions/loops inside a test callback as tests
    }
    ts.forEachChild(n,x=>visit(x,suites,registrations));
  }
  visit(sf);
}
process.stdout.write(JSON.stringify(out,null,2)+'\n');
