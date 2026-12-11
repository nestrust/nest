const ts=require("typescript"), fs=require("fs"), path=require("path");
const root=process.argv[2];
const callableKinds = new Set(['function', 'function_value', 'method', 'method_signature', 'constructor', 'getter', 'setter']);
function walk(dir){return fs.readdirSync(dir,{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(path.join(dir,e.name)):[path.join(dir,e.name)]);}
function nestedInCallable(node) {
  for (let parent = node.parent; parent && !ts.isSourceFile(parent); parent = parent.parent) {
    if (ts.isFunctionLike(parent)) return true;
  }
  return false;
}
const out=[];
for(const file of walk(root).filter(p=>p.endsWith(".ts")).sort()){
 const rel=path.relative(root,file).split(path.sep).join("/");
 const sf=ts.createSourceFile(rel,fs.readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);
 const source=!rel.startsWith("test/")&&!rel.endsWith(".spec.ts");
 if(!source) continue;
 const name=n=>n?.name?.getText(sf)||"";
 const callableScopes = new Map();
 let nextCallable = 0;
 function callableIdentity(node, kind, symbol, isStatic) {
   if (!callableKinds.has(kind)) return null;
   // Overloads share a lexical owner. Function-valued declarations are
   // individual definitions, even when their display names are the same.
   const scope = kind === 'function_value' ? node : node.parent;
   if (!callableScopes.has(scope)) callableScopes.set(scope, new Map());
   const siblings = callableScopes.get(scope);
   const key = JSON.stringify([kind, symbol, isStatic]);
   if (!siblings.has(key)) siblings.set(key, ++nextCallable);
   return siblings.get(key);
 }
 function add(n,kind,owner,symbol){
   const {line}=sf.getLineAndCharacterOfPosition(n.getStart(sf));
   const mods=ts.canHaveModifiers(n)?(ts.getModifiers(n)||[]):[];
   const access=mods.some(m=>m.kind===ts.SyntaxKind.PrivateKeyword)?"private":mods.some(m=>m.kind===ts.SyntaxKind.ProtectedKeyword)?"protected":mods.some(m=>m.kind===ts.SyntaxKind.PublicKeyword)?"public":"implicit";
   const body = kind === "function_value" ? n.initializer.body : n.body;
   const isStatic = mods.some(mod => mod.kind === ts.SyntaxKind.StaticKeyword);
   out.push({
     file: rel, line: line + 1, kind, owner, name: symbol, access,
     has_body: Boolean(body), nested_in_callable: nestedInCallable(n),
     is_static: isStatic, callable_id: callableIdentity(n, kind, symbol, isStatic),
   });
 }
 function visit(n,owner=""){
   if(ts.isClassDeclaration(n)||ts.isInterfaceDeclaration(n)||ts.isClassExpression(n)){
      const cls=name(n)||owner||"<anonymous>";
      add(n,ts.isInterfaceDeclaration(n)?"interface":"class",owner,cls);
      n.members.forEach(m=>visit(m,cls));return;
   }
   if(ts.isConstructorDeclaration(n)){add(n,"constructor",owner,"constructor");}
   else if(ts.isMethodDeclaration(n)||ts.isMethodSignature(n)){add(n,ts.isMethodSignature(n)?"method_signature":"method",owner,name(n));}
   else if(ts.isGetAccessorDeclaration(n)){add(n,"getter",owner,name(n));}
   else if(ts.isSetAccessorDeclaration(n)){add(n,"setter",owner,name(n));}
   else if(ts.isFunctionDeclaration(n)&&n.name){add(n,"function",owner,name(n));}
   else if((ts.isVariableDeclaration(n)||ts.isPropertyDeclaration(n))&&n.initializer&&(ts.isArrowFunction(n.initializer)||ts.isFunctionExpression(n.initializer))){add(n,"function_value",owner,name(n));}
   else if(ts.isTypeAliasDeclaration(n)){add(n,"type_alias",owner,name(n));}
   else if(ts.isEnumDeclaration(n)){add(n,"enum",owner,name(n));}
   ts.forEachChild(n,c=>visit(c,owner));
 }
 visit(sf);
}
process.stdout.write(JSON.stringify(out));
