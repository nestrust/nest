#!/usr/bin/env python3
"""Disposable offline compatibility workspace from current source. Not a full
Cargo build: test-only polling and unavailable dependency boundaries. Logs all
replacements/omissions. Production source is never replaced.
Usage: python tools/upstream-audit/test-all-native-subset.py /tmp/new-work-dir
Then run cargo test/clippy --offline in that directory.
"""
import sys, re, shutil, hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
dest=Path(sys.argv[1]).resolve()
dest.mkdir(parents=True,exist_ok=False)
shutil.copy2(ROOT/'Cargo.toml',dest/'Cargo.toml')
shutil.copytree(ROOT/'packages',dest/'packages',ignore=shutil.ignore_patterns('target'))
c=dest/'packages/core'
def edit(rel,fn):
    p=c/rel; old=p.read_text(); new=fn(old); assert old!=new,rel; p.write_text(new); print('TEMP MODIFIED',rel,flush=True)
def strip(s,a,b):
    i=s.index(a); j=s.index(b,i); return s[:i]+s[j:]
def skip(rel,name):
    def omit(s):
        out,n=re.subn(r'^#\[test\]\nfn '+re.escape(name)+r'\([^\n]*\)\s*\{.*?^\}', '',s,flags=re.S|re.M); assert n==1; return out
    edit(rel,omit); print('NOT RUN',name,flush=True)
edit('Cargo.toml',lambda s:s[:s.index('# Pinned stable')])
edit('index.rs',lambda s:s+'\nmod offline_support;\n')
(c/'offline_support.rs').write_text(r'''
use std::{future::{Future,poll_fn},pin::Pin,task::{Poll,Waker},sync::Mutex as StdMutex};
pub async fn join_all<F: Future>(items:impl IntoIterator<Item=F>)->Vec<F::Output> {
    let mut futures:Vec<_>=items.into_iter().map(|f|(Some(Box::pin(f)),None)).collect();
    poll_fn(|cx|{let mut complete=true;for (f,v) in &mut futures {if let Some(task)=f {match task.as_mut().poll(cx){Poll::Ready(x)=>{*v=Some(x);*f=None;},Poll::Pending=>complete=false}}}if complete {Poll::Ready(futures.iter_mut().map(|(_,v)|v.take().unwrap()).collect())}else{Poll::Pending}}).await
}
pub struct FuturesUnordered<F:Future>{items:Vec<Pin<Box<F>>>}
impl<F:Future> FuturesUnordered<F>{
    pub fn new()->Self{Self{items:Vec::new()}}
    pub fn push(&mut self,f:F){self.items.push(Box::pin(f));}
    pub async fn next(&mut self)->Option<F::Output>{poll_fn(|cx|{if self.items.is_empty(){return Poll::Ready(None);}for i in 0..self.items.len(){if let Poll::Ready(result)=self.items[i].as_mut().poll(cx){drop(self.items.swap_remove(i));return Poll::Ready(Some(result));}}Poll::Pending}).await}
}
#[derive(Default)]
pub struct Mutex<T>{state:StdMutex<(bool,Vec<Waker>)>,_marker:std::marker::PhantomData<T>}
pub struct Guard<'a,T>{gate:&'a Mutex<T>}
impl Mutex<()>{pub fn new(_:())->Self{Self::default()} pub async fn lock(&self)->Guard<'_,()>{poll_fn(|cx|{let mut s=self.state.lock().unwrap();if !s.0{s.0=true;return Poll::Ready(Guard{gate:self});}
if !s.1.iter().any(|w|w.will_wake(cx.waker())){s.1.push(cx.waker().clone());}Poll::Pending}).await}}
impl<T> Drop for Guard<'_,T>{fn drop(&mut self){let waiters={let mut s=self.gate.state.lock().unwrap();s.0=false;std::mem::take(&mut s.1)};for w in waiters{w.wake();}}}
''')
for f in ['injector/injector.rs','injector/abstract-instance-resolver.rs']:edit(f,lambda s:s.replace('use futures_util::future::join_all;','use crate::offline_support::join_all;'))
for f in ['router/router-execution-context.rs','helpers/external-context-creator.rs']:edit(f,lambda s:s.replace('use futures_util::stream::{FuturesUnordered, StreamExt};','use crate::offline_support::FuturesUnordered;'))
for f in ['injector/container.rs','nest-application.rs','injector/lazy-module-loader/lazy-module-loader.rs']:edit(f,lambda s:s.replace('tokio::sync::Mutex','crate::offline_support::Mutex'))
edit('injector/lazy-module-loader/lazy-module-loader.rs',lambda s:strip(s,'        if tokio::runtime::Handle::try_current().is_ok()','        let completion'))
edit('injector/instance-loader.rs',lambda s:strip(strip(s,'        if tokio::runtime::Handle::try_current().is_ok()','        self.createInstancesOnThreads(modules).await'),'    async fn createInstancesOnRuntime(','    fn createInstancesOfProviders('))
edit('nest-application-context.rs',lambda s:strip(s,'        #[cfg(unix)]\n        let name = {','    async fn shutdown(').replace('pub(crate) async fn listenToShutdownSignals() -> Result<String, String> {\n    async fn shutdown(', 'pub(crate) async fn listenToShutdownSignals() -> Result<String, String> {\n        Err("OS signal transport unavailable in offline compatibility test".into())\n    }\n    async fn shutdown('))
edit('nest-application.rs',lambda s:strip(s,'        if tokio::runtime::Handle::try_current().is_err()','        self.server.listen').replace('    pub(crate) fn forTransport','    #[allow(dead_code)]\n    pub(crate) fn forTransport'))
edit('adapters/hyper-http-adapter.rs',lambda s:s.replace('    pub(crate) fn take(', '    #[allow(dead_code)]\n    pub(crate) fn take('))
edit('adapters/http-server.rs',lambda s:'use std::{net::SocketAddr,time::Duration};\nuse crate::NestApplication;\n'+s[s.index('#[derive(Clone, Debug)]\npub struct HttpServerOptions'):s.index('impl HttpServerOptions {')]+'''
#[derive(Default)]
pub(crate) struct ServerControl{_private:()}
impl ServerControl{
    pub(crate) async fn listen(&self,_:&NestApplication,_:&str,_:u16,_:HttpServerOptions)->Result<SocketAddr,String>{Err("HTTP transport unavailable in offline compatibility test".into())}
    pub(crate) async fn address(&self)->Option<SocketAddr>{None}
    pub(crate) async fn stop(&self)->Result<(),String>{Ok(())}
}
''')
edit('helpers/json-value.rs',lambda s:'pub struct Json<T>(pub T);\nuse crate::injector::instance_wrapper::Instance;\nuse std::sync::Arc;\n'+s[s.index('/// Generated code moves'):])
edit('helpers/cookies/cookie-signer.rs',lambda s:s[s.index('pub const SIGNED_COOKIE_PREFIX'):s.index('#[derive(Clone)]\npub struct CookieSigner')]+'''#[derive(Clone)]
pub struct CookieSigner{_private:()}
impl CookieSigner{
    pub fn new(_:impl Into<CookieSecrets>)->Result<Self,String>{Err("cookie cryptography unavailable in offline compatibility test".into())}
    pub fn sign(&self,_:&str)->Result<String,String>{Err("cookie cryptography unavailable in offline compatibility test".into())}
    pub fn unsign(&self,_:&str)->Result<Option<String>,String>{Err("cookie cryptography unavailable in offline compatibility test".into())}
}
''')
for f in ['resolution.rs','instance_loader.rs','lazy_module_loader.rs']:
    def omit(s):
        names=re.findall(r'#\[tokio::test[^\n]*\]\nasync fn (\w+)',s); assert names
        for name in names:print('NOT RUN Tokio',name,flush=True)
        return re.sub(r'^#\[tokio::test[^\n]*\]\nasync fn \w+.*?^\}', '',s,flags=re.S|re.M)
    edit('unit_tests/injector/'+f,omit)
edit('unit_tests/helpers/cookies/mod.rs',lambda s:s.replace('mod cookie_signer;',''))
print('NOT RUN cookie_signer.rs (all crypto vectors)',flush=True)
skip('unit_tests/helpers/cookies/request_cookies.rs','verifies_only_raw_header_first_occurrence_even_with_middleware')
skip('tests/macros_integration.rs','signed_cookie_factory_options_and_response_adapter_are_application_local')
for f in ['tests/http_network.rs','examples/http-server.rs']:
    (c/f).unlink();print('NOT RUN',f,flush=True)
original={str(p.relative_to(ROOT/'packages')):hashlib.sha256(p.read_bytes()).hexdigest() for p in (ROOT/'packages').rglob('*.rs')}
copy={str(p.relative_to(dest/'packages')):hashlib.sha256(p.read_bytes()).hexdigest() for p in (dest/'packages').rglob('*.rs')}
print(f'Rust files: {sum(copy.get(k)==v for k,v in original.items())}/{len(original)} byte-identical to delivered production/test source before harness execution.',flush=True)
