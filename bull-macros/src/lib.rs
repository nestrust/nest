#![allow(non_snake_case)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::{Parse, ParseStream, Parser};
use syn::{
    Attribute, Expr, ExprLit, ImplItem, ItemImpl, Lit, Meta, Result, Token, Type,
    parse_macro_input, punctuated::Punctuated,
};

#[proc_macro_attribute]
pub fn QueueProcessor(args: TokenStream, input: TokenStream) -> TokenStream {
    let queue = parse_macro_input!(args as OptionalString).0;
    collect_method_decorators(
        input,
        &[
            "Process",
            "OnQueueActive",
            "OnQueueCompleted",
            "OnQueueFailed",
            "OnQueueProgress",
        ],
        "queue_metadata",
        quote!(::bull::decorators::BullMethodMetadata),
        move |attr, _method_name| {
            let attr_name = attr_name(attr)?;
            let queue = queue.as_deref().unwrap_or_default();
            match attr_name.as_str() {
                "Process" => {
                    let name = first_string(attr).unwrap_or_default();
                    Some(quote!(::bull::decorators::BullMethodMetadata::process(#queue, #name)))
                }
                "OnQueueActive" | "OnQueueCompleted" | "OnQueueFailed" | "OnQueueProgress" => {
                    Some(quote!(::bull::decorators::BullMethodMetadata::event(#queue, #attr_name)))
                }
                _ => None,
            }
        },
    )
}

fn collect_method_decorators<F>(
    input: TokenStream,
    names: &[&str],
    fn_name: &str,
    metadata_ty: TokenStream2,
    mut build_expr: F,
) -> TokenStream
where
    F: FnMut(&Attribute, &str) -> Option<TokenStream2>,
{
    let mut item = parse_macro_input!(input as ItemImpl);
    let owner_ty = match item.self_ty.as_ref() {
        Type::Path(path) => path,
        _ => {
            return syn::Error::new_spanned(&item.self_ty, "decorator can only decorate impl Type")
                .to_compile_error()
                .into();
        }
    };
    let generated_fn = syn::Ident::new(fn_name, proc_macro2::Span::call_site());
    let mut entries = Vec::new();
    for impl_item in item.items.iter_mut() {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let method_name = method.sig.ident.to_string();
        let mut retained = Vec::new();
        for attr in method.attrs.drain(..) {
            if attr_name(&attr)
                .as_deref()
                .is_some_and(|attr_name| names.iter().any(|name| attr_name == *name))
            {
                if let Some(expr) = build_expr(&attr, &method_name) {
                    entries.push(quote!((#method_name, #expr)));
                }
            } else {
                retained.push(attr);
            }
        }
        method.attrs = retained;
    }

    quote! {
        #item

        impl #owner_ty {
            pub fn #generated_fn() -> Vec<(&'static str, #metadata_ty)> {
                vec![#(#entries),*]
            }
        }
    }
    .into()
}

struct OptionalString(Option<String>);

impl Parse for OptionalString {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        if input.is_empty() {
            Ok(Self(None))
        } else {
            match input.parse::<Lit>()? {
                Lit::Str(value) => Ok(Self(Some(value.value()))),
                value => Err(syn::Error::new_spanned(value, "expected string literal")),
            }
        }
    }
}

fn attr_name(attr: &Attribute) -> Option<String> {
    attr.path()
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

fn first_string(attr: &Attribute) -> Option<String> {
    attr_args(attr).first().and_then(lit_string)
}

fn attr_args(attr: &Attribute) -> Vec<Expr> {
    let Meta::List(list) = &attr.meta else {
        return Vec::new();
    };
    Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .map(|items| items.into_iter().collect())
        .unwrap_or_default()
}

fn lit_string(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => Some(value.value()),
        _ => None,
    }
}
