#![allow(non_snake_case)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::{Parse, ParseStream, Parser};
use syn::{
    Attribute, Expr, ExprLit, Fields, ImplItem, ItemImpl, ItemStruct, Lit, Meta, Result, Token,
    Type, parse_macro_input, parse_quote, punctuated::Punctuated,
};

#[proc_macro_attribute]
pub fn api_dto(_args: TokenStream, input: TokenStream) -> TokenStream {
    expand_api_dto(input)
}

#[proc_macro_attribute]
pub fn ApiDto(_args: TokenStream, input: TokenStream) -> TokenStream {
    expand_api_dto(input)
}

fn expand_api_dto(input: TokenStream) -> TokenStream {
    let mut item = parse_macro_input!(input as ItemStruct);
    ensure_api_schema_derive(&mut item);

    if let Fields::Named(fields) = &mut item.fields {
        for field in &mut fields.named {
            let mut schema_attrs = Vec::new();
            let mut retained_attrs = Vec::new();

            for attr in std::mem::take(&mut field.attrs) {
                if attr.path().is_ident("api_property") || attr.path().is_ident("ApiProperty") {
                    schema_attrs.push(schema_attr(&attr, false));
                } else if attr.path().is_ident("api_property_optional")
                    || attr.path().is_ident("ApiPropertyOptional")
                {
                    schema_attrs.push(schema_attr(&attr, true));
                } else {
                    retained_attrs.push(attr);
                }
            }

            retained_attrs.extend(schema_attrs);
            field.attrs = retained_attrs;
        }
    }

    quote!(#item).into()
}

#[proc_macro_attribute]
pub fn api_controller(args: TokenStream, input: TokenStream) -> TokenStream {
    expand_api_controller(args, input)
}

#[proc_macro_attribute]
pub fn ApiController(args: TokenStream, input: TokenStream) -> TokenStream {
    expand_api_controller(args, input)
}

fn expand_api_controller(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut item = parse_macro_input!(input as ItemImpl);
    let options = parse_macro_input!(args as ApiControllerArgs);
    let controller_ty = match item.self_ty.as_ref() {
        Type::Path(path) => path,
        _ => {
            return syn::Error::new_spanned(
                &item.self_ty,
                "api_controller can only decorate impl Type",
            )
            .to_compile_error()
            .into();
        }
    };

    let mut controller_tags = options.tags;
    let mut controller_metadata = Vec::new();
    let mut retained_impl_attrs = Vec::new();
    for attr in std::mem::take(&mut item.attrs) {
        if attr.path().is_ident("ApiTags") {
            controller_tags.extend(attr_string_args(&attr));
        } else if let Some(expr) = swagger_attr(&attr) {
            controller_metadata.push(expr);
        } else {
            retained_impl_attrs.push(attr);
        }
    }
    item.attrs = retained_impl_attrs;

    let mut routes = Vec::new();
    for impl_item in item.items.iter_mut() {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let mut route: Option<(String, String)> = None;
        let mut metadata = Vec::new();
        let mut retained = Vec::new();

        for attr in method.attrs.drain(..) {
            if let Some(found) = route_attr(&attr) {
                route = Some(found);
                retained.push(attr);
            } else if let Some(expr) = swagger_attr(&attr) {
                metadata.push(expr);
            } else {
                retained.push(attr);
            }
        }
        method.attrs = retained;

        if let Some((http_method, path)) = route {
            let mut all_metadata = controller_metadata.clone();
            all_metadata.extend(metadata);
            routes.push(quote! {
                controller = controller.with_route(::swagger::SwaggerRoute::from_metadata(
                    #path,
                    #http_method,
                    vec![#(#all_metadata),*],
                ));
            });
        }
    }

    let base_path = options.path.unwrap_or_default();
    let tags = controller_tags
        .iter()
        .map(|tag| quote!(controller = controller.with_tag(#tag);));

    quote! {
        #item

        impl #controller_ty {
            pub fn swagger_controller() -> ::swagger::SwaggerController {
                let mut controller = ::swagger::SwaggerController::new(#base_path);
                #(#tags)*
                #(#routes)*
                controller
            }
        }
    }
    .into()
}

fn ensure_api_schema_derive(item: &mut ItemStruct) {
    let has_schema = item.attrs.iter().any(|attr| {
        if !attr.path().is_ident("derive") {
            return false;
        }
        let Ok(list) = attr.meta.require_list() else {
            return false;
        };
        let parser = syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated;
        parser.parse2(list.tokens.clone()).is_ok_and(|paths| {
            paths.iter().any(|path| {
                path.segments.last().is_some_and(|segment| {
                    matches!(segment.ident.to_string().as_str(), "ApiSchema" | "ToSchema")
                })
            })
        })
    });

    if !has_schema {
        item.attrs.push(parse_quote!(#[derive(swagger::ApiSchema)]));
    }
}

fn schema_attr(attr: &Attribute, optional: bool) -> Attribute {
    let already_nullable = attr
        .meta
        .require_list()
        .ok()
        .is_some_and(|list| list.tokens.to_string().contains("nullable"));
    let tokens = match &attr.meta {
        Meta::List(list) if optional && list.tokens.is_empty() => quote!(nullable = true),
        Meta::List(list) if optional && !already_nullable => {
            let tokens = &list.tokens;
            quote!(#tokens, nullable = true)
        }
        Meta::List(list) => {
            let tokens = &list.tokens;
            quote!(#tokens)
        }
        _ if optional => quote!(nullable = true),
        _ => quote!(),
    };

    parse_quote!(#[schema(#tokens)])
}

#[derive(Default)]
struct ApiControllerArgs {
    path: Option<String>,
    tags: Vec<String>,
}

impl Parse for ApiControllerArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut options = Self::default();
        if input.is_empty() {
            return Ok(options);
        }
        if input.peek(Lit) {
            options.path = Some(parse_string(input)?);
            eat_comma(input)?;
        }
        while !input.is_empty() {
            let ident: syn::Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match ident.to_string().as_str() {
                "path" => options.path = Some(parse_string(input)?),
                "tag" => options.tags.push(parse_string(input)?),
                "tags" => options.tags = parse_string_array(input)?,
                _ => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        "unsupported api_controller option",
                    ));
                }
            }
            eat_comma(input)?;
        }
        Ok(options)
    }
}

fn route_attr(attr: &Attribute) -> Option<(String, String)> {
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
    Some((
        method.to_owned(),
        openapi_path(&attr_first_string(attr).unwrap_or_default()),
    ))
}

fn swagger_attr(attr: &Attribute) -> Option<TokenStream2> {
    match attr.path().segments.last()?.ident.to_string().as_str() {
        "ApiOperation" => {
            let object = attr_object_tokens(attr);
            Some(quote!(::swagger::ApiOperation(
                ::serde_json::json!(#object)
            )))
        }
        "ApiResponse" => {
            let object = attr_object_tokens(attr);
            Some(quote!(::swagger::ApiResponse(::serde_json::json!(#object))))
        }
        name if name.starts_with("Api") && name.ends_with("Response") => {
            let fn_name = syn::Ident::new(name, proc_macro2::Span::call_site());
            let object = attr_object_tokens(attr);
            Some(quote!(::swagger::#fn_name(::serde_json::json!(#object))))
        }
        "ApiBearerAuth" => {
            let name = attr_first_string(attr);
            let expr = name
                .map(|name| quote!(Some(#name)))
                .unwrap_or_else(|| quote!(None));
            Some(quote!(::swagger::ApiBearerAuth(#expr)))
        }
        "ApiBasicAuth" => {
            let name = attr_first_string(attr);
            let expr = name
                .map(|name| quote!(Some(#name)))
                .unwrap_or_else(|| quote!(None));
            Some(quote!(::swagger::ApiBasicAuth(#expr)))
        }
        "ApiTags" => {
            let tags = attr_string_args(attr);
            Some(quote!(::swagger::ApiTags(vec![#(#tags),*])))
        }
        "ApiParam" | "ApiQuery" | "ApiBody" | "ApiHeader" => {
            let fn_name = attr.path().segments.last()?.ident.clone();
            let object = attr_object_tokens(attr);
            Some(quote!(::swagger::#fn_name(::serde_json::json!(#object))))
        }
        _ => None,
    }
}

fn attr_object_tokens(attr: &Attribute) -> TokenStream2 {
    let Ok(list) = attr.meta.require_list() else {
        return quote!({});
    };
    if list.tokens.is_empty() {
        return quote!({});
    }
    if let Ok(expr) = list.parse_args::<Expr>() {
        if matches!(expr, Expr::Lit(ExprLit { .. })) {
            return quote!({ "description": #expr });
        }
    }
    let pairs = Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .ok()
        .into_iter()
        .flatten()
        .filter_map(json_pair_tokens)
        .collect::<Vec<_>>();
    quote!({ #(#pairs),* })
}

fn json_pair_tokens(expr: Expr) -> Option<TokenStream2> {
    let Expr::Assign(assign) = expr else {
        return None;
    };
    let key = match assign.left.as_ref() {
        Expr::Path(path) => path.path.segments.last()?.ident.to_string(),
        _ => return None,
    };
    let key = match key.as_str() {
        "type_" | "ty" => "type".to_owned(),
        "enum_" => "enum".to_owned(),
        other => other.to_owned(),
    };
    let value = match assign.right.as_ref() {
        Expr::Path(path) if key == "type" => {
            let name = path.path.segments.last()?.ident.to_string();
            quote!(#name)
        }
        other => quote!(#other),
    };
    Some(quote!(#key: #value))
}

fn attr_first_string(attr: &Attribute) -> Option<String> {
    attr_string_args(attr).into_iter().next()
}

fn attr_string_args(attr: &Attribute) -> Vec<String> {
    let Ok(list) = attr.meta.require_list() else {
        return Vec::new();
    };
    Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .map(|items| items.into_iter().filter_map(lit_string).collect())
        .unwrap_or_default()
}

fn lit_string(expr: Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => Some(value.value()),
        _ => None,
    }
}

fn parse_string(input: ParseStream<'_>) -> Result<String> {
    match input.parse::<Lit>()? {
        Lit::Str(value) => Ok(value.value()),
        lit => Err(syn::Error::new_spanned(lit, "expected string literal")),
    }
}

fn parse_string_array(input: ParseStream<'_>) -> Result<Vec<String>> {
    let content;
    syn::bracketed!(content in input);
    let mut values = Vec::new();
    while !content.is_empty() {
        values.push(parse_string(&content)?);
        eat_comma(&content)?;
    }
    Ok(values)
}

fn eat_comma(input: ParseStream<'_>) -> Result<()> {
    if input.peek(Token![,]) {
        input.parse::<Token![,]>()?;
    }
    Ok(())
}

fn openapi_path(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            segment
                .strip_prefix(':')
                .map(|param| format!("{{{param}}}"))
                .unwrap_or_else(|| segment.to_owned())
        })
        .collect::<Vec<_>>()
        .join("/")
}
