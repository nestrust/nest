#![allow(non_snake_case)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream, Parser};
use syn::{
    Attribute, Expr, ExprLit, ImplItem, ItemImpl, ItemStruct, Lit, Meta, Path, Result, Token, Type,
    parse_macro_input, punctuated::Punctuated,
};

#[proc_macro_attribute]
pub fn Injectable(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as ItemStruct);
    let options = parse_macro_input!(args as InjectableOptions);
    let ty = &item.ident;
    let dependencies = options.dependencies.into_iter().map(|dependency| {
        quote!(
            provider = provider.with_dependency(
                ::nest::core::metadata::DependencyMetadata::required(
                    ::nest::core::metadata::InjectionToken::of::<#dependency>(),
                ),
            );
        )
    });
    let scope = options.scope.map(|scope| match scope.as_str() {
        "Request" | "request" => quote!(::nest::common::interfaces::Scope::Request),
        "Transient" | "transient" => quote!(::nest::common::interfaces::Scope::Transient),
        _ => quote!(::nest::common::interfaces::Scope::Default),
    });
    let provider_expr = if let Some(scope) = scope {
        quote!(::nest::common::decorators::Injectable::new().with_scope(#scope))
    } else {
        quote!(::nest::common::decorators::Injectable::new())
    };

    quote! {
        #item

        impl #ty {
            pub fn provider() -> ::nest::core::metadata::ProviderMetadata {
                let mut provider = #provider_expr
                    .metadata_for(::nest::core::metadata::InjectionToken::of::<Self>());
                #(#dependencies)*
                provider
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn UseGuards(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = TokenStream2::from(args);
    let item = TokenStream2::from(input);
    quote! {
        #[UseGuards(#args)]
        #item
    }
    .into()
}

#[proc_macro_attribute]
pub fn Controller(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut item = parse_macro_input!(input as ItemImpl);
    let options = parse_macro_input!(args as ControllerOptions);
    let controller_ty = match item.self_ty.as_ref() {
        Type::Path(path) => path,
        _ => {
            return syn::Error::new_spanned(
                &item.self_ty,
                "Controller can only decorate impl Type",
            )
            .to_compile_error()
            .into();
        }
    };

    let mut routes = Vec::new();
    let mut axum_routes = Vec::new();
    for impl_item in item.items.iter_mut() {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let method_name = method.sig.ident.to_string();
        let method_ident = method.sig.ident.clone();
        let mut route: Option<RouteOptions> = None;
        let mut route_modifiers = Vec::new();
        let mut route_enhancers = Vec::new();
        let mut route_guard_paths = Vec::new();
        let mut retained = Vec::new();

        for attr in method.attrs.drain(..) {
            if let Some(found) = parse_route_attr(&attr) {
                route = Some(found);
            } else if let Some(modifier) = parse_route_modifier_attr(&attr) {
                route_modifiers.push(modifier);
            } else if let Some(guards) = parse_use_guards_attr(&attr) {
                route_guard_paths.extend(guards.clone());
                route_enhancers.push(route_guard_metadata_tokens(guards));
            } else {
                retained.push(attr);
            }
        }
        method.attrs = retained;

        if let Some(route) = route {
            let constructor = format_ident!("{}", route.method);
            let path = route.path;
            let mut expr = quote!(::nest::common::decorators::Route::#constructor(#path));
            for modifier in route_modifiers {
                expr = quote!(#expr.#modifier);
            }
            let enhancers = route_enhancers.iter();
            routes.push(quote! {
                {
                    let mut route = #expr.metadata_for(::nest::core::metadata::HandlerId::for_type::<#controller_ty>(#method_name));
                    #(#enhancers)*
                    route
                }
            });
            axum_routes.push(AxumRouteRecord {
                method: route.method,
                path,
                method_name,
                method_ident,
                guards: route_guard_paths,
            });
        }
    }

    let mut controller_guard_paths = options.guards.clone();
    let mut controller_enhancers = Vec::new();
    let mut retained_impl_attrs = Vec::new();
    for attr in std::mem::take(&mut item.attrs) {
        if let Some(guards) = parse_use_guards_attr(&attr) {
            controller_guard_paths.extend(guards.clone());
            controller_enhancers.push(controller_guard_metadata_tokens(guards));
        } else {
            retained_impl_attrs.push(attr);
        }
    }
    item.attrs = retained_impl_attrs;

    let base_path = options.path.unwrap_or_default();
    let host = options
        .host
        .map(|host| quote!(metadata.host = Some(#host.to_string());));
    let version = options
        .version
        .map(|version| quote!(metadata.version = Some(#version.to_string());));
    let guards = options.guards.into_iter().map(|guard| {
        quote!(metadata.enhancers.guards.push(::nest::core::metadata::InjectionToken::of::<#guard>());)
    });
    let controller_enhancers = controller_enhancers.iter();
    let axum_routes_fn = options.state.as_ref().map(|state_ty| {
        let route_builders = axum_routes.iter().map(|record| {
            let http_fn = format_ident!("{}", record.method);
            let path = axum_path(&base_path, &record.path);
            let method_ident = &record.method_ident;
            let method_name = &record.method_name;
            let guards = controller_guard_paths
                .iter()
                .chain(record.guards.iter())
                .map(|guard| {
                    quote! {
                        route = route.route_layer(::axum::middleware::from_fn_with_state(
                            ::nest::platform_axum::AxumGuardContext::new(
                                state.clone(),
                                Self::controller(),
                                Self::route_metadata(#method_name),
                                #guard,
                            ),
                            ::nest::platform_axum::UseGuard::<#state_ty, #guard>,
                        ));
                    }
                });
            quote! {
                {
                    let mut route = ::axum::routing::#http_fn(Self::#method_ident);
                    #(#guards)*
                    router = router.route(#path, route);
                }
            }
        });
        quote! {
            pub fn routes(state: #state_ty) -> ::axum::Router<#state_ty> {
                let mut router = ::axum::Router::new();
                #(#route_builders)*
                router
            }

            pub fn route_metadata(method: &str) -> ::nest::core::metadata::RouteMetadata {
                Self::routes_metadata()
                    .into_iter()
                    .find(|route| route.handler_id.method_name() == method)
                    .unwrap_or_else(|| panic!("missing route metadata for {method}"))
            }
        }
    });

    quote! {
        #item

        impl #controller_ty {
            pub fn controller() -> ::nest::core::metadata::ControllerMetadata {
                let mut metadata = ::nest::common::decorators::Controller::new(#base_path)
                    .metadata_for(::nest::core::metadata::InjectionToken::of::<Self>());
                #host
                #version
                #(#guards)*
                #(#controller_enhancers)*
                metadata
            }

            pub fn routes_metadata() -> Vec<::nest::core::metadata::RouteMetadata> {
                vec![#(#routes),*]
            }

            #axum_routes_fn
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn Module(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = parse_macro_input!(input as ItemStruct);
    let options = parse_macro_input!(args as ModuleOptions);
    let ty = &item.ident;
    let imports = options
        .imports
        .iter()
        .map(|ty| quote!(metadata = metadata.with_import(::nest::core::metadata::ModuleId::of::<#ty>());));
    let providers = options
        .providers
        .iter()
        .map(|ty| quote!(metadata = metadata.with_provider(#ty::provider());));
    let controllers = options
        .controllers
        .iter()
        .map(|ty| quote!(metadata = metadata.with_controller(#ty::controller());));
    let exports = options
        .exports
        .iter()
        .map(|ty| quote!(metadata = metadata.with_export(::nest::core::metadata::InjectionToken::of::<#ty>());));
    let global = options
        .global
        .then(|| quote!(metadata = metadata.global();));

    quote! {
        #item

        impl #ty {
            pub fn metadata() -> ::nest::core::metadata::ModuleMetadata {
                let mut metadata = ::nest::core::metadata::ModuleMetadata::new(
                    ::nest::core::metadata::ModuleId::of::<Self>(),
                );
                #(#imports)*
                #(#providers)*
                #(#controllers)*
                #(#exports)*
                #global
                metadata
            }
        }
    }
    .into()
}

#[derive(Default)]
struct InjectableOptions {
    scope: Option<String>,
    dependencies: Vec<Path>,
}

impl Parse for InjectableOptions {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut options = Self::default();
        while !input.is_empty() {
            let ident: syn::Ident = input.parse()?;
            if ident == "scope" {
                input.parse::<Token![=]>()?;
                options.scope = Some(parse_string_or_ident(input)?);
            } else if ident == "dependencies" {
                input.parse::<Token![=]>()?;
                options.dependencies = parse_path_array(input)?;
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}

#[derive(Default)]
struct ControllerOptions {
    path: Option<String>,
    host: Option<String>,
    version: Option<String>,
    guards: Vec<Path>,
    state: Option<Path>,
}

impl Parse for ControllerOptions {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut options = Self::default();
        if input.is_empty() {
            return Ok(options);
        }
        if input.peek(Lit) {
            options.path = Some(parse_lit_string(input)?);
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        while !input.is_empty() {
            let ident: syn::Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match ident.to_string().as_str() {
                "path" => options.path = Some(parse_string_or_ident(input)?),
                "host" => options.host = Some(parse_string_or_ident(input)?),
                "version" => options.version = Some(parse_string_or_ident(input)?),
                "guards" => options.guards = parse_path_array(input)?,
                "state" => options.state = Some(input.parse()?),
                _ => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        "unsupported Controller option",
                    ));
                }
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}

#[derive(Default)]
struct ModuleOptions {
    imports: Vec<Path>,
    providers: Vec<Path>,
    controllers: Vec<Path>,
    exports: Vec<Path>,
    global: bool,
}

impl Parse for ModuleOptions {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut options = Self::default();
        while !input.is_empty() {
            let ident: syn::Ident = input.parse()?;
            if ident == "global" {
                options.global = true;
            } else {
                input.parse::<Token![=]>()?;
                match ident.to_string().as_str() {
                    "imports" => options.imports = parse_path_array(input)?,
                    "providers" => options.providers = parse_path_array(input)?,
                    "controllers" => options.controllers = parse_path_array(input)?,
                    "exports" => options.exports = parse_path_array(input)?,
                    _ => return Err(syn::Error::new_spanned(ident, "unsupported Module option")),
                }
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}

struct RouteOptions {
    method: &'static str,
    path: String,
}

struct AxumRouteRecord {
    method: &'static str,
    path: String,
    method_name: String,
    method_ident: syn::Ident,
    guards: Vec<Path>,
}

fn parse_route_attr(attr: &Attribute) -> Option<RouteOptions> {
    let method = match attr.path().segments.last()?.ident.to_string().as_str() {
        "Get" | "get" => "get",
        "Post" | "post" => "post",
        "Put" | "put" => "put",
        "Patch" | "patch" => "patch",
        "Delete" | "delete" => "delete",
        "Options" | "options" => "options",
        "Head" | "head" => "head",
        "All" | "all" => "all",
        _ => return None,
    };
    Some(RouteOptions {
        method,
        path: parse_attr_first_string(attr).unwrap_or_default(),
    })
}

fn parse_route_modifier_attr(attr: &Attribute) -> Option<TokenStream2> {
    let name = attr.path().segments.last()?.ident.to_string();
    match name.as_str() {
        "HttpCode" | "http_code" => {
            parse_attr_first_int(attr).map(|status| quote!(with_status(#status)))
        }
        "Header" | "header" => {
            parse_attr_string_pair(attr).map(|(name, value)| quote!(with_header(#name, #value)))
        }
        "Redirect" | "redirect" => {
            let (url, status) = parse_attr_redirect(attr)?;
            Some(match status {
                Some(status) => quote!(with_redirect(#url, Some(#status))),
                None => quote!(with_redirect(#url, None)),
            })
        }
        "Render" | "render" => {
            parse_attr_first_string(attr).map(|template| quote!(with_render(#template)))
        }
        "Sse" | "sse" => Some(quote!(with_sse())),
        "Version" | "version" => {
            parse_attr_first_string(attr).map(|version| quote!(with_version(#version)))
        }
        _ => None,
    }
}

fn controller_guard_metadata_tokens(guards: Vec<Path>) -> TokenStream2 {
    quote! {
        #(metadata.enhancers.guards.push(::nest::core::metadata::InjectionToken::of::<#guards>());)*
    }
}

fn route_guard_metadata_tokens(guards: Vec<Path>) -> TokenStream2 {
    quote! {
        #(route.enhancers.guards.push(::nest::core::metadata::InjectionToken::of::<#guards>());)*
    }
}

fn parse_use_guards_attr(attr: &Attribute) -> Option<Vec<Path>> {
    let name = attr.path().segments.last()?.ident.to_string();
    match name.as_str() {
        "UseGuards" | "use_guards" => parse_attr_path_args(attr),
        _ => None,
    }
}

fn parse_lit_string(input: ParseStream<'_>) -> Result<String> {
    let lit: Lit = input.parse()?;
    match lit {
        Lit::Str(value) => Ok(value.value()),
        _ => Err(syn::Error::new_spanned(lit, "expected string literal")),
    }
}

fn parse_string_or_ident(input: ParseStream<'_>) -> Result<String> {
    if input.peek(Lit) {
        parse_lit_string(input)
    } else {
        let ident: syn::Ident = input.parse()?;
        Ok(ident.to_string())
    }
}

fn parse_path_array(input: ParseStream<'_>) -> Result<Vec<Path>> {
    let content;
    syn::bracketed!(content in input);
    let mut values = Vec::new();
    while !content.is_empty() {
        values.push(content.parse()?);
        if content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
        }
    }
    Ok(values)
}

fn parse_attr_path_args(attr: &Attribute) -> Option<Vec<Path>> {
    let Meta::List(list) = &attr.meta else {
        return None;
    };
    let parser = Punctuated::<Path, Token![,]>::parse_terminated;
    parser.parse2(list.tokens.clone()).ok().map(|paths| paths.into_iter().collect())
}

fn parse_attr_first_string(attr: &Attribute) -> Option<String> {
    match &attr.meta {
        Meta::List(list) => {
            let expr = list.parse_args::<Expr>().ok()?;
            lit_string_from_expr(&expr)
        }
        _ => None,
    }
}

fn parse_attr_first_int(attr: &Attribute) -> Option<u16> {
    match &attr.meta {
        Meta::List(list) => {
            let expr = list.parse_args::<Expr>().ok()?;
            lit_int_from_expr(&expr)
        }
        _ => None,
    }
}

fn parse_attr_string_pair(attr: &Attribute) -> Option<(String, String)> {
    let Meta::List(list) = &attr.meta else {
        return None;
    };
    let exprs = Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .ok()?;
    let mut items = exprs.iter();
    Some((
        lit_string_from_expr(items.next()?)?,
        lit_string_from_expr(items.next()?)?,
    ))
}

fn parse_attr_redirect(attr: &Attribute) -> Option<(String, Option<u16>)> {
    let Meta::List(list) = &attr.meta else {
        return None;
    };
    if let Ok(url) = list.parse_args::<Expr>() {
        return Some((lit_string_from_expr(&url)?, None));
    }
    let exprs = Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .ok()?;
    let mut items = exprs.iter();
    let url = lit_string_from_expr(items.next()?)?;
    let status = items.next().and_then(lit_int_from_expr);
    Some((url, status))
}

fn lit_string_from_expr(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => Some(value.value()),
        _ => None,
    }
}

fn lit_int_from_expr(expr: &Expr) -> Option<u16> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Int(value),
            ..
        }) => value.base10_parse().ok(),
        _ => None,
    }
}

fn axum_path(base_path: &str, route_path: &str) -> String {
    let base = base_path.trim_matches('/');
    let route = route_path.trim_matches('/');
    let combined = match (base.is_empty(), route.is_empty()) {
        (true, true) => "/".to_owned(),
        (true, false) => format!("/{route}"),
        (false, true) => format!("/{base}"),
        (false, false) => format!("/{base}/{route}"),
    };
    combined
        .split('/')
        .map(|segment| {
            segment
                .strip_prefix(':')
                .map(|param| format!("{{{param}}}"))
                .unwrap_or_else(|| segment.to_owned())
        })
        .collect::<Vec<_>>()
        .join("/")
}
