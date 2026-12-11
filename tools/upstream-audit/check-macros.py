#!/usr/bin/env python3
"""Compile actual invalid Rust programs against the workspace; verify diagnostics."""
import os, pathlib, subprocess, tempfile, json, sys
root=pathlib.Path(__file__).resolve().parents[2]
CASES=[
    ('invalid_scope', '#[derive(Default)] #[injectable(scope=OTHER)] struct S;', 'scope must be DEFAULT, REQUEST or TRANSIENT'),
    ('duplicate_verbs', '#[derive(Default)] struct C; #[controller] impl C { #[get] #[post] fn h(&self) {} }', 'exactly one HTTP method attribute per route'),
    ('missing_param_decorator', '#[derive(Default)] struct C; #[controller] impl C { #[get] fn h(&self, x:String) {} }', 'needs exactly one route parameter attribute'),
    ('bad_injection_type', 'struct S; #[injectable] impl S { #[inject] fn new(x:String)->Self { Self } }', 'constructor dependencies must be Arc<T>, Option<Arc<T>>, ForwardRef<T> or Option<ForwardRef<T>>'),
    ('invalid_status', '#[derive(Default)] struct C; #[controller] impl C { #[get] #[http_code(999)] fn h(&self) {} }', 'http_code must be between 100 and 599'),
    ('noncontroller_in_module', '#[derive(Default)] #[injectable] struct S; #[derive(Default)] #[module(controllers=[S])] struct M;', 'NativeController'),
    ('nonsend_provider', '#[derive(Default)] #[injectable] struct S(std::rc::Rc<String>);', 'cannot be sent between threads safely'),
    ('duplicate_parameter_source', '#[derive(Default)] struct C; #[controller] impl C { #[get] fn h(&self, #[signed_cookies] #[query] x:String) {} }', 'needs exactly one route parameter attribute'),
    ('unknown_module_option', '#[derive(Default)] #[module(unknown = true)] struct M;', 'unsupported module options: unknown'),
    ('invalid_property_setter', '#[derive(Default)] struct S; #[injectable] impl S { #[inject_property] async fn set(&self, value:std::sync::Arc<String>) {} }', 'requires a synchronous &self setter'),
]

# CP05: exercise both names through the same error paths.
PASCAL = {'signed_cookies': 'SignedCookies', 'custom': 'Custom', 'host': 'HostParam', 'files': 'UploadedFiles', 'file': 'UploadedFile', 'session': 'Session', 'cookies': 'Cookies', 'raw_body': 'RawBody', 'ip': 'Ip', 'res': 'Res', 'req': 'Req', 'headers': 'Headers', 'body': 'Body', 'query': 'Query', 'param': 'Param', 'on_application_shutdown': 'OnApplicationShutdown', 'before_application_shutdown': 'BeforeApplicationShutdown', 'on_application_bootstrap': 'OnApplicationBootstrap', 'on_module_destroy': 'OnModuleDestroy', 'on_module_init': 'OnModuleInit', 'inject_property': 'InjectProperty', 'inject': 'Inject', 'redirect': 'Redirect', 'set_metadata': 'SetMetadata', 'use_filters': 'UseFilters', 'use_interceptors': 'UseInterceptors', 'use_pipes': 'UsePipes', 'use_guards': 'UseGuards', 'version': 'Version', 'header': 'Header', 'http_code': 'HttpCode', 'sse': 'Sse', 'query_route': 'QueryMethod', 'unlock': 'Unlock', 'lock': 'Lock', 'move_route': 'Move', 'copy': 'Copy', 'mkcol': 'Mkcol', 'proppatch': 'Proppatch', 'propfind': 'Propfind', 'search': 'Search', 'all': 'All', 'head': 'Head', 'options': 'Options', 'delete': 'Delete', 'patch': 'Patch', 'put': 'Put', 'post': 'Post', 'get': 'Get', 'injectable': 'Injectable', 'controller': 'Controller', 'module': 'Module'}
import re
CASES += [(name + '_pascal', re.sub(r'#\[([a-z_]+)(?=[\](])', lambda m: '#[' + PASCAL.get(m[1],m[1]), source), expected) for name,source,expected in list(CASES)]
CASES += [
    ('mixed_duplicate_route', '#[derive(Default)] struct C; #[Controller] impl C { #[Get] #[get] fn h(&self) {} }', 'exactly one HTTP method attribute per route'),
    ('mixed_duplicate_status', '#[derive(Default)] struct C; #[Controller] impl C { #[Get] #[HttpCode(200)] #[http_code(201)] fn h(&self) {} }', 'duplicate #[http_code]'),
]
CASES += [
    ('global_without_module', '#[Global] struct M;', 'Global requires Module'),
    ('global_conflicting_option', '#[Module(global=false)] #[Global] #[derive(Default)] struct M;', 'Global and module global option cannot be combined'),
    ('optional_required_type', '#[Injectable] impl S { #[Inject] fn new(#[Optional] x:std::sync::Arc<String>)->Self { Self } } struct S;', 'Optional requires Option<Arc<T>>'),
    ('optional_with_arguments', '#[Injectable] impl S { #[Inject] fn new(#[Optional(true)] x:Option<std::sync::Arc<String>>)->Self { Self } } struct S;', 'Optional does not take arguments'),
]
CASES += [
    ('json_multiple_keys', '#[derive(Default)] struct C; #[Controller] impl C { #[Post] fn h(&self, #[Body(json,"a","b")] value: Dto) {} }', 'json decoding accepts one optional key for keyed parameters only'),
    ('json_wrong_source', '#[derive(Default)] struct C; #[Controller] impl C { #[Get] fn h(&self, #[Req] value: Json<Dto>) {} }', 'use a value parameter with json for an owned/Arc DTO, or Json<T> without json'),
    ('json_double_wrapper', '#[derive(Default)] struct C; #[Controller] impl C { #[Post] fn h(&self, #[Body(json)] value: Json<Dto>) {} }', 'use a value parameter with json for an owned/Arc DTO, or Json<T> without json'),
]
CASES += [
    ('optional_forward_ref_required_type', '#[Injectable] impl S { #[Inject] fn new(#[Optional] x:ForwardRef<S>)->Self { Self } } struct S;', 'Optional requires Option<Arc<T>> or Option<ForwardRef<T>>'),
    ('invalid_forward_ref_property', '#[Injectable] impl S { #[InjectProperty] async fn set(&self, x:ForwardRef<S>) {} } struct S;', 'requires a synchronous &self setter'),
]
CASES += [
    ('invalid_middleware_option', '#[Module(middleware="yes")] #[derive(Default)] struct M;', 'middleware must be true or false'),
    ('missing_nest_module_impl', '#[Module(middleware=true)] #[derive(Default)] struct M;', 'NestModule'),
]
CASES += [
    ('bad_response_passthrough', '#[derive(Default)] struct C; #[Controller] impl C { #[Get] fn h(&self, #[Res(passthrough="yes")] r: ResponseRef) {} }', 'Response passthrough must be true or false'),
    ('bad_response_argument', '#[derive(Default)] struct C; #[Controller] impl C { #[Get] fn h(&self, #[Response(other=true)] r: ResponseRef) {} }', 'Response accepts only passthrough'),
]
CASES += [
    ('invalid_lifecycle_option', '#[derive(Default)] struct S; #[Injectable(lifecycle="yes")] impl S {}', 'lifecycle must be true or false'),
    ('convention_hook_bad_arguments', '#[derive(Default)] struct S; #[Injectable] impl S { fn onModuleInit(&self, x:String) {} }', 'on_module_init accepts only &self'),
    ('duplicate_convention_and_explicit_hook', '#[derive(Default)] struct S; #[Injectable] impl S { fn onModuleInit(&self) {} #[OnModuleInit] fn other(&self) {} }', 'duplicate lifecycle hook on_module_init'),
]
CASES += [
    ('malformed_pascal_route', '#[derive(Default)] struct C; #[Controller] impl C { #[Get = "/x"] fn h(&self) {} }', 'expected parenthesized arguments'),
    ('malformed_lowercase_route', '#[derive(Default)] struct C; #[controller] impl C { #[get = "/x"] fn h(&self) {} }', 'expected parenthesized arguments'),
    ('malformed_inject_parameter', '#[Injectable] impl S { #[Inject] fn new(#[Inject = "token"] x:std::sync::Arc<String>)->Self { Self } } struct S;', 'expected parenthesized arguments'),
]
CASES += [
    ('module_nonstruct_item', '#[Module] enum M { A }', '#[module] must annotate a struct'),
    ('module_generic_enum', '#[Module] enum M<T> { A(T) }', '#[module] must annotate a struct'),
]
syntax_only = '--syntax-only' in sys.argv
if syntax_only:
    # These cases require type checking against the real Core crate. They are
    # deliberately excluded, not counted as passing in standalone parser mode.
    CASES = [c for c in CASES if not c[0].startswith(('noncontroller_in_module','nonsend_provider','missing_nest_module_impl'))]
with tempfile.TemporaryDirectory(prefix='nest-macro-negative-') as directory:
    project=pathlib.Path(directory); (project/'src').mkdir()
    package = 'nestrs-nest-macros' if syntax_only else 'nestrs-nest'
    crate = 'nest_macros' if syntax_only else 'nest_core'
    dependency = root/'packages'/('macros' if syntax_only else 'core')
    (project/'Cargo.toml').write_text(f'[package]\nname="nest-macro-negative"\nversion="0.0.0"\nedition="2024"\n[dependencies]\n{crate}={{package="{package}",path={json.dumps(str(dependency))}}}\n[workspace]\n')
    all_pass=True
    for name,source,expected in CASES:
        (project/'src/lib.rs').write_text(f'#![allow(dead_code,unused_imports)]\nuse {crate}::{{Injectable,Controller,Module,Global,injectable,controller,module,global}};\n'+source+'\n')
        proc=subprocess.run(['cargo','check','--offline','--manifest-path',str(project/'Cargo.toml')],text=True,capture_output=True,env={**os.environ,'CARGO_TARGET_DIR':str(project/'target')})
        output=proc.stdout+proc.stderr
        ok=proc.returncode!=0 and expected in output
        print(f'{name}: {"PASS" if ok else "FAIL"}; cargo exit={proc.returncode}; expected diagnostic={expected!r}')
        print(output)
        all_pass &= ok
    print(f'Negative macro compile cases: {len(CASES)}; syntax_only={syntax_only}; status={"PASS" if all_pass else "FAIL"}')
    raise SystemExit(0 if all_pass else 1)
